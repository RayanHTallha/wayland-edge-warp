# Supported Compositors

| Compositor | Layout query | Status |
|---|---|---|
| [niri](https://github.com/YaLTeR/niri) | `niri msg -j outputs` | ✅ Tested |
| [Sway](https://swaywm.org/) | `swaymsg -t get_outputs -r` | 🧪 Implemented, testing wanted |
| [Hyprland](https://hyprland.org/) | `hyprctl monitors -j` | 🧪 Implemented, testing wanted |
| COSMIC | — | ❌ Planned |
| KDE Plasma (KWin) | — | ❌ Planned |
| GNOME (Mutter) | — | ❌ Planned |

**Status meaning**

- ✅ **Tested** — verified on real hardware with multiple monitors.
- 🧪 **Implemented, testing wanted** — parser exists and unit tests pass, but
  live multi-monitor behavior still needs reports from users.
- ❌ **Planned** — not usable yet.

## Why do COSMIC, KDE and GNOME need more than a parser?

The shared warp runtime uses two protocols from the wlroots ecosystem:

- `wlr-layer-shell` — to place invisible click-through trigger surfaces on
  monitor edges;
- `wlr-virtual-pointer` — to send absolute pointer motion to the target output.

niri, Sway and Hyprland expose these protocols. COSMIC, KDE Plasma and GNOME
do not, so they need a separate implementation (for example a KWin script or
GNOME Shell extension). See the repository's `docs/COMPOSITORS.md` for design
notes.

## niri

- Tested and recommended.
- Auto-detection uses `NIRI_SOCKET` (set inside a niri session).
- If needed: `--compositor niri`.

## Sway

- Implemented; **please report your results** using the bug report template.
- Auto-detection uses `SWAYSOCK`.
- Uses `swaymsg -t get_outputs -r`; inactive outputs are ignored.
- Test with output scaling and rotated displays if you can.

## Hyprland

- Implemented; **please report your results**.
- Auto-detection uses `HYPRLAND_INSTANCE_SIGNATURE`.
- Uses `hyprctl monitors -j`; physical mode sizes are converted to logical
  coordinates with the monitor scale, and 90°/270° transforms swap axes.
- Fractional scaling and rotation are the most useful configurations to test.

## Requesting another compositor

Open a feature request on
[GitHub Issues](https://github.com/RayanHTallha/wayland-edge-warp/issues)
with your compositor/version. If it supports `wlr-layer-shell` and
`wlr-virtual-pointer` and has a CLI/JSON output-layout query, adding a backend
is usually small. See `docs/COMPOSITORS.md` in the repository.
