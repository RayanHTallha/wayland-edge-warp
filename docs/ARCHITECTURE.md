# Architecture

`wayland-edge-warp` has two parts:

1. **Layout backends** that ask the compositor for output names and logical
   rectangles.
2. A **Wayland runtime** that watches the uncovered parts of monitor edges and
   warps the pointer across them.

The geometry is kept as pure functions so most of the logic is unit-testable
without a Wayland session.

## Module map

| Module | Responsibility |
|---|---|
| `src/main.rs` | Orchestrates CLI → backend query → trigger detection → Wayland runtime |
| `src/cli.rs` | Parses arguments, validates ranges, provides `--help` text |
| `src/layout.rs` | `LogicalRect`, `Output`, `OutputBackend` trait, `BackendError`, command/JSON helpers |
| `src/backends/mod.rs` | `Compositor` enum, auto-detection via env vars / `PATH`, dispatch |
| `src/backends/niri.rs` | Runs `niri msg -j outputs`, parses `logical` rects |
| `src/backends/sway.rs` | Runs `swaymsg -t get_outputs -r`, keeps active outputs |
| `src/backends/hyprland.rs` | Runs `hyprctl monitors -j`, converts size to logical rect |
| `src/trigger.rs` | Finds blocked edge segments and computes warp targets |
| `src/wayland.rs` | Connects to Wayland, creates surfaces/virtual pointers, handles pointer events |
| `src/log.rs` | Small stderr logger (`info` always, `debug` only with `--verbose`) |
| `src/bin/vp_move.rs` | Standalone debug helper for testing virtual-pointer injection |

## Startup flow

```text
main
 ├─ cli::parse_args
 ├─ backends::detect(compositor)      env var or PATH fallback when auto
 ├─ backend.query_outputs()           compositor CLI -> Vec<Output>
 ├─ trigger::find_triggers(outputs)   pure geometry -> Vec<Trigger>
 ├─ if empty: log and exit 0
 ├─ if --dry-run: print triggers and exit 0
 └─ wayland::run(triggers, margin, logger)
```

Exit codes:

- `0` — success, `--help`, `--version`, or no blocked edges found
- `1` — backend query/parse error or Wayland runtime error
- `2` — invalid CLI arguments

## Layout model

Every output is represented in **logical compositor layout coordinates**, the
same coordinate space the compositor uses to position outputs and that the
virtual-pointer protocol uses for absolute motion on an output:

```rust
pub struct LogicalRect { pub x: i32, pub y: i32, pub width: i32, pub height: i32 }
pub struct Output { pub name: String, pub rect: LogicalRect }
```

`OutputBackend` implementations only need to return `Vec<Output>`:

```rust
pub trait OutputBackend {
    fn name(&self) -> &'static str;
    fn query_outputs(&self) -> Result<Vec<Output>, BackendError>;
}
```

Auto-detection order: `NIRI_SOCKET`, `SWAYSOCK`,
`HYPRLAND_INSTANCE_SIGNATURE`, then `niri`, `swaymsg`, `hyprctl` on `PATH`.

## Trigger geometry

A **trigger** describes one blocked segment on the edge of an output:

- `output_name` — output owning the blocked edge (the overlay lives here)
- `edge` — `Left`, `Right`, `Top` or `Bottom`
- `corner` — secondary anchor (`Top`/`Bottom` for side edges,
  `Left`/`Right` for top/bottom edges)
- `seg_start`, `seg_len` — global coordinate range along the edge
  (`y` for left/right edges, `x` for top/bottom edges)
- `width` — thickness of the invisible trigger surface
- `target_name`, `target_rect` — adjacent output the pointer should land on

### Finding uncovered segments

For each ordered pair of outputs the finder checks two adjacency cases:

1. **Horizontal neighbours**: `a.x + a.width == b.x` and positive vertical
   overlap. Uncovered parts are generated for:
   - `a`'s right edge above `b` (`a.y < b.y`) and below `b`
     (`b.bottom < a.bottom`);
   - `b`'s left edge above `a` (`b.y < a.y`) and below `a`
     (`a.bottom < b.bottom`).
