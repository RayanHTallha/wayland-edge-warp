# Contributing to wayland-edge-warp

Thanks for considering a contribution! This project is a small Rust daemon that
fixes multi-monitor edge walls on Wayland. Bug reports, compositor testing,
backend implementations, documentation improvements and packaging help are all
welcome.

By participating you agree to follow the [Code of Conduct](CODE_OF_CONDUCT.md).
Security issues should be reported privately as described in
[SECURITY.md](SECURITY.md).

## Development setup

Requirements:

- Linux with a Wayland session (for live testing)
- Rust 1.75 or newer (`rustup` recommended)
- `rustfmt` and `clippy` components

```sh
rustup component add rustfmt clippy
git clone https://github.com/RayanHTallha/wayland-edge-warp.git
cd wayland-edge-warp
cargo test
```

Run the daemon from the source tree:

```sh
cargo run -- --dry-run --verbose   # inspect detected triggers
cargo run -- --verbose             # run the warp daemon
```

Before opening a pull request, all of these must pass:

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
shellcheck install.sh scripts/*.sh
```

## Project layout

```text
src/
  main.rs            CLI entry point and orchestration
  lib.rs             Library exports (keeps modules unit-testable)
  cli.rs             Argument parsing and help text
  layout.rs          Output/LogicalRect types, backend trait, command helpers
  backends/
    mod.rs           Compositor detection and backend dispatch
    niri.rs          niri output query + parser
    sway.rs          Sway output query + parser
    hyprland.rs      Hyprland output query + parser
  trigger.rs         Pure geometry: blocked segments and warp coordinates
  wayland.rs         Wayland session, layer surfaces, pointer handling
  log.rs             Stderr logging
  bin/vp_move.rs     Debug helper that warps the pointer to a given output
docs/                Developer documentation
wiki/                User documentation source (mirrored to GitHub Wiki)
scripts/sync-wiki.sh Publish wiki/ to a wiki git repository
contrib/             systemd unit and example configuration
install.sh           Release installer / source builder
```

## Contributing a compositor backend

A compositor backend only needs to report outputs with their **logical**
layout rectangles:

1. Add `src/backends/<name>.rs` with a `pub fn parse_outputs(json: &str)` helper
   and an `OutputBackend` implementation. Keep the command runner and JSON
   parsing separate so the parser can be unit-tested with fixture strings.
2. Register the compositor in `src/backends/mod.rs` (`Compositor` enum, parser,
   `detect` and `detect_auto`). Prefer an environment variable for auto
   detection, falling back to a `PATH` lookup for the query command.
3. Add parser tests covering active/inactive outputs, scaling/transform and
   invalid JSON.
4. Verify the compositor exposes `zwlr_layer_shell_v1` and
   `zwlr_virtual_pointer_manager_v1`. If it does not, a layout parser is not
   enough — open an issue to discuss an alternative mechanism first.
5. Update [docs/COMPOSITORS.md](docs/COMPOSITORS.md), the support table in
   `README.md`, and the wiki `Supported-Compositors.md` page.
6. Include in your PR: compositor version, a sample of the JSON output, the
   `--dry-run` output, and your manual test results.

## Changing trigger geometry

Trigger detection and warp math live in `src/trigger.rs` as pure functions with
no Wayland dependencies. Every change there must come with unit tests covering
at least: equal outputs, mismatched heights/widths, vertical offsets, negative
coordinates, stacked outputs, and tiny targets (margin clamping must never
panic).

## Coding conventions

- Format with `rustfmt` and satisfy `clippy -D warnings`.
- Keep the default dependency set small; explain any new dependency in the PR.
- Keep per-warp event logs behind `--verbose` so normal use is quiet.
- Use `Result` with descriptive error messages; avoid `unwrap()` in non-test code.
- User-facing docs live in `README.md` and `wiki/`; design details go in
  `docs/`. Keep both in sync when behavior or flags change.

## Commits and pull requests

- Keep commits focused and write imperative, descriptive subjects
  (e.g. `Add sway output backend`).
- Reference related issues in the PR description and describe how you tested
  the change.
- Live Wayland behavior cannot be covered by unit tests in CI, so include a
  manual test note for anything touching `wayland.rs`.
- Update `CHANGELOG.md` under an `Unreleased` heading for user-visible changes.

## Updating the wiki

Wiki pages are edited as Markdown in `wiki/` and published with:

```sh
scripts/sync-wiki.sh
```

It publishes to the GitHub wiki by default. Set `WIKI_REMOTE` to push to a
different wiki git remote.

## Release process

Maintainers follow [docs/RELEASING.md](docs/RELEASING.md).
