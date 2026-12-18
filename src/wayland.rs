use std::collections::HashMap;
use std::fs::File;
use std::io::Write;
use std::os::fd::{AsFd, FromRawFd};
use std::time::{SystemTime, UNIX_EPOCH};

use wayland_client::{
    delegate_noop,
    globals::{registry_queue_init, GlobalListContents},
    protocol::{
        wl_buffer, wl_compositor, wl_output, wl_pointer, wl_registry, wl_seat, wl_shm, wl_shm_pool,
        wl_surface,
    },
    Connection, Dispatch, QueueHandle,
};
use wayland_protocols_wlr::layer_shell::v1::client::{zwlr_layer_shell_v1, zwlr_layer_surface_v1};
use wayland_protocols_wlr::virtual_pointer::v1::client::{
    zwlr_virtual_pointer_manager_v1, zwlr_virtual_pointer_v1,
};

use crate::log::Logger;
use crate::trigger::{CornerAnchor, Edge, Trigger};

struct SurfaceEntry {
    trigger: Trigger,
    surface: wl_surface::WlSurface,
    layer_surface: zwlr_layer_surface_v1::ZwlrLayerSurfaceV1,
    buffer: wl_buffer::WlBuffer,
    width: i32,
    height: i32,
    configured: bool,
}

struct State {
    outputs: HashMap<String, wl_output::WlOutput>,
    entries: Vec<SurfaceEntry>,
    _pointer: Option<wl_pointer::WlPointer>,
    virtual_pointers: HashMap<String, zwlr_virtual_pointer_v1::ZwlrVirtualPointerV1>,
    current_surface: Option<usize>,
    armed: bool,
    running: bool,
    margin: f64,
    logger: Logger,
}

impl State {
    fn find_surface(&self, surface: &wl_surface::WlSurface) -> Option<usize> {
        self.entries
            .iter()
            .position(|entry| &entry.surface == surface)
    }

    fn find_layer_surface(
        &self,
        proxy: &zwlr_layer_surface_v1::ZwlrLayerSurfaceV1,
    ) -> Option<usize> {
        self.entries
            .iter()
            .position(|entry| &entry.layer_surface == proxy)
    }

    fn warp(&mut self, index: usize, surface_x: f64, surface_y: f64, conn: &Connection) {
        if !self.armed {
            return;
        }
        let Some(trigger) = self.entries.get(index).map(|entry| entry.trigger.clone()) else {
            return;
        };
        let Some(vp) = self.virtual_pointers.get(&trigger.target_name).cloned() else {
            return;
        };

        let (local_x, local_y) = trigger.warp_position(surface_x, surface_y, self.margin);
        let rect = trigger.target_rect;
        let max_x = (rect.width.max(1) - 1) as f64;
        let max_y = (rect.height.max(1) - 1) as f64;
        let target_x = local_x.round().clamp(0.0, max_x) as u32;
        let target_y = local_y.round().clamp(0.0, max_y) as u32;
        let target_width = rect.width.max(1) as u32;
        let target_height = rect.height.max(1) as u32;

        self.armed = false;
        let time = now_millis();
        vp.motion_absolute(time, target_x, target_y, target_width, target_height);
        vp.frame();
        let _ = conn.flush();

        let message = format!(
            "pointer on {} ({:.1},{:.1}) -> {} local ({},{})",
            trigger.output_name, surface_x, surface_y, trigger.target_name, target_x, target_y
        );
        self.logger.debug(message);
    }
}

