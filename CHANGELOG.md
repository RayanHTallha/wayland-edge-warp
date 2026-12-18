# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- Installer now prints shell-specific `PATH` instructions when `~/.local/bin`
  is not on `PATH`.
- README and wiki installation/autostart/troubleshooting guides explain adding
  `~/.local/bin` to `PATH` (fish, bash, zsh) and using the full binary path in
  autostart configs as an alternative.

## [0.1.0] - 2026-12-18

### Added

- Initial public release of `wayland-edge-warp` (renamed from `niri-edge-warp`).
- Multi-compositor layout backend abstraction with niri, Sway and Hyprland
  output query commands.
- Detection of all blocked horizontal and vertical monitor edge segments,
  including multiple segments per output.
- Transparent layer-shell trigger surfaces and virtual-pointer warping for every
  detected segment.
- CLI options: `--compositor`, `--margin`, `--trigger-width`, `--dry-run`,
  `--verbose`, `--help`, `--version`.
- Unit tests for trigger geometry, warp coordinates, CLI parsing and backend
  JSON parsers.
- Install script with release download/checksum verification, `--from-source`,
  `--system`, `--with-service` and `--uninstall`.
- Systemd user unit, autostart examples, GitHub Actions CI and release
  workflows, developer docs and user wiki.

[Unreleased]: https://github.com/RayanHTallha/wayland-edge-warp/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/RayanHTallha/wayland-edge-warp/releases/tag/v0.1.0
