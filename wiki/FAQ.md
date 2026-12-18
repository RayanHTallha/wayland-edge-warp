# FAQ

### Does it require root?

No. It runs as your normal desktop user inside the Wayland session. The
installer defaults to `~/.local/bin`; only `--system` uses `sudo`.

### Does it modify my compositor configuration?

No. It only reads output layout through the compositor's CLI and creates
overlay surfaces at runtime. You choose how to start it (see
[Autostart](Autostart)).

### Is it safe? Does it send any data anywhere?

Yes. It has no network code, no telemetry, and does not read or store personal
data. It only talks to your local compositor over Wayland and runs the local
query command (`niri msg`, `swaymsg` or `hyprctl`).

### Will I see anything on screen?

No. Trigger surfaces are completely transparent, have no keyboard
interactivity, and are only a few pixels wide on the blocked edge.

### Does it work with more than two monitors?

Yes. All uncovered horizontal and vertical edge segments across the whole layout
are detected, including multiple blocked segments on one monitor. Each segment
gets its own trigger.

### Does it support monitors stacked vertically?

Yes. Top and bottom edges of vertically adjacent monitors are handled.

### Does it support different resolutions and scaling?

It uses the compositor's logical layout coordinates. For niri and Sway the
reported rects are logical; for Hyprland physical sizes are divided by the
monitor scale. Fractional scaling on Hyprland still needs user testing — please
report results.

### Why doesn't it follow my cursor after I rearrange displays?

The layout is read once at startup. Restart `wayland-edge-warp` after changing
your monitor setup.

### Can I use different margins or a thicker trigger?

Yes:

```sh
wayland-edge-warp --margin 8 --trigger-width 4
```

- `--margin`: how many pixels inside the target monitor the pointer lands.
- `--trigger-width`: width of the invisible trigger strip.

### Why isn't it working on COSMIC, KDE Plasma or GNOME?

Those compositors do not support the WLR layer-shell and virtual-pointer
protocols this tool uses. Supporting them requires dedicated backends, which
are planned — see [Supported Compositors](Supported-Compositors).

### Why is it named wayland-edge-warp? Did it only work on niri before?

The project started as `niri-edge-warp`. Now that the input logic is shared via
WLR protocols and layout backends are pluggable, it was renamed to
`wayland-edge-warp` to reflect support for multiple Wayland compositors.

### What is `vp_move`?

A small debugging helper installed alongside the main binary:

```sh
vp_move <output> <x> <y> <extent_w> <extent_h>
```

It sends one virtual-pointer motion to the given output-local coordinates. It
is useful to check whether pointer injection works in your compositor.

### How can I help?

Test it on Sway or Hyprland and report what happens, improve docs, or add
support for another compositor. See the
[contributing guide](https://github.com/RayanHTallha/wayland-edge-warp/blob/main/CONTRIBUTING.md).
