# Troubleshooting

Start every diagnosis with:

```sh
wayland-edge-warp --dry-run --verbose
```

## `could not detect a supported compositor`

None of `NIRI_SOCKET`, `SWAYSOCK`, `HYPRLAND_INSTANCE_SIGNATURE` were found and
no known query command was on `PATH`. Make sure you are running inside the
Wayland session (not over plain SSH) and choose the backend explicitly:

```sh
wayland-edge-warp --compositor niri
wayland-edge-warp --compositor sway
wayland-edge-warp --compositor hyprland
```

If you are on COSMIC, KDE Plasma or GNOME, see
[Supported Compositors](Supported-Compositors) — those are not supported yet.

## `no blocked monitor edges found; nothing to do`

The backend worked and found no edge wall. This is normal if:

- monitors are the same size and perfectly aligned;
- monitors are in a layout with no uncovered seam (e.g. one monitor only);
- the query command returned a layout different from what you expected.

Run the query command yourself and compare:

```sh
niri msg -j outputs
# or: swaymsg -t get_outputs -r
# or: hyprctl monitors -j
```

## `backend: command failed` or `could not parse output layout`

- Check the command works in the same terminal/session, e.g.
  `niri msg -j outputs`.
- Make sure the compositor's CLI is installed and matches the running
  compositor.
- For Sway/Hyprland, include the raw JSON in a bug report so parser edge cases
  can be fixed.

## `wl_output not found for ...`

The output names from the layout query did not match names from the Wayland
`wl_output` events. This can happen if an output is disabled/disconnected or
the query returns a name (`HDMI-A-1`, `DP-1`, ...) that the compositor reports
differently. Reload the compositor output config and restart the daemon. If it
persists, open an issue with `--dry-run` output and raw JSON.

## Protocol / Wayland errors on startup

Examples: failure binding `zwlr_layer_shell_v1` or
`zwlr_virtual_pointer_manager_v1`, or `wl_output` too old for names.

- The compositor must support both WLR protocols. niri, Sway and Hyprland do;
  COSMIC/KDE/GNOME do not.
- Make sure `WAYLAND_DISPLAY` and `XDG_RUNTIME_DIR` are set in the environment
  where the daemon starts.
- If started via systemd user service, see [Autostart](Autostart) about
  importing `WAYLAND_DISPLAY` into the user manager environment.

## The dry-run looks right, but the pointer does not warp

- Check you are running the daemon (not only `--dry-run`), with `--verbose`:
  you should see `layer surface ready` lines and `running with N trigger
  surface(s)`.
- Move the pointer slowly into the uncovered edge segment; the trigger strip is
  only 2 px wide by default. Try `--trigger-width 4`.
- Test the virtual-pointer protocol directly with the debug helper:
  ```sh
  vp_move DP-2 100 100 1280 720
  ```
  (output name, local x, local y, target width, target height). If that does
  not move the pointer, virtual-pointer injection is not working in your
  compositor/session — report it.
- Confirm the blocked segment really is where you are pushing the pointer
  (compare `--dry-run` ranges with your monitor arrangement).
- Check another program is not also trying to warp/grab the pointer.

## I changed monitor settings and it stopped working

The monitor layout is read once at startup. Restart `wayland-edge-warp` after
rearranging outputs or changing resolution/scale.

## `--margin` or `--trigger-width` rejected

- `--margin` must be a finite number `>= 0`.
- `--trigger-width` must be an integer from `1` to `64`.

## Install script problems

- **Checksum mismatch**: the download was corrupted or interrupted. Delete the
  partial download/temp files and rerun. Do not bypass the checksum check.
- **No prebuilt binary for my architecture**: only x86_64 and aarch64 Linux are
  published. Use `--from-source` if you have a Rust toolchain.
- **`command not found` after install**: add `~/.local/bin` to `PATH`:
  `fish_add_path ~/.local/bin` (fish) or add
  `export PATH="$HOME/.local/bin:$PATH"` to your bash/zsh rc file, then open a
  new terminal. Check with `command -v wayland-edge-warp`. For autostart,
  either fix `PATH` or use the full path
  `/home/<you>/.local/bin/wayland-edge-warp`. See [Installation](Installation)
  and [Autostart](Autostart).
- **`--from-source` fails**: ensure `git`, `cargo`/`rustc` (1.75+) and a C
  linker are installed.
- **Permission denied**: use the default per-user install, or `--system` for
  `/usr/local/bin`.

## Still stuck?

Open an issue with the details requested in `docs/TESTING.md`:
<https://github.com/RayanHTallha/wayland-edge-warp/issues>
Include compositor + version, `--dry-run --verbose` output, raw layout JSON, and
`--verbose` stderr logs.
