#!/usr/bin/env bash
# Builds Orrery, and the server for the Claude app, and starts it on this Mac.
#   ./run.sh
# Its log is what it writes here. It runs until you close its window or press Cmd-Q.
# macOS has bash 3.2, so it keeps to that.
set -euo pipefail
# With it, cd would look elsewhere too, and print where it went.
unset CDPATH

root=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)

missing=()
if [[ $# -ne 0 ]]; then
  missing+=("nothing after ./run.sh: you choose the folder in the window")
fi
# Asked this way, a terminal that runs under Rosetta says so too.
if [[ $(uname -s) != Darwin || $(sysctl -n hw.optional.arm64 2>/dev/null || true) != 1 ]]; then
  missing+=("a Mac with Apple silicon")
elif ! xcode-select -p >/dev/null 2>&1; then
  missing+=("Apple's command line tools: xcode-select --install")
fi
if ! command -v cargo >/dev/null; then
  missing+=("cargo, which comes with Rust: https://rustup.rs")
fi
# Called through a link, it would take the folder of the link for Orrery's.
if [[ ! -f $root/crates/app/src/main.rs ]]; then
  missing+=("Orrery around this script: call it where it is, not through a link")
fi
if [[ ${#missing[@]} -gt 0 ]]; then
  printf 'missing: %s\n' "${missing[@]}" >&2
  exit 1
fi

# Cargo reads its settings, and which Rust to use, from the folder it is called in.
cd "$root"
echo "Building Orrery. The first time takes some minutes."
cargo build --release --locked --package app --package mcp
exec cargo run --release --locked --quiet --package app --bin orrery
