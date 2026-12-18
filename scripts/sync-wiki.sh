#!/usr/bin/env bash
# Publish the Markdown pages in wiki/ to a wiki git repository.
#
# Usage:
#   scripts/sync-wiki.sh                      # GitHub wiki (default)
#   WIKI_REMOTE=<wiki-git-url> scripts/sync-wiki.sh
#   scripts/sync-wiki.sh <wiki-git-url>
set -euo pipefail

repo_root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
default_remote="https://github.com/RayanHTallha/wayland-edge-warp.wiki.git"
wiki_remote="${WIKI_REMOTE:-${1:-${default_remote}}}"

info() {
  printf '==> %s\n' "$*"
}

die() {
  printf 'error: %s\n' "$*" >&2
  exit 1
}

[ -d "${repo_root}/wiki" ] || die "wiki/ directory not found in ${repo_root}"

tmp_dir=$(mktemp -d)
cleanup() {
  rm -rf -- "${tmp_dir}"
}
trap cleanup EXIT

info "cloning wiki repository"
git clone --quiet "$wiki_remote" "${tmp_dir}/wiki"

# Replace tracked pages with the local wiki/ source.
find "${tmp_dir}/wiki" -mindepth 1 -maxdepth 1 -type f -name '*.md' -delete
cp -a "${repo_root}/wiki/." "${tmp_dir}/wiki/"

git -C "${tmp_dir}/wiki" add -A
if git -C "${tmp_dir}/wiki" diff --cached --quiet; then
  info "wiki is already up to date"
  exit 0
fi

git -C "${tmp_dir}/wiki" commit --quiet -m "Sync wiki from main"
git -C "${tmp_dir}/wiki" push --quiet origin HEAD
info "wiki published"
