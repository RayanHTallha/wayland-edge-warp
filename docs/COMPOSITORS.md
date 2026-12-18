# Compositor backends

`wayland-edge-warp` separates **layout discovery** (compositor-specific) from
**input warping** (shared WLR protocols). A compositor needs all three of the
following for the current runtime to work:

1. A way to query outputs with their logical layout rectangles.
2. `zwlr_layer_shell_v1` (overlay surfaces with no keyboard focus).
3. `zwlr_virtual_pointer_manager_v1` (absolute pointer motion injection).

`wl_output` version 4 or newer is also required so outputs can be matched by
their `wl_output.name` event.

## Capability matrix

| Compositor | Query command | Env var (auto-detect) | Layer shell | Virtual pointer | Status |
|---|---|---|---|---|---|
| niri | `niri msg -j outputs` | `NIRI_SOCKET` | ✅ | ✅ | ✅ Tested |
| Sway | `swaymsg -t get_outputs -r` | `SWAYSOCK` | ✅ | ✅ | 🧪 Implemented, needs testing |
| Hyprland | `hyprctl monitors -j` | `HYPRLAND_INSTANCE_SIGNATURE` | ✅ | ✅ | 🧪 Implemented, needs testing |
| COSMIC | — | — | ❌ | ❌ | ❌ Planned |
| KDE Plasma (KWin) | — | — | ❌ | ❌ | ❌ Planned |
| GNOME (Mutter) | — | — | ❌ | ❌ | ❌ Planned |

## niri (tested)

- Command: `niri msg -j outputs`
- Response: JSON object keyed by output name; each entry has a `logical` object
  with `{x, y, width, height}`. Entries without a logical rect are skipped.
- Detection: `NIRI_SOCKET` environment variable, or `niri` on `PATH`.
- This is the reference backend and the only one manually tested on real
  hardware so far.

## Sway (implemented, testing wanted)

- Command: `swaymsg -t get_outputs -r`
- Response: JSON array with `name`, `active`, and layout `rect`
  (`{x, y, width, height}`). Inactive outputs and zero-sized rects are filtered
  out.
- Detection: `SWAYSOCK` environment variable, or `swaymsg` on `PATH`.
- Sway's `rect` is already in logical layout coordinates. Please report results
  with scaling, output transforms and multi-GPU setups.

## Hyprland (implemented, testing wanted)

- Command: `hyprctl monitors -j`
- Response: JSON array with `name`, `x`, `y`, `width`, `height`, `scale`,
  `transform`, `disabled`. Disabled outputs and zero-sized entries are skipped.
- Hyprland reports `x`/`y` in layout (logical) coordinates but `width`/`height`
  for the physical mode, so the backend converts:
  `logical = round(size / scale)`. Odd transforms (90°/270°) swap width/height
  first.
- Detection: `HYPRLAND_INSTANCE_SIGNATURE`, or `hyprctl` on `PATH`.
- Fractional scaling and rotated monitors are the areas most in need of test
  reports.

## COSMIC, KDE Plasma, GNOME (planned)

These compositors do not implement the WLR layer-shell and virtual-pointer
protocols, so adding a layout parser is not sufficient. Future work needs a
different mechanism, for example:

- **KDE Plasma**: KWin script/effect or a KWin DBus interface to observe the
  cursor and move it, plus a KWin output-layout query.
- **GNOME**: a GNOME Shell extension using Meta APIs for output layout and
  pointer warp.
- **COSMIC**: check available compositor protocols/APIs and implement a
  dedicated backend once feasible.

If you want to implement support for one of these, open an issue to discuss the
design first.

## Adding a new WLR-based compositor

1. Add a module in `src/backends/` with:
   - `pub fn parse_outputs(json: &str) -> Result<Vec<Output>, BackendError>` that
     returns logical rects and unit tests using JSON fixtures;
   - a unit struct implementing `OutputBackend` that calls
     `run_json_command` and then `parse_outputs`.
2. Add a `Compositor` variant, parser alias, and match arms in
   `src/backends/mod.rs`. Use an environment variable for auto-detection before
   falling back to a `PATH` command check.
3. Add parser tests (active/inactive outputs, scaling, rotations, invalid JSON).
4. Update the tables in `README.md`, this file and
   `wiki/Supported-Compositors.md`.
5. Test live and include `--dry-run` output and compositor version in your PR.
