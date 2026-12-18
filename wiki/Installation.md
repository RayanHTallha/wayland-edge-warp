# Installation

You can install a prebuilt release with the install script, download a release
archive manually, or [build from source](Build-from-Source).

## Requirements

- Linux on x86_64 or aarch64
- A supported Wayland compositor (niri tested; Sway and Hyprland implemented and
  awaiting testing)
- `curl` or `wget`, `tar`, and `sha256sum` (or `shasum`) for the prebuilt
  installer

No root privileges are needed for the default per-user install.

## Install script (recommended)

```sh
curl --proto '=https' --tlsv1.2 -fsSL \
  https://raw.githubusercontent.com/RayanHTallha/wayland-edge-warp/main/install.sh | bash
```

This downloads the latest GitHub release for your CPU architecture, verifies
the SHA-256 checksum, and installs these binaries to `~/.local/bin`:

- `wayland-edge-warp` — the daemon
- `vp_move` — small debug helper for testing virtual-pointer warps

### Options

The script supports arguments after `bash -s --` when piped, or directly when
saved to a file:

```sh
curl -fsSL https://raw.githubusercontent.com/RayanHTallha/wayland-edge-warp/main/install.sh \
  | bash -s -- [OPTIONS]
```

| Option | Description |
|---|---|
| `--version <VER>` | Install a specific release tag, e.g. `v0.1.0` (default: latest) |
| `--dir <PATH>` | Install directory (default: `~/.local/bin`) |
| `--system` | Install to `/usr/local/bin` using `sudo` |
| `--from-source` | Clone the GitHub repository, build with Cargo, and install |
| `--source-ref <REF>` | Branch/tag to build with `--from-source` (default: `main`) |
| `--with-service` | Also install a systemd **user** service file |
| `--uninstall` | Remove the installed binaries (and service file, if present) |
| `-h`, `--help` | Show help |

Examples:

```sh
# Specific version
... | bash -s -- --version v0.1.0

# System-wide install
... | bash -s -- --system

# Build from source through the same script
... | bash -s -- --from-source

# Install a systemd user unit alongside the binary
... | bash -s -- --with-service

# Remove installed files
... | bash -s -- --uninstall
```

`--from-source` requires `git` and a Rust toolchain (1.75+). `--with-service`
writes `~/.config/systemd/user/wayland-edge-warp.service` and runs
`systemctl --user daemon-reload` if available; it does **not** enable or start
the service. See [Autostart](Autostart) for enabling it.

## Manual download

1. Open the [releases page](https://github.com/RayanHTallha/wayland-edge-warp/releases).
2. Download the archive matching your CPU:
   - `wayland-edge-warp-x86_64-unknown-linux-gnu.tar.gz`
   - `wayland-edge-warp-aarch64-unknown-linux-gnu.tar.gz`
3. Download `SHA256SUMS` from the same release and verify:
   ```sh
   sha256sum -c --ignore-missing SHA256SUMS
   ```
4. Extract and install:
   ```sh
   tar -xzf wayland-edge-warp-x86_64-unknown-linux-gnu.tar.gz
   install -Dm755 wayland-edge-warp-x86_64-unknown-linux-gnu/wayland-edge-warp \
     ~/.local/bin/wayland-edge-warp
   install -Dm755 wayland-edge-warp-x86_64-unknown-linux-gnu/vp_move \
     ~/.local/bin/vp_move
   ```

## Make sure `~/.local/bin` is on `PATH`

The installer warns if `~/.local/bin` is not on your `PATH` and prints the
command for your shell. If `wayland-edge-warp: command not found` appears after
installing:

**fish:**

```fish
fish_add_path ~/.local/bin
```

**bash / zsh:** add this line to `~/.profile` or `~/.zshrc`:

```sh
export PATH="$HOME/.local/bin:$PATH"
```

Open a new terminal (or restart your shell) and confirm:

```sh
command -v wayland-edge-warp
wayland-edge-warp --version
```

If you prefer not to change `PATH`, call the full path
(`~/.local/bin/wayland-edge-warp`) in commands and in your compositor's
autostart entry.

## Uninstall

With the install script:

```sh
... | bash -s -- --uninstall
```

Add `--system` or `--dir <PATH>` if you installed to a non-default location.
For a manual install, remove the binaries from `~/.local/bin` (or
`/usr/local/bin`) and optionally delete the service file at
`~/.config/systemd/user/wayland-edge-warp.service`.
