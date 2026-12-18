# Roadmap

This is a living list, not a promise. Contributions are welcome for any item —
open an issue first for larger changes.

## Near term

- **Community testing** for Sway and Hyprland backends (scaling, rotation,
  fractional scale, multi-GPU).
- **Packaging**: AUR package, Nix flake, distro packaging docs.
- **Config file** (e.g. `~/.config/wayland-edge-warp/config.toml`) for
  compositor, margin and trigger width, alongside CLI flags.
- **Dynamic layout updates**: react to output hotplug/layout changes instead of
  requiring a restart.

## Compositor support

- **COSMIC**: investigate available protocols/APIs and implement a backend.
- **KDE Plasma (KWin)**: KWin script/effect or DBus-based runtime.
- **GNOME**: GNOME Shell extension using Meta APIs.

## Quality and tooling

- More geometry tests and property/fuzz tests for trigger detection.
- Optional integration test harness using headless compositors in CI.
- Man page and shell completions.
- Improve verbose diagnostics (surface geometry, target calculation details).
- Consider lowering the minimum trigger width or adding pointer-acceleration
  independent hysteresis if needed.

## Done

- [x] Rename from `niri-edge-warp` to `wayland-edge-warp`.
- [x] Backend abstraction with niri, Sway and Hyprland parsers.
- [x] Handle all blocked segments and vertical stacks.
- [x] CLI flags and `--dry-run`.
- [x] Install script, systemd unit, CI and release workflows.
- [x] Developer documentation and user wiki.
