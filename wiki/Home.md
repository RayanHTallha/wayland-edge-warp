# wayland-edge-warp Wiki

Welcome! `wayland-edge-warp` fixes the **multi-monitor edge wall** on Wayland:
the invisible barrier where the mouse cursor stops at the uncovered part of a
monitor's edge when neighbouring monitors have different resolutions, sizes or
offsets.

```
   ┌──────────────────────────┐
   │          DP-1            │
   │                          │   ┌─────────────┐
   │                          │   │    DP-2     │
   │                          │   │             │
   └──────────────────────────┘   └─────────────┘
                              ^
              the cursor gets stuck on this uncovered edge
              wayland-edge-warp sends it onto DP-2 instead
```

## Quick start

```sh
# Install the latest release binary to ~/.local/bin
curl --proto '=https' --tlsv1.2 -fsSL \
  https://raw.githubusercontent.com/RayanHTallha/wayland-edge-warp/main/install.sh | bash

# Check what will be warped (no pointer changes)
wayland-edge-warp --dry-run

# Run it in your Wayland session
wayland-edge-warp
```

Then add it to your compositor's autostart — see [Autostart](Autostart).

## Supported compositors

| Compositor | Status |
|---|---|
| niri | ✅ Tested |
| Sway | 🧪 Implemented, testing wanted |
| Hyprland | 🧪 Implemented, testing wanted |
| COSMIC / KDE / GNOME | ❌ Planned — need different mechanisms |

Details: [Supported Compositors](Supported-Compositors).

## Important

The monitor layout is read **once at startup**. If you change display
arrangement, resolution or scale while it is running, restart
`wayland-edge-warp`.

## Wiki pages

- [Installation](Installation) — install a prebuilt release
- [Build from Source](Build-from-Source) — compile it yourself
- [Usage](Usage) — options, dry-run and examples
- [Autostart](Autostart) — start it with your session
- [Supported Compositors](Supported-Compositors) — status and backend notes
- [How It Works](How-It-Works) — what happens under the hood
- [Troubleshooting](Troubleshooting) — fixes for common problems
- [FAQ](FAQ) — common questions
- [Roadmap](Roadmap) — what is planned

Source code, releases and issues:
<https://github.com/RayanHTallha/wayland-edge-warp>
