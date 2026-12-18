#!/usr/bin/env bash
set -euo pipefail

REPO="RayanHTallha/wayland-edge-warp"
GITHUB_URL="https://github.com/${REPO}"
SOURCE_URL="https://github.com/${REPO}.git"

VERSION=""
INSTALL_DIR="${HOME}/.local/bin"
DIR_SET=false
SYSTEM=false
FROM_SOURCE=false
SOURCE_REF="main"
WITH_SERVICE=false
UNINSTALL=false
TMP_DIR=""

usage() {
  cat <<'EOF'
Install wayland-edge-warp from a GitHub release or from source.

USAGE:
  install.sh [OPTIONS]

OPTIONS:
  --version <VER>       Install a specific release tag (e.g. v0.1.0); default: latest
  --dir <PATH>          Install directory (default: ~/.local/bin)
  --system              Install to /usr/local/bin using sudo
  --from-source         Clone the GitHub repository and build with Cargo
  --source-ref <REF>    Git branch/tag to build with --from-source (default: main)
  --with-service        Also install a systemd user service file
  --uninstall           Remove installed binaries (and service file, if present)
  -h, --help            Show this help

When piped to bash, pass options after `bash -s --`, for example:
  curl -fsSL .../install.sh | bash -s -- --system
EOF
}

info() {
  printf '==> %s\n' "$*"
}

warn() {
  printf 'warning: %s\n' "$*" >&2
}

die() {
  printf 'error: %s\n' "$*" >&2
  exit 1
}

cleanup() {
  if [ -n "${TMP_DIR}" ] && [ -d "${TMP_DIR}" ]; then
    rm -rf -- "${TMP_DIR}"
  fi
}

trap cleanup EXIT

need_cmd() {
  if ! command -v "$1" >/dev/null 2>&1; then
    die "required command not found: $1"
  fi
}

detect_target() {
  local os arch
  os=$(uname -s)
  if [ "$os" != "Linux" ]; then
    die "unsupported operating system: ${os} (Linux required)"
  fi
  arch=$(uname -m)
  case "$arch" in
    x86_64 | amd64)
      printf 'x86_64-unknown-linux-gnu\n'
      ;;
    aarch64 | arm64)
      printf 'aarch64-unknown-linux-gnu\n'
      ;;
    *)
      die "unsupported architecture: ${arch} (prebuilt binaries exist for x86_64 and aarch64; try --from-source)"
      ;;
  esac
}

normalize_version() {
  case "$1" in
    v*) printf '%s\n' "$1" ;;
    *) printf 'v%s\n' "$1" ;;
  esac
}

download_file() {
  local url="$1" dest="$2"
  if command -v curl >/dev/null 2>&1; then
    curl --proto '=https' --tlsv1.2 -fsSL "$url" -o "$dest"
  elif command -v wget >/dev/null 2>&1; then
    wget -q --https-only -O "$dest" "$url"
  else
    die "curl or wget is required to download release assets"
  fi
}

verify_checksum() {
  local archive="$1" sums_file="$2" name expected actual
  name=$(basename "$archive")
  expected=$(awk -v name="$name" '$2 == name || $2 == ("*" name) { print $1; exit }' "$sums_file")
  if [ -z "$expected" ]; then
    die "no checksum entry for ${name} in SHA256SUMS"
  fi
  if command -v sha256sum >/dev/null 2>&1; then
    actual=$(sha256sum "$archive" | awk '{ print $1 }')
  elif command -v shasum >/dev/null 2>&1; then
    actual=$(shasum -a 256 "$archive" | awk '{ print $1 }')
  else
    die "sha256sum or shasum is required to verify the download"
  fi
  if [ "$actual" != "$expected" ]; then
    die "checksum mismatch for ${name} (expected ${expected}, got ${actual})"
  fi
  info "checksum verified for ${name}"
}

