# wayland-edge-warp

[![CI](https://github.com/RayanHTallha/wayland-edge-warp/actions/workflows/ci.yml/badge.svg)](https://github.com/RayanHTallha/wayland-edge-warp/actions/workflows/ci.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)
[![Rust](https://img.shields.io/badge/rust-1.75%2B-orange.svg)](https://www.rust-lang.org)

Fixes the multi-monitor **edge wall** on Wayland: when two monitors sit side by
side (or above and below) with different resolutions or offsets, the pointer
stops at the part of a monitor's edge that has no screen on the other side.
`wayland-edge-warp` turns those dead edge segments into invisible warp zones, so
the pointer lands on the adjacent monitor instead of getting stuck.

```
        DP-1 (1920x1080)                 DP-2 (1280x720)
   ┌────────────────────────────┐
   │                            │      ┌──────────────┐
   │                            │      │              │
   │                            │      │              │
   │                            │      └──────────────┘
   │                            │
   └────────────────────────────┘
                                  ^
                    pointer hits this uncovered edge segment
                    ("the wall") -> warped onto DP-2
```

## Features

- Detects **all** blocked edge segments on a monitor layout: left/right seams
  and vertically stacked monitors, including multiple segments on one edge.
- Uses standard WLR Wayland protocols (`wlr-layer-shell`, `wlr-virtual-pointer`)
  for input, so the warp logic is shared across compositors; only the output
  layout query is compositor-specific.
- Lightweight single Rust binary with no runtime service dependencies.
- `--dry-run` shows what would be warped without touching the pointer.
- Configurable `--margin`, `--trigger-width`, and `--compositor`.

## Supported compositors

| Compositor | Layout backend | Status |
|---|---|---|
| [niri](https://github.com/YaLTeR/niri) | `niri msg -j outputs` | ✅ Tested |
| [Sway](https://swaywm.org/) | `swaymsg -t get_outputs -r` | 🧪 Implemented, testing wanted |
| [Hyprland](https://hyprland.org/) | `hyprctl monitors -j` | 🧪 Implemented, testing wanted |
| COSMIC, KDE Plasma, GNOME | — | ❌ Planned (see [roadmap](docs/ROADMAP.md)) |

COSMIC, KDE and GNOME do not expose the WLR protocols this tool builds on, so
they need dedicated backends rather than a layout parser. See
[docs/COMPOSITORS.md](docs/COMPOSITORS.md).

## Installation

### Install script (prebuilt release)

```sh
curl --proto '=https' --tlsv1.2 -fsSL \
  https://raw.githubusercontent.com/RayanHTallha/wayland-edge-warp/main/install.sh | bash
```

The script downloads the latest GitHub release for your architecture, verifies
its SHA-256 checksum, and installs `wayland-edge-warp` (plus the `vp_move`
debug helper) to `~/.local/bin`. Useful options:

```sh
# Install a specific version
curl -fsSL https://raw.githubusercontent.com/RayanHTallha/wayland-edge-warp/main/install.sh \
  | bash -s -- --version v0.1.0

# Install system-wide to /usr/local/bin
... | bash -s -- --system

# Build and install from source instead of downloading a release
... | bash -s -- --from-source

# Install a systemd user service file as well
... | bash -s -- --with-service
```

Run `install.sh --help` (or read the script first) for all options, including
`--dir <path>` and `--uninstall`. You need `curl` or `wget`, `tar`, and
`sha256sum` (or `shasum`).

If `wayland-edge-warp: command not found` after installing, add `~/.local/bin`
to your `PATH` and restart your shell:

```sh
# fish
fish_add_path ~/.local/bin

# bash / zsh: add this line to your shell rc file
export PATH="$HOME/.local/bin:$PATH"
```

Verify with `command -v wayland-edge-warp`.

### Build from source

Requires Rust 1.75 or newer and a C linker:

```sh
git clone https://github.com/RayanHTallha/wayland-edge-warp.git
cd wayland-edge-warp
cargo build --release --locked
install -Dm755 target/release/wayland-edge-warp ~/.local/bin/wayland-edge-warp
```

Or with Cargo directly:

```sh
cargo install --path . --locked
```

See the [wiki](https://github.com/RayanHTallha/wayland-edge-warp/wiki) for
step-by-step installation, autostart and troubleshooting guides.

## Usage

Make sure `~/.local/bin` is on your `PATH` (see above), then run the daemon
inside your Wayland session:

```sh
wayland-edge-warp
```

If you prefer not to change `PATH`, use the full path
`~/.local/bin/wayland-edge-warp` in commands and autostart entries.

```text
OPTIONS:
    --compositor <NAME>     Compositor backend: auto, niri, sway, hyprland [default: auto]
    --margin <PX>           Distance from the target edge to land the pointer [default: 4]
    --trigger-width <PX>    Thickness of the invisible edge trigger surface [default: 2]
    --dry-run               Print detected warp triggers and exit without connecting to Wayland
    --verbose               Log pointer warps and detailed diagnostics
    -h, --help              Print this help
    -V, --version           Print version
```

Inspect what would be warped before running it for real:

```sh
wayland-edge-warp --dry-run --verbose
# trigger on right edge of DP-1 y=[720,1080) len=360 width=2 -> DP-2
```

Add it to your compositor's startup config (or use the included systemd user
unit) so it starts with your session:

**niri** (`~/.config/niri/config.kdl`):

```kdl
spawn-at-startup "wayland-edge-warp"
```

**Sway** (`~/.config/sway/config`):

```
exec wayland-edge-warp
```

**Hyprland** (`~/.config/hypr/hyprland.conf`):

```
exec-once = wayland-edge-warp
```

> **Note:** the monitor layout is read once at startup. Restart
> `wayland-edge-warp` after changing display arrangement, resolution or scale.

## How it works

1. Queries the compositor's outputs (name + logical position/size).
2. Finds every edge segment that touches empty space instead of another output.
3. Creates a thin, transparent, click-through `wlr-layer-shell` overlay surface
   on each segment.
4. When the pointer enters a surface, sends an absolute motion event through
   `wlr-virtual-pointer` to the adjacent output, reusing the same global
   coordinate along the edge and clamping it to the target monitor with a small
   margin.

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for the full design and
[docs/COMPOSITORS.md](docs/COMPOSITORS.md) for backend details.

## Roadmap / TODO

Track what's next on the [full roadmap](docs/ROADMAP.md) (also mirrored on the
[wiki](https://github.com/RayanHTallha/wayland-edge-warp/wiki/Roadmap)):

- [ ] **Fix moving with window** — make dragging/moving windows across blocked edges behave predictably
- [ ] **Relative monitor-to-monitor mode** — proportional movement between monitors instead of clamping to the nearest corner
- [ ] **KDE Plasma (KWin) support** — dedicated KWin-based backend
- [ ] **GNOME support** — GNOME Shell extension / Meta APIs integration

Completed: niri backend (tested), Sway and Hyprland backends, all blocked edge
segments and vertical stacks, CLI flags, installer, systemd unit, CI and docs.

## Documentation

- [Wiki](https://github.com/RayanHTallha/wayland-edge-warp/wiki) — user guides
- [Architecture](docs/ARCHITECTURE.md)
- [Compositor backends](docs/COMPOSITORS.md)
- [Testing](docs/TESTING.md)
- [Roadmap](docs/ROADMAP.md)
- [Contributing](CONTRIBUTING.md)
- [Releasing](docs/RELEASING.md)
- [Security policy](SECURITY.md)

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option. Unless you explicitly state otherwise, any contribution
intentionally submitted for inclusion in this project shall be dual-licensed as
above, without any additional terms or conditions.