pub fn run(
    triggers: &[Trigger],
    margin: f64,
    logger: &Logger,
) -> Result<(), Box<dyn std::error::Error>> {
    let conn = Connection::connect_to_env()?;
    let (globals, mut event_queue) = registry_queue_init::<State>(&conn)?;
    let qh = event_queue.handle();

    let compositor = globals.bind::<wl_compositor::WlCompositor, _, _>(&qh, 1..=6, ())?;
    let shm = globals.bind::<wl_shm::WlShm, _, _>(&qh, 1..=2, ())?;
    let seat = globals.bind::<wl_seat::WlSeat, _, _>(&qh, 1..=8, ())?;
    let layer_shell =
        globals.bind::<zwlr_layer_shell_v1::ZwlrLayerShellV1, _, _>(&qh, 1..=5, ())?;
    let vp_mgr = globals
        .bind::<zwlr_virtual_pointer_manager_v1::ZwlrVirtualPointerManagerV1, _, _>(
            &qh,
            1..=2,
            (),
        )?;

    let mut state = State {
        outputs: HashMap::new(),
        entries: Vec::new(),
        _pointer: None,
        virtual_pointers: HashMap::new(),
        current_surface: None,
        armed: true,
        running: true,
        margin,
        logger: *logger,
    };

    // Bind every wl_output so we can match output names to proxies.
    for global in globals.contents().clone_list() {
        if global.interface == "wl_output" {
            let version = global.version.clamp(1, 4);
            globals
                .registry()
                .bind::<wl_output::WlOutput, _, _>(global.name, version, &qh, ());
        }
    }

    // Initial roundtrip to receive wl_output.name events.
    event_queue.roundtrip(&mut state)?;

    let pointer = seat.get_pointer(&qh, ());
    state._pointer = Some(pointer);

    // One virtual pointer per target output.
    for trigger in triggers {
        if state.virtual_pointers.contains_key(&trigger.target_name) {
            continue;
        }
        let target_output = state
            .outputs
            .get(&trigger.target_name)
            .cloned()
            .ok_or_else(|| format!("wl_output not found for target {}", trigger.target_name))?;
        let vp =
            vp_mgr.create_virtual_pointer_with_output(Some(&seat), Some(&target_output), &qh, ());
        state
            .virtual_pointers
            .insert(trigger.target_name.clone(), vp);
    }

    // One transparent overlay trigger surface per blocked segment.
    for trigger in triggers {
        let trigger_output = state
            .outputs
            .get(&trigger.output_name)
            .cloned()
            .ok_or_else(|| {
                format!(
                    "wl_output not found for trigger output {}",
                    trigger.output_name
                )
            })?;
        let (width, height) = trigger.surface_size();
        if width <= 0 || height <= 0 {
            continue;
        }
        let surface = compositor.create_surface(&qh, ());
        let layer_surface = layer_shell.get_layer_surface(
            &surface,
            Some(&trigger_output),
            zwlr_layer_shell_v1::Layer::Overlay,
            "edge-warp".to_string(),
            &qh,
            (),
        );
        layer_surface.set_size(width as u32, height as u32);
        layer_surface.set_anchor(anchor_for(trigger));
        layer_surface
            .set_keyboard_interactivity(zwlr_layer_surface_v1::KeyboardInteractivity::None);
        let buffer = create_buffer(&shm, &qh, width, height)?;
        surface.commit();
        state.entries.push(SurfaceEntry {
            trigger: trigger.clone(),
            surface,
            layer_surface,
            buffer,
            width,
            height,
            configured: false,
        });
    }

    if state.entries.is_empty() {
        return Err("no trigger surfaces could be created".into());
    }

    // Wait for configure on all trigger surfaces.
    while state.running && state.entries.iter().any(|entry| !entry.configured) {
        event_queue.blocking_dispatch(&mut state)?;
    }
    if !state.running {
        return Err("a layer surface was closed before it was configured".into());
    }
    logger.info(format!(
        "running with {} trigger surface(s)",
        state.entries.len()
    ));

    while state.running {
        event_queue.blocking_dispatch(&mut state)?;
    }
    Ok(())
}

fn anchor_for(trigger: &Trigger) -> zwlr_layer_surface_v1::Anchor {
    let mut anchor = match trigger.edge {
        Edge::Left => zwlr_layer_surface_v1::Anchor::Left,
        Edge::Right => zwlr_layer_surface_v1::Anchor::Right,
        Edge::Top => zwlr_layer_surface_v1::Anchor::Top,
        Edge::Bottom => zwlr_layer_surface_v1::Anchor::Bottom,
    };
    let secondary = match trigger.corner {
        CornerAnchor::Top => zwlr_layer_surface_v1::Anchor::Top,
        CornerAnchor::Bottom => zwlr_layer_surface_v1::Anchor::Bottom,
        CornerAnchor::Left => zwlr_layer_surface_v1::Anchor::Left,
        CornerAnchor::Right => zwlr_layer_surface_v1::Anchor::Right,
    };
    anchor |= secondary;
    anchor
}

