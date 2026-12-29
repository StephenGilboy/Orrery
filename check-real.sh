#!/usr/bin/env bash
# The real check (D-22, D-90): opens four Pull requests of Polyphony and every Function that they
# changed, compares them with what is written down of them, and prints how long each stage took. Run
# by hand, never in CI.
#   ./check-real.sh CLONE    a full clone of Polyphony that is not bare
#   ./check-real.sh CLONE --inside PATH FUNCTION [COMMIT]
# The second prints what is inside one Function before and after, to hold against the code. FUNCTION
# is its whole name, such as BoundMotifs::check_call. COMMIT is an id, the start of one, or '#565'.
# Without it, it is the first of the four that changed the Function, or else the first that has it.
# Exit 0 if all is as written, or the Function is there. Nothing is written into the clone.
# It also runs on macOS, so it keeps to bash 3.2.
set -euo pipefail
# With it, cd would look elsewhere too, and print where it went.
unset CDPATH

root=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)

missing=()
clone=''
if [[ -z ${1:-} ]]; then
  missing+=("the path to a full clone of Polyphony: ./check-real.sh CLONE")
elif ! clone=$(cd -- "$1" 2>/dev/null && pwd -P); then
  missing+=("a folder at $1")
fi
if [[ $# -gt 1 ]] && [[ $2 != --inside || $# -lt 4 || $# -gt 5 ]]; then
  missing+=("nothing behind the clone, or a Function: --inside PATH FUNCTION [COMMIT]")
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
shift
cargo run --release --locked --quiet --package service --example real -- "$clone" "$data" ${1+"$@"}
