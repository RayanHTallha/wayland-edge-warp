# Testing

## Automated checks

Run these locally; CI runs the same checks on every push and pull request:

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --release --locked
shellcheck install.sh scripts/*.sh
```

Unit tests cover:

- `trigger.rs`: equal outputs, mismatched heights/widths, top-bottom aligned and
  vertically offset outputs, negative coordinates, multi-output layouts,
  vertically stacked outputs, tiny-target margin clamping, descriptions, and
  warp coordinates.
- `cli.rs`: defaults, help/version, every option and `=` form, compositor
  aliases, invalid values and unknown arguments.
- `backends/*`: JSON parsing for niri, Sway and Hyprland, including filtering
  inactive/disabled outputs, scaling and transform handling.

## Manual Wayland checklist

Live pointer warping depends on compositor behavior, so run this checklist on
real hardware before a release or after touching `wayland.rs` / `trigger.rs`.

1. **See the triggers**
   ```sh
   wayland-edge-warp --dry-run --verbose
   ```
   Compare the printed segments against your real monitor arrangement. Each
   `y=[..)` / `x=[..)` range should cover only the edge portion with no
   neighbour across it.
2. **Start the daemon**
   ```sh
   wayland-edge-warp --verbose
   ```
   Check stderr for `using <backend> backend`, one `layer surface ready` line
   per trigger, and `running with N trigger surface(s)`.
3. **Cross every blocked segment** with the mouse:
   - pointer must land on the adjacent output, `margin` pixels inside its edge;
   - the coordinate along the edge should be preserved, or clamped near the
     target's ends;
   - moving back across the shared edge must not immediately re-trigger.
4. **Multi-segment layouts**: a monitor with a vertically offset neighbour
   should produce two trigger segments (top and bottom). Test both ends.
5. **Stacked monitors**: monitor above another with different width; the wider
   monitor's blocked top/bottom segment should warp to the other monitor.
6. **No wall**: equal sized/aligned monitors should print
   `no blocked monitor edges found; nothing to do` and exit 0.
7. **Flags**: verify `--margin` changes the landing inset and `--trigger-width`
   changes surface thickness (try 3–4 if a 2px trigger feels hard to hit at
   high pointer speed).
8. **Layout change**: rearrange outputs and confirm that restarting the daemon
   picks up the new layout.
9. **Debug helper** (optional):
   ```sh
   vp_move <output-name> <x> <y> <target-width> <target-height>
   ```
   Warps the pointer directly to output-local coordinates.
10. **Autostart**: verify the chosen compositor startup method or systemd user
    service starts the daemon inside a fresh session.

## Reporting a bug

Please include:

- compositor and version (e.g. `niri --version`, `sway --version`,
  `hyprctl version`)
- output of `wayland-edge-warp --dry-run --verbose`
- raw output of the compositor's output query command
- full `--verbose` stderr from the daemon
- monitor arrangement (positions, resolutions, scales, transforms), ideally a
  sketch or screenshot of the layout settings
