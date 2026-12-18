# Releasing

Releases are built and published by GitHub Actions when a `v*` tag is pushed.

## Prerequisites

- All CI checks pass on `main`.
- `CHANGELOG.md` is updated for the release.
- The version in `Cargo.toml` is bumped (semantic versioning) and `Cargo.lock`
  is updated (`cargo check`).
- You have push access to `main` and tags on
  `https://github.com/RayanHTallha/wayland-edge-warp`.

## Steps

1. Update `Cargo.toml`:
   ```toml
   version = "0.2.0"
   ```
2. Update `Cargo.lock` and verify:
   ```sh
   cargo check --locked
   cargo test --locked
   ```
3. Move the `[Unreleased]` notes in `CHANGELOG.md` under the new version
   heading with the release date, and update the compare links at the bottom.
4. Commit the release prep:
   ```sh
   git add Cargo.toml Cargo.lock CHANGELOG.md
   git commit -m "Release v0.2.0"
   ```
5. Tag and push:
   ```sh
   git tag -s v0.2.0 -m "wayland-edge-warp v0.2.0"
   git push origin main
   git push origin v0.2.0
   ```
6. The **Release** workflow builds native x86_64 and aarch64 Linux binaries,
   packages them as:
   - `wayland-edge-warp-x86_64-unknown-linux-gnu.tar.gz`
   - `wayland-edge-warp-aarch64-unknown-linux-gnu.tar.gz`
   - `SHA256SUMS`
   and creates a GitHub Release with generated notes.
7. Verify the release:
   - download links and checksums are present;
   - `install.sh` works from a clean machine/home with the default latest
     release, e.g. `... | bash -s -- --version v0.2.0 --dir /tmp/test-bin`;
   - `--system`, `--from-source` and `--uninstall` paths still behave.

## Install script contract

The installer depends on these release asset names and the `SHA256SUMS` file
format (`<sha256>  <filename>`). Keep the workflow and `install.sh` in sync if
artifact naming changes.

The tarball contains:

```text
wayland-edge-warp-<target>/
  wayland-edge-warp
  vp_move
  README.md
  LICENSE-MIT
  LICENSE-APACHE
```
