# How It Works

## The edge wall problem

When two monitors are arranged side by side but do not have identical heights
or are vertically offset, part of one monitor's edge has **no monitor on the
other side**. Compositors usually stop the pointer there — an invisible wall.

```
Monitor layout (top-aligned, different heights):

   ┌────────────────────────────┐
   │                            │
   │          DP-1              │      ┌──────────────┐
   │        1920x1080           │      │    DP-2      │
   │                            │      │   1280x720   │
   │                            │      └──────────────┘
   │                            │
   └────────────────────────────┘
                                ^
                     this edge segment has no screen
                     across it — the pointer hits a wall
```

The same thing happens vertically when one monitor is stacked above another
and is wider or offset.

## What wayland-edge-warp does

1. **Reads the layout** by asking the compositor for its outputs and their
   logical positions/sizes (for niri: `niri msg -j outputs`).
2. **Finds the blocked segments**: every edge portion that faces empty space
   instead of another monitor. Both sides of horizontal seams and top/bottom
   edges of vertical stacks are checked, and a single monitor can have several
   blocked segments.
3. **Places invisible trigger strips** on those segments. Each strip is a thin
   (2 px by default), completely transparent, click-through overlay surface
   attached to the edge. The keyboard is never grabbed and you cannot see it.
4. **Watches the pointer**: when the pointer enters a trigger strip, the
   program sends an absolute pointer motion through the compositor's virtual
   pointer interface:
   - the coordinate **along** the edge is kept (same height on the other
     monitor), clamped so it stays inside the target monitor;
   - the pointer lands a small **margin** (4 px by default) inside the shared
     edge of the target monitor.

```
Pointer leaves DP-1's uncovered right edge at y = 800:

   DP-1 right edge (x=1920)                DP-2 left edge (x=1920)
   y=800  ── pointer hits trigger           lands at x = 1924, y = 716
                                             (y clamped to DP-2's height
                                              minus margin)
```

5. **Re-arms** after the pointer leaves the trigger strip, so crossing back and
   forth keeps working.

## Why does the pointer sometimes land at the top/bottom of the other monitor?

If the blocked segment is below a shorter monitor (as in the picture), the
whole segment is at a height that does not exist on the shorter monitor. The
pointer therefore lands as close as possible — the bottom margin of the target
monitor. If monitors overlap vertically, the pointer keeps its relative height.

## Static layout

The layout is read **once when the program starts**. If you rearrange monitors,
change resolution or scaling, or plug in a new display, restart
`wayland-edge-warp`.

## Why WLR protocols?

Layer-shell and virtual-pointer are widely supported by wlroots-based
compositors (and niri), allowing one input implementation to work across
several compositors. Only the small "query outputs" step differs per
compositor. Compositors without these protocols need dedicated backends — see
[Supported Compositors](Supported-Compositors).
