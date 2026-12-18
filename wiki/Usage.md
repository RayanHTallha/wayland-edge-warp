# Usage

Run `wayland-edge-warp` inside your Wayland session. It stays in the
foreground while it waits for the pointer to hit an uncovered monitor edge.

```sh
wayland-edge-warp
```

You should only run one instance per session.

## Options

```text
--compositor <NAME>     Compositor backend: auto, niri, sway, hyprland [default: auto]
--margin <PX>           Distance from the target edge to land the pointer [default: 4]
--trigger-width <PX>    Thickness of the invisible edge trigger surface [default: 2]
--dry-run               Print detected warp triggers and exit without connecting to Wayland
--verbose               Log pointer warps and detailed diagnostics
-h, --help              Print help
-V, --version           Print version
```

### `--compositor`

Default `auto` detects niri, Sway or Hyprland from the session environment
variables, then falls back to checking `niri`, `swaymsg` and `hyprctl` on
`PATH`. Use it explicitly if auto-detection picks the wrong one:

```sh
wayland-edge-warp --compositor niri
wayland-edge-warp --compositor sway
wayland-edge-warp --compositor hyprland
```

`hypr` is accepted as an alias for `hyprland`.

### `--margin`

How far inside the adjacent monitor the pointer lands, in logical pixels.
Default `4`. Must be a non-negative number.

```sh
wayland-edge-warp --margin 8
```

A larger margin makes the landing spot farther from the edge; very small
targets automatically halve the margin so the pointer stays inside.

### `--trigger-width`

Thickness of the invisible overlay surface placed on the blocked edge segment,
in pixels. Must be between 1 and 64; default `2`.

If fast mouse movement occasionally skips over the trigger, try:

```sh
wayland-edge-warp --trigger-width 4
```

### `--dry-run`

Prints every detected warp trigger and exits **without connecting to Wayland**:

```sh
$ wayland-edge-warp --dry-run
trigger on right edge of DP-1 y=[720,1080) len=360 width=2 -> DP-2
```

This is the best first diagnostic: if the segments are wrong or missing, see
[Troubleshooting](Troubleshooting).

### `--verbose`

Logs each layer surface as it becomes ready and every pointer warp to stderr:

```text
[wayland-edge-warp] using niri backend
[wayland-edge-warp] layer surface ready (configured 2x360) for trigger on right edge of DP-1 ...
[wayland-edge-warp] running with 1 trigger surface(s)
[wayland-edge-warp] pointer on DP-1 (1.0,120.0) -> DP-2 local (4,120)
```

## Behaviour notes

- **Static layout**: outputs are read once at startup. Restart the daemon after
  changing monitor arrangement, resolution or scale.
- **All blocked segments**: a monitor with offset neighbours can have multiple
  segments (for example top and bottom parts of its right edge), and vertically
  stacked monitors are handled too.
- **No wall**: if monitors are aligned with no uncovered edges, the program
  prints `no blocked monitor edges found; nothing to do` and exits with status
  `0`.
- **Exit codes**: `0` success, `1` backend/Wayland error, `2` invalid command
  line arguments.
- **Normal use is quiet**: only startup/errors are printed to stderr unless
  `--verbose` is given.

## Example: inspect then run

```sh
wayland-edge-warp --dry-run --verbose
wayland-edge-warp --margin 4 --trigger-width 3 --verbose
```

To start it automatically, see [Autostart](Autostart).