install_binary() {
  local src="$1" name="$2"
  if [ "$SYSTEM" = true ]; then
    need_cmd sudo
    sudo install -Dm755 "$src" "${INSTALL_DIR}/${name}"
  else
    install -d "$INSTALL_DIR"
    install -m755 "$src" "${INSTALL_DIR}/${name}"
  fi
}

warn_path() {
  case ":${PATH}:" in
    *":${INSTALL_DIR}:"*) ;;
    *)
      warn "${INSTALL_DIR} is not on your PATH."
      case "${SHELL:-}" in
        */fish)
          printf '    fish: fish_add_path %s\n' "$INSTALL_DIR" >&2
          ;;
        */zsh)
          printf "    zsh:  add 'export PATH=\"%s:\$PATH\"' to ~/.zshrc\n" "$INSTALL_DIR" >&2
          ;;
        */bash)
          printf "    bash: add 'export PATH=\"%s:\$PATH\"' to ~/.profile or ~/.bashrc\n" "$INSTALL_DIR" >&2
          ;;
        *)
          printf '    Add %s to your PATH in your shell configuration.\n' "$INSTALL_DIR" >&2
          ;;
      esac
      printf '    Or use the full path in autostart configs: %s/wayland-edge-warp\n' "$INSTALL_DIR" >&2
      printf '    Restart your shell after updating PATH. Guide: https://github.com/%s/wiki/Troubleshooting\n' "$REPO" >&2
      ;;
  esac
}

install_service() {
  local unit_dir unit_file bin_path
  unit_dir="${XDG_CONFIG_HOME:-${HOME}/.config}/systemd/user"
  unit_file="${unit_dir}/wayland-edge-warp.service"
  bin_path="${INSTALL_DIR}/wayland-edge-warp"
  mkdir -p "$unit_dir"
  cat >"$unit_file" <<EOF
[Unit]
Description=Warp pointer across uncovered monitor edges on Wayland
Documentation=${GITHUB_URL}
After=graphical-session.target
PartOf=graphical-session.target

[Service]
Type=simple
ExecStart=${bin_path}
Restart=on-failure
RestartSec=2

[Install]
WantedBy=graphical-session.target
EOF
  info "installed ${unit_file}"
  if command -v systemctl >/dev/null 2>&1; then
    systemctl --user daemon-reload >/dev/null 2>&1 || true
  fi
  printf '    Enable it with: systemctl --user enable --now wayland-edge-warp.service\n'
}

uninstall_files() {
  local name path unit_file removed
  removed=false
  for name in wayland-edge-warp vp_move; do
    path="${INSTALL_DIR}/${name}"
    if [ -e "$path" ]; then
      if [ "$SYSTEM" = true ]; then
        need_cmd sudo
        sudo rm -f -- "$path"
      else
        rm -f -- "$path"
      fi
      info "removed ${path}"
      removed=true
    fi
  done
  unit_file="${XDG_CONFIG_HOME:-${HOME}/.config}/systemd/user/wayland-edge-warp.service"
  if [ -f "$unit_file" ]; then
    rm -f -- "$unit_file"
    info "removed ${unit_file}"
    if command -v systemctl >/dev/null 2>&1; then
      systemctl --user daemon-reload >/dev/null 2>&1 || true
    fi
    removed=true
  fi
  if [ "$removed" = false ]; then
    info "nothing to remove in ${INSTALL_DIR}"
  fi
}

