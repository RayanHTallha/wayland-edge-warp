# Autostart

`wayland-edge-warp` must run inside your graphical Wayland session with access
to `WAYLAND_DISPLAY`. Choose the method that matches your compositor.

## niri

Edit `~/.config/niri/config.kdl` and add:

```kdl
spawn-at-startup "wayland-edge-warp"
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

Then reload Sway (`swaymsg reload`).

## Hyprland

Edit `~/.config/hypr/hyprland.conf` and add:

```
exec-once = wayland-edge-warp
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
