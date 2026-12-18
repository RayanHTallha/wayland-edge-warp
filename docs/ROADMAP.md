# Roadmap & TODO

This is the public task tracker for `wayland-edge-warp`. It is a living list,
not a promise. Contributions are welcome for any item — open an issue first for
larger changes.

## Current TODO

### 1. Fix moving with window

- [ ] Investigate pointer warp while a window is being moved/dragged across a
      blocked monitor edge (mouse drag and/or compositor move-window shortcut).
- [ ] Decide expected behavior: either let the window follow through the warp
      cleanly, or suppress warping while a window move/drag is active so the
      window is not dropped or misplaced.
- [ ] Test on niri and add the case to the `docs/TESTING.md` manual checklist.
- [ ] Add unit tests for any gating/state logic.

### 2. Relative monitor-to-monitor movement mode

- [ ] Keep the current behavior as the default: the pointer lands at the
      closest valid point (clamped toward the nearest corner) on the target edge.
- [ ] Add a second mode that moves **relative** between monitors instead of
      clamping to the closest corner. Planned mapping: proportional position
      mapping between the source and target monitor ranges.
- [ ] Expose it with a CLI flag (planned: `--mode clamp|relative`, default
      `clamp`) and document it. Config file support is listed below.
- [ ] Confirm exact mapping rules for mismatched sizes and vertical offsets.
- [ ] Unit tests: equal monitors, larger/smaller target, vertical offsets,
      stacked monitors, negative coordinates.
- [ ] Update the manual niri test checklist.

### 3. KDE Plasma (KWin) support

- [ ] Research KWin Wayland mechanisms (KWin script/effect, DBus interfaces,
      output layout query, pointer warp/motion control) — Plasma does not
      expose `wlr-layer-shell` / `wlr-virtual-pointer`.
- [ ] Design a KDE-specific runtime/backend without disturbing the existing WLR
      runtime (niri/Sway/Hyprland).
- [ ] Detect a Plasma Wayland session, query logical output layout, and wire
      edge detection to pointer warping.
- [ ] Test on Plasma 6 Wayland with mismatched/offset monitors.
- [ ] Update `docs/COMPOSITORS.md`, the README support table and the wiki
      `Supported-Compositors` page.

### 4. GNOME support

- [ ] Research a GNOME Shell extension approach using Meta APIs (output layout
      and pointer warp/motion) — GNOME does not expose the WLR protocols.
- [ ] Prototype/deliver the extension or companion-daemon integration and
      installation instructions.
- [ ] Handle Wayland session restrictions for pointer warping in GNOME Shell.
- [ ] Test on current GNOME Wayland with mismatched/offset monitors.
- [ ] Update `docs/COMPOSITORS.md`, the README support table and the wiki
      `Supported-Compositors` page.

## Near term

- **Community testing** for Sway and Hyprland backends (scaling, rotation,
  fractional scale, multi-GPU).
- **Config file** (e.g. `~/.config/wayland-edge-warp/config.toml`) for
  compositor, margin, trigger width and mode, alongside CLI flags.
- **Dynamic layout updates**: react to output hotplug/layout changes instead of
  requiring a restart.
- **Packaging**: AUR package, Nix flake, distro packaging docs.

## Quality and tooling

- More geometry tests and property/fuzz tests for trigger detection.
- Optional integration test harness using headless compositors in CI.
- Man page and shell completions.
- Improve verbose diagnostics (surface geometry, target calculation details).
- Consider lowering the minimum trigger width or adding hysteresis if needed.

## Done

- [x] Rename from `niri-edge-warp` to `wayland-edge-warp`.
- [x] Backend abstraction with niri, Sway and Hyprland parsers.
- [x] Handle all blocked segments and vertical stacks.
- [x] CLI flags and `--dry-run`.
- [x] Install script, systemd unit, CI and release workflows.
- [x] Developer documentation and user wiki.
- [x] Live niri multi-monitor test passed (v0.1.0).
