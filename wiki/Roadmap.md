# Roadmap

What is planned for `wayland-edge-warp`. This is a living list — see
`docs/ROADMAP.md` in the repository for the up-to-date version.

## Near term

- Community testing of the Sway and Hyprland backends (scaling, rotation,
  fractional scale, multi-GPU).
- A configuration file so options do not have to live on the command line.
- React to monitor hotplug/layout changes without restarting.
- Packaging (AUR, Nix flake, distro packages).

## Compositor support

- COSMIC
- KDE Plasma (KWin) — needs a KWin-specific mechanism
- GNOME — needs a GNOME Shell extension

## Quality of life

- Man page and shell completions
- More granular verbose diagnostics
- Headless-compositor integration tests in CI

## Already available

- niri backend (tested), Sway and Hyprland parsers
- All blocked edge segments and vertically stacked monitors
- `--dry-run`, `--verbose`, `--margin`, `--trigger-width`, `--compositor`
- Prebuilt release installer, systemd user unit, autostart snippets
- Unit tests, CI and release workflows

Have an idea? Open an issue:
<https://github.com/RayanHTallha/wayland-edge-warp/issues>