install_from_release() {
  local target base archive sums tmp extracted
  need_cmd tar
  target=$(detect_target)
  tmp=$(mktemp -d)
  TMP_DIR="$tmp"

  if [ -n "$VERSION" ]; then
    VERSION=$(normalize_version "$VERSION")
    case "$VERSION" in
      *[!A-Za-z0-9._-]*) die "invalid version: ${VERSION}" ;;
    esac
    base="${GITHUB_URL}/releases/download/${VERSION}"
  else
    base="${GITHUB_URL}/releases/latest/download"
  fi

  archive="wayland-edge-warp-${target}.tar.gz"
  sums="SHA256SUMS"
  if [ -n "$VERSION" ]; then
    info "downloading ${archive} from ${VERSION}"
  else
    info "downloading ${archive} from the latest release"
  fi
  download_file "${base}/${archive}" "${tmp}/${archive}"
  download_file "${base}/${sums}" "${tmp}/${sums}"
  verify_checksum "${tmp}/${archive}" "${tmp}/${sums}"

  tar -xzf "${tmp}/${archive}" -C "${tmp}"
  extracted="${tmp}/wayland-edge-warp-${target}"
  if [ ! -x "${extracted}/wayland-edge-warp" ]; then
    die "archive did not contain wayland-edge-warp"
  fi

  install_binary "${extracted}/wayland-edge-warp" "wayland-edge-warp"
  if [ -f "${extracted}/vp_move" ]; then
    install_binary "${extracted}/vp_move" "vp_move"
  fi
  info "installed wayland-edge-warp to ${INSTALL_DIR}"
  warn_path

  if [ "$WITH_SERVICE" = true ]; then
    install_service
  fi
  info "done. Run 'wayland-edge-warp --dry-run' to check detected triggers."
}

install_from_source() {
  local tmp
  need_cmd git
  need_cmd cargo
  tmp=$(mktemp -d)
  TMP_DIR="$tmp"
  info "cloning ${SOURCE_URL} (${SOURCE_REF})"
  git clone --quiet --depth 1 --branch "$SOURCE_REF" "$SOURCE_URL" "${tmp}/src"
  info "building release binaries"
  CARGO_TARGET_DIR="${tmp}/target" cargo build --release --locked \
    --manifest-path "${tmp}/src/Cargo.toml"

  install_binary "${tmp}/target/release/wayland-edge-warp" "wayland-edge-warp"
  install_binary "${tmp}/target/release/vp_move" "vp_move"
  info "installed wayland-edge-warp to ${INSTALL_DIR}"
  warn_path

  if [ "$WITH_SERVICE" = true ]; then
    install_service
  fi
  info "done. Run 'wayland-edge-warp --dry-run' to check detected triggers."
}

main() {
  while [ $# -gt 0 ]; do
    case "$1" in
      -h | --help)
        usage
        exit 0
        ;;
      --version)
        [ $# -ge 2 ] || die "--version requires a value"
        VERSION="$2"
        shift 2
        ;;
      --version=*)
        VERSION="${1#*=}"
        shift
        ;;
      --dir)
        [ $# -ge 2 ] || die "--dir requires a value"
        INSTALL_DIR="$2"
        DIR_SET=true
        shift 2
        ;;
      --dir=*)
        INSTALL_DIR="${1#*=}"
        DIR_SET=true
        shift
        ;;
      --system)
        SYSTEM=true
        shift
        ;;
      --from-source)
        FROM_SOURCE=true
        shift
        ;;
      --source-ref)
        [ $# -ge 2 ] || die "--source-ref requires a value"
        SOURCE_REF="$2"
        shift 2
        ;;
      --source-ref=*)
        SOURCE_REF="${1#*=}"
        shift
        ;;
      --with-service)
        WITH_SERVICE=true
        shift
        ;;
      --uninstall)
        UNINSTALL=true
        shift
        ;;
      *)
        die "unknown option: $1 (use --help)"
        ;;
    esac
  done

  if [ "$SYSTEM" = true ]; then
    if [ "$DIR_SET" = true ]; then
      die "--system and --dir cannot be used together"
    fi
    INSTALL_DIR="/usr/local/bin"
  fi

  if [ "$UNINSTALL" = true ]; then
    uninstall_files
    return
  fi

  if [ "$FROM_SOURCE" = true ]; then
    if [ -n "$VERSION" ]; then
      die "--version cannot be combined with --from-source; use --source-ref"
    fi
    install_from_source
  else
    install_from_release
  fi
}

main "$@"