fn create_buffer(
    shm: &wl_shm::WlShm,
    qh: &QueueHandle<State>,
    width: i32,
    height: i32,
) -> Result<wl_buffer::WlBuffer, Box<dyn std::error::Error>> {
    let width = width.max(1);
    let height = height.max(1);
    let stride = width * 4;
    let size = stride * height;
    let fd = unsafe {
        libc::memfd_create(
            b"wayland-edge-warp\0".as_ptr() as *const libc::c_char,
            libc::MFD_CLOEXEC,
        )
    };
    if fd < 0 {
        return Err(format!("memfd_create failed: {}", std::io::Error::last_os_error()).into());
    }
    let mut file = unsafe { File::from_raw_fd(fd) };
    file.set_len(size as u64)?;
    file.write_all(&vec![0u8; size as usize])?;
    let pool = shm.create_pool(file.as_fd(), size, qh, ());
    let buffer = pool.create_buffer(0, width, height, stride, wl_shm::Format::Argb8888, qh, ());
    pool.destroy();
    Ok(buffer)
}

fn now_millis() -> u32 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u32)
        .unwrap_or(0)
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for State {
    fn event(
        _: &mut Self,
        _: &wl_registry::WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wl_output::WlOutput, ()> for State {
    fn event(
        state: &mut Self,
        proxy: &wl_output::WlOutput,
        event: wl_output::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wl_output::Event::Name { name } = event {
            state.outputs.insert(name, proxy.clone());
        }
    }
}

impl Dispatch<zwlr_layer_surface_v1::ZwlrLayerSurfaceV1, ()> for State {
    fn event(
        state: &mut Self,
        proxy: &zwlr_layer_surface_v1::ZwlrLayerSurfaceV1,
        event: zwlr_layer_surface_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            zwlr_layer_surface_v1::Event::Configure {
                serial,
                width,
                height,
            } => {
                proxy.ack_configure(serial);
                let Some(index) = state.find_layer_surface(proxy) else {
                    return;
                };
                let entry = &mut state.entries[index];
                entry.configured = true;
                let surface = entry.surface.clone();
                let buffer = entry.buffer.clone();
                let buffer_width = entry.width;
                let buffer_height = entry.height;
                let message = format!(
                    "layer surface ready (configured {}x{}) for {}",
                    width,
                    height,
                    entry.trigger.describe()
                );
                surface.attach(Some(&buffer), 0, 0);
                surface.damage(0, 0, buffer_width, buffer_height);
                surface.commit();
                state.logger.info(message);
            }
            zwlr_layer_surface_v1::Event::Closed => {
                state.logger.info("layer surface closed");
                state.running = false;
            }
            _ => {}
        }
    }
}

impl Dispatch<wl_pointer::WlPointer, ()> for State {
    fn event(
        state: &mut Self,
        _: &wl_pointer::WlPointer,
        event: wl_pointer::Event,
        _: &(),
        conn: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            wl_pointer::Event::Enter {
                surface,
                surface_x,
                surface_y,
                ..
            } => {
                if let Some(index) = state.find_surface(&surface) {
                    state.current_surface = Some(index);
                    state.warp(index, surface_x, surface_y, conn);
                } else {
                    state.current_surface = None;
                }
            }
            wl_pointer::Event::Motion {
                surface_x,
                surface_y,
                ..
            } => {
                // Fallback if the pointer was already inside a trigger surface
                // when it became ready.
                if state.armed {
                    if let Some(index) = state.current_surface {
                        state.warp(index, surface_x, surface_y, conn);
                    }
                }
            }
            wl_pointer::Event::Leave { .. } => {
                state.current_surface = None;
                state.armed = true;
            }
            _ => {}
        }
    }
}

delegate_noop!(State: ignore wl_compositor::WlCompositor);
delegate_noop!(State: ignore wl_surface::WlSurface);
delegate_noop!(State: ignore wl_shm::WlShm);
delegate_noop!(State: ignore wl_shm_pool::WlShmPool);
delegate_noop!(State: ignore wl_buffer::WlBuffer);
delegate_noop!(State: ignore wl_seat::WlSeat);
delegate_noop!(State: ignore zwlr_layer_shell_v1::ZwlrLayerShellV1);
delegate_noop!(State: ignore zwlr_virtual_pointer_manager_v1::ZwlrVirtualPointerManagerV1);
delegate_noop!(State: ignore zwlr_virtual_pointer_v1::ZwlrVirtualPointerV1);
