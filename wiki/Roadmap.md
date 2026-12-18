# Roadmap & TODO

This page shows what is planned for `wayland-edge-warp`. It is a living list —
the same tracker lives in `docs/ROADMAP.md` in the repository. Have an idea or
want to help? Open an issue:
<https://github.com/RayanHTallha/wayland-edge-warp/issues>

## Current TODO

### 1. Fix moving with window

Moving or dragging a window across a blocked monitor edge should behave
predictably: either the window follows through the warp cleanly, or warping is
paused while a window is being moved so the window is not dropped or misplaced.

- [ ] Reproduce and investigate window drag/move across blocked edges
- [ ] Decide and implement the expected behavior
- [ ] Test on niri and add it to the manual test checklist

### 2. Relative monitor-to-monitor movement mode

Right now the pointer lands at the closest valid point (clamped toward the
nearest corner) when the target monitor has no space at that height. A new
second mode will move **relative** between monitors instead — mapping the
pointer proportionally between the two monitor ranges rather than jumping to
the closest corner.

The existing behavior stays the default (`--mode clamp`); the new mode is
planned as `--mode relative`.

- [ ] Add relative mapping mode with CLI flag
- [ ] Confirm mapping rules for mismatched sizes/offsets
- [ ] Add unit tests and documentation
- [ ] Test on niri

### 3. KDE Plasma (KWin) support

KDE Plasma does not provide the WLR layer-shell/virtual-pointer protocols, so
it needs a dedicated KWin-based backend/runtime.

- [ ] Research KWin script/effect and DBus mechanisms
- [ ] Implement KDE backend and pointer warping
- [ ] Test on Plasma 6 Wayland with mismatched/offset monitors
- [ ] Update documentation and support tables

### 4. GNOME support

GNOME also lacks the WLR protocols and will need a GNOME Shell extension or
companion integration using Meta APIs.

- [ ] Research GNOME Shell extension approach
- [ ] Prototype/implement extension or companion daemon
- [ ] Test on GNOME Wayland with mismatched/offset monitors
- [ ] Update documentation and support tables

## Also planned

- **Community testing** for Sway and Hyprland (scaling, rotation, fractional
  scale, multi-GPU).
- **Config file** for options like compositor, margin, trigger width and mode.
- **Dynamic layout updates** — react to monitor hotplug/changes without a
  restart.
- **Packaging** — AUR, Nix flake, distro packages.
- Man page, shell completions, more tests and diagnostics.

## Done

- [x] Renamed to `wayland-edge-warp`
- [x] Backends for niri (tested), Sway and Hyprland
- [x] All blocked edge segments and vertical stacks
- [x] `--dry-run`, `--verbose`, `--margin`, `--trigger-width`, `--compositor`
- [x] Install script, systemd user unit, autostart snippets
- [x] Unit tests, CI, release workflows, developer docs and wiki
- [x] Live niri multi-monitor test passed (v0.1.0)
