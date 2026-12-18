use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

use wayland_client::{
    delegate_noop,
    globals::{registry_queue_init, GlobalListContents},
    protocol::{wl_output, wl_registry, wl_seat},
    Connection, Dispatch, QueueHandle,
};
use wayland_protocols_wlr::virtual_pointer::v1::client::{
    zwlr_virtual_pointer_manager_v1, zwlr_virtual_pointer_v1,
};

struct St {
    outputs: HashMap<String, wl_output::WlOutput>,
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for St {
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

impl Dispatch<wl_output::WlOutput, ()> for St {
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

delegate_noop!(St: ignore wl_seat::WlSeat);
delegate_noop!(St: ignore zwlr_virtual_pointer_manager_v1::ZwlrVirtualPointerManagerV1);
delegate_noop!(St: ignore zwlr_virtual_pointer_v1::ZwlrVirtualPointerV1);

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 6 {
        eprintln!("usage: vp_move <output> <x> <y> <extent_w> <extent_h>");
        std::process::exit(2);
    }
    let output_name = &args[1];
    let x: u32 = args[2].parse()?;
    let y: u32 = args[3].parse()?;
    let w: u32 = args[4].parse()?;
    let h: u32 = args[5].parse()?;

    let conn = Connection::connect_to_env()?;
    let (globals, mut event_queue) = registry_queue_init::<St>(&conn)?;
    let qh = event_queue.handle();
    let seat = globals.bind::<wl_seat::WlSeat, _, _>(&qh, 1..=8, ())?;
    let vp_mgr = globals
        .bind::<zwlr_virtual_pointer_manager_v1::ZwlrVirtualPointerManagerV1, _, _>(
            &qh,
            1..=2,
            (),
        )?;

    let mut st = St {
        outputs: HashMap::new(),
    };
    for g in globals.contents().clone_list() {
        if g.interface == "wl_output" {
            globals.registry().bind::<wl_output::WlOutput, _, _>(
                g.name,
                g.version.clamp(1, 4),
                &qh,
                (),
            );
        }
    }
    event_queue.roundtrip(&mut st)?;

    let out = st
        .outputs
        .get(output_name)
        .cloned()
        .ok_or_else(|| format!("output {output_name} not found"))?;
    let vp = vp_mgr.create_virtual_pointer_with_output(Some(&seat), Some(&out), &qh, ());
    let time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u32)
        .unwrap_or(0);
    vp.motion_absolute(time, x, y, w, h);
    vp.frame();
    conn.flush()?;
    event_queue.roundtrip(&mut st)?;
    Ok(())
}