2. **Vertical neighbours**: `a.y + a.height == b.y` and positive horizontal
   overlap. Uncovered parts are generated for:
   - `a`'s bottom edge left of `b` (`a.x < b.x`) and right of `b`
     (`b.right < a.right`);
   - `b`'s top edge left of `a` (`b.x < a.x`) and right of `a`
     (`a.right < b.right`).

Each uncovered segment is a trigger on the output that actually has edge there,
pointing at the neighbouring output. Results are sorted by output name, edge,
segment start and target name for deterministic output.

Example: `DP-1` at `(0,0) 1920x1080` and top-aligned `DP-2` at
`(1920,0) 1280x720` produce one trigger: on `DP-1`'s right edge,
`edge = Right`, `corner = Bottom`, `seg_start = 720`, `seg_len = 360`,
target `DP-2`.

### Warp position

Given the pointer position inside the trigger surface:

1. Compute the global coordinate along the edge:
   `global = seg_start + (surface_y for side edges | surface_x for top/bottom)`.
2. Clamp it into the target's usable range along that axis:
   `[start + m, start + len - m]`, with `m` capped at `len / 2` so tiny targets
   never produce an invalid range or panic.
3. Place the perpendicular coordinate a margin away from the target's shared
   edge:
   - `Right` trigger → target is to the right → land at `x = margin`
   - `Left` trigger → target is to the left → land at `x = target.width - margin`
   - `Bottom` trigger → target is below → land at `y = margin`
   - `Top` trigger → target is above → land at `y = target.height - margin`
4. Convert back to target-local coordinates; the caller rounds and bounds the
   result to `[0, dimension - 1]` before sending it.

## Wayland runtime

`wayland::run` binds:

- `wl_compositor` (v1–6), `wl_shm` (v1–2), `wl_seat` (v1–8)
- every `wl_output` (v1–4) — v4+ is required for `wl_output.name`
- `zwlr_layer_shell_v1` (v1–5)
- `zwlr_virtual_pointer_manager_v1` (v1–2)

An initial roundtrip collects output names. Each unique trigger target output
gets one `zwlr_virtual_pointer_v1` created with
`create_virtual_pointer_with_output(seat, target_output)`, so absolute motion
coordinates are relative to that target output.

For every trigger, a `wl_surface` and `zwlr_layer_surface_v1` are created on the
trigger output:

- layer: `Overlay`
- namespace: `"edge-warp"`
- keyboard interactivity: `None`
- size: `(width, seg_len)` for side edges, `(seg_len, width)` for top/bottom
- anchors: primary edge from `Trigger::edge` plus the corner from
  `Trigger::corner`
- buffer: transparent `ARGB8888` `wl_shm` buffer backed by `memfd_create`,
  allocated to the trigger surface size

Each layer surface is committed empty and waits for `Configure`; on configure it
acks, attaches its buffer, damages its full size and commits.

### Pointer state machine

State tracks `armed` (initially `true`) and `current_surface`:

- `Enter` on one of our trigger surfaces: remember the surface and call `warp`.
- `warp`: if `armed`, compute target coordinates, set `armed = false`, send
  `motion_absolute(time, x, y, target_width, target_height)`, then `frame()` and
  flush the connection. Detailed logging only happens with `--verbose`.
- `Motion` while `armed`: fallback for a pointer that was already inside a
  trigger when it became ready; warps via the current surface.
- `Leave`: clear `current_surface` and set `armed = true` again.

Because the pointer is teleported to the target output, the compositor sends
`Leave` for the trigger surface, re-arming the warp for the next crossing.

`Closed` on any layer surface stops the run loop; `running` starts as `true`.

## Limitations and design constraints

- **Static layout snapshot**: outputs are queried once at startup. Changing
  arrangement/resolution/scale requires restarting the daemon.
- **WLR protocol requirement**: the runtime needs `wlr-layer-shell` and
  `wlr-virtual-pointer`, plus `wl_output` v4 names. Compositors without these
  (COSMIC, KDE, GNOME) need a different backend/runtime.
- **One process per compositor session**: surfaces are keyed by output name;
  outputs must have unique names.
- **No config file yet**: options are CLI flags only.
- **Live behavior is not covered in CI**: geometry and parsers have unit tests,
  but actual pointer warping must be verified manually on a Wayland session (see
  [TESTING.md](TESTING.md)).
