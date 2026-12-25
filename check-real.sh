#!/usr/bin/env bash
# The real check (D-22, D-90): opens three Pull requests of Polyphony, compares them with what is
# written down of them, and prints how long each stage took. Run by hand, never in CI.
#   ./check-real.sh CLONE    a full clone of Polyphony that is not bare
# Exit 0 if all is as written. Nothing is written into the clone.
# It also runs on macOS, so it keeps to bash 3.2.
set -euo pipefail
# With it, cd would look elsewhere too, and print where it went.
unset CDPATH

root=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)

missing=()
clone=''
if [[ $# -ne 1 || -z ${1:-} ]]; then
  missing+=("the path to a full clone of Polyphony: ./check-real.sh CLONE")
elif ! clone=$(cd -- "$1" 2>/dev/null && pwd -P); then
  missing+=("a folder at $1")
fi
# Called through a link, it would take the folder of the link for Orrery's.
if [[ ! -f $root/crates/service/examples/real/main.rs ]]; then
  missing+=("Orrery around this script: call it where it is, not through a link")
fi
if ! command -v cargo >/dev/null; then
  missing+=("cargo, which comes with Rust: https://rustup.rs")
fi
if [[ ${#missing[@]} -gt 0 ]]; then
  printf 'missing: %s\n' "${missing[@]}"
  exit 1
fi

data=$(mktemp -d "${TMPDIR:-/tmp}/orrery-check-real.XXXXXX")
trap 'rm -rf -- "$data"' EXIT
# TMPDIR may be a relative path.
data=$(cd -- "$data" && pwd -P)

# Cargo reads its settings, and which Rust to use, from the folder it is called in. Those of the
# clone could name a program to run (D-03).
cd "$root"
cargo run --release --locked --quiet --package service --example real -- "$clone" "$data"
