# Build from Source

Use this guide if you prefer compiling yourself instead of downloading a
release binary.

## Prerequisites

- Rust **1.75 or newer** (install via [rustup](https://rustup.rs/))
- `git`
- A C compiler/linker such as `gcc` (needed to link the binary)

On Arch Linux:

```sh
sudo pacman -S --needed rust git base-devel
```

On Debian/Ubuntu:

```sh
sudo apt install git build-essential
# plus Rust via rustup or your distro's rustc/cargo (ensure >= 1.75)
```

## Clone and build

```sh
git clone https://github.com/RayanHTallha/wayland-edge-warp.git
cd wayland-edge-warp
cargo build --release --locked
```

The binaries are produced at:

```text
target/release/wayland-edge-warp
target/release/vp_move
```

## Install

### Per-user (recommended)

```sh
install -Dm755 target/release/wayland-edge-warp ~/.local/bin/wayland-edge-warp
install -Dm755 target/release/vp_move ~/.local/bin/vp_move
```

### System-wide

```sh
sudo install -Dm755 target/release/wayland-edge-warp /usr/local/bin/wayland-edge-warp
sudo install -Dm755 target/release/vp_move /usr/local/bin/vp_move
```

### With Cargo

```sh
cargo install --path . --locked
```

Cargo installs binaries into `~/.cargo/bin`, so make sure that directory is on
your `PATH` (or pass `--root ~/.local`).

## Verify the build

```sh
cargo test --locked
cargo run -- --version
cargo run -- --dry-run --verbose
```

The last command runs inside your Wayland session and prints the edge segments
that would be warped.

## Updating

```sh
cd wayland-edge-warp
git pull
cargo build --release --locked
install -Dm755 target/release/wayland-edge-warp ~/.local/bin/wayland-edge-warp
```

## Development

See `CONTRIBUTING.md` and `docs/` in the repository for architecture, backend
and testing details.
