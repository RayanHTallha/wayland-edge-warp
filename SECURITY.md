# Security Policy

## Supported versions

| Version | Supported |
|---|---|
| 0.1.x | ✅ |

## Reporting a vulnerability

Please do **not** open a public issue for security problems. Report them
privately using GitHub's
[private vulnerability reporting](https://github.com/RayanHTallha/wayland-edge-warp/security/advisories/new)
for this repository.

Include:

- A description of the issue and its impact
- Steps to reproduce or a proof of concept
- Affected version / commit and compositor environment
- Any suggested fix, if you have one

You can expect an initial acknowledgement within a few days. Please allow time
for a fix and release before public disclosure.

## Scope

`wayland-edge-warp` runs as the desktop user inside a Wayland session. It:

- executes the compositor's own CLI (`niri`, `swaymsg`, or `hyprctl`) and parses
  its JSON output;
- creates layer-shell surfaces and injects pointer motion through the
  `wlr-virtual-pointer` protocol;
- does not listen on the network, store user data, or require root privileges.

Vulnerabilities in the compositor CLI, compositor protocol implementations, or
the Rust dependencies should be reported to the respective upstream projects.
