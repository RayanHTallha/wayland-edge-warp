# Autostart

`wayland-edge-warp` must run inside your graphical Wayland session with access
to `WAYLAND_DISPLAY`. Choose the method that matches your compositor.

## Before you start: make sure the command is found

Compositor autostart entries that call `wayland-edge-warp` by name need
`~/.local/bin` on the `PATH` that your compositor sees at login. Check in a
terminal inside your session:

```sh
command -v wayland-edge-warp
```

If it prints nothing, add `~/.local/bin` to your shell:

- **fish:** `fish_add_path ~/.local/bin`
- **bash / zsh:** add `export PATH="$HOME/.local/bin:$PATH"` to your shell rc
  file (`~/.bashrc`/`~/.profile` or `~/.zshrc`) and open a new terminal.

Alternatively, skip changing `PATH` and use the full path in the autostart
entries below: `/home/<you>/.local/bin/wayland-edge-warp` (or
`$HOME/.local/bin/wayland-edge-warp` in shell-based configs). The systemd user
service installed by `install.sh --with-service` already uses the full path.

## niri

Edit `~/.config/niri/config.kdl` and add:

```kdl
spawn-at-startup "wayland-edge-warp"
```

If `wayland-edge-warp` is not on niri's `PATH`, use the absolute path instead:

```kdl
spawn-at-startup "/home/<you>/.local/bin/wayland-edge-warp"
```

With extra options:

```kdl
spawn-at-startup "wayland-edge-warp" "--verbose"
```

Reload niri config (or log out and back in).

## Sway

Edit `~/.config/sway/config` and add:

```
exec wayland-edge-warp
```

If it is not on `PATH`, use the full path:

```
exec $HOME/.local/bin/wayland-edge-warp
```

Then reload Sway (`swaymsg reload`).

## Hyprland

Edit `~/.config/hypr/hyprland.conf` and add:

```
exec-once = wayland-edge-warp
```

If it is not on `PATH`, use the full path:

```
exec-once = $HOME/.local/bin/wayland-edge-warp
```

Restart Hyprland or reload the config.

## systemd user service

A service unit is included in the repository at
`contrib/wayland-edge-warp.service` and can be installed by the install script:

```sh
# If you installed with install.sh:
... | bash -s -- --with-service
```

Or create `~/.config/systemd/user/wayland-edge-warp.service` manually:

```ini
[Unit]
Description=Warp pointer across uncovered monitor edges on Wayland
Documentation=https://github.com/RayanHTallha/wayland-edge-warp
After=graphical-session.target
PartOf=graphical-session.target

[Service]
Type=simple
ExecStart=%h/.local/bin/wayland-edge-warp
Restart=on-failure
RestartSec=2

[Install]
WantedBy=graphical-session.target
```

Adjust `ExecStart` if you installed to `/usr/local/bin` or another directory.

Enable and start it:

```sh
systemctl --user daemon-reload
systemctl --user enable --now wayland-edge-warp.service
systemctl --user status wayland-edge-warp.service
```

> **If the service fails with a Wayland connection error:** the user systemd
> manager may not have `WAYLAND_DISPLAY` in its environment. Make sure your
> compositor/session imports it, for example:
> `dbus-update-activation-environment --systemd WAYLAND_DISPLAY XDG_RUNTIME_DIR`.
> Many compositors (or `uwsm`) do this at login. As a fallback, check
> `systemctl --user show-environment | grep WAYLAND_DISPLAY` and use your
> compositor's own autostart instead.

To stop/disable:

```sh
systemctl --user disable --now wayland-edge-warp.service
```

## Verify autostart

After logging in to a fresh session:

```sh
pgrep -a wayland-edge-warp
journalctl --user -u wayland-edge-warp.service -b --no-pager   # if using systemd
```

Move the pointer across an uncovered monitor edge to confirm it warps.
