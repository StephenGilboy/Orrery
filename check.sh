#!/usr/bin/env bash
# The gate (D-21). Locally and in CI, this is the one thing that says whether a change is good.
#   ./check.sh          every step
#   ./check.sh STEP     that step alone; an unknown name prints the list
# Outside its container it builds the image from development/gate/Dockerfile and runs itself
# in it (D-57, D-59). Inside, it runs each step and stops at the first that fails. It ends with
# a report of what passed and what was not checked. The last line is OK, or FAILED with the step.
# Exit 0 green, 1 not, 2 on bad usage.
# What runs outside the container also runs on macOS, so it keeps to bash 3.2.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")"
root=$(pwd -P)
gate=$root/target/gate

fail() {
  echo "FAILED: $1"
  exit 1
}

# The names of the steps, in order: the fixed ones, one a suite and one a spike.
steps() {
  local folder
  printf '%s\n' settings backlog format lint lint-escapes process-ban dependencies secrets tests scripts
  for folder in development/scripts/tests/*/; do
    folder=$(basename "$folder")
    if [[ $folder != '*' && $folder != __pycache__ ]]; then echo "suite:$folder"; fi
  done
  if [[ -d spikes ]]; then
    find spikes -name target -prune -o -name Cargo.toml -print | sed 's|/Cargo\.toml$||' | LC_ALL=C sort
  fi
}

run_step() {
  case $1 in
    settings) python3 -I development/gate/settings.py ;;
    backlog) python3 -I development/scripts/backlog-lint.py ;;
    format) cargo fmt --all --check ;;
    # The second run sees the code that is there only when a feature is off.
    lint) cargo clippy --workspace --all-targets --all-features --locked -- -D warnings \
      && cargo clippy --workspace --all-targets --locked -- -D warnings ;;
    lint-escapes) python3 -I development/gate/lint_escapes.py ;;
    process-ban) python3 -I development/gate/process_ban.py . ;;
    dependencies) python3 -I development/gate/dependencies.py ;;
    secrets) python3 -I development/gate/secret_scan.py ;;
    # All targets are the examples and benches too, but not the examples in doc comments.
    tests) cargo test --workspace --all-targets --all-features --locked \
      && cargo test --workspace --doc --all-features --locked ;;
    scripts) python3 -I -m unittest discover -s development/scripts ;;
    suite:*) python3 -I -m unittest discover -s "development/scripts/tests/${1#suite:}" ;;
    # Two spikes with a package of one name would take each other's build for their own.
    # A spike may have no library, and then Cargo refuses --doc, so the first run is a plain one.
    spikes/*) export CARGO_TARGET_DIR=$gate/$1
      cargo test --manifest-path "$1/Cargo.toml" --all-features --locked \
        && cargo test --manifest-path "$1/Cargo.toml" --examples --benches --all-features --locked ;;
    *) echo "nothing runs this step"; return 1 ;;
  esac
}

run_steps() {
  local name began result failed='' report=()
  export CARGO_HOME=$gate/cargo CARGO_TARGET_DIR=$gate/build
  while read -r name <&3; do
    result="not checked"
    if [[ -z $failed && ( -z $only || $name == "$only" ) ]]; then
      echo "==> $name"
      began=$SECONDS
      if (run_step "$name"); then result=passed; else result=FAILED failed=$name; fi
      result="$result in $((SECONDS - began)) s"
    fi
    report+=("$(printf '%-16s %s' "$name" "$result")")
  done 3<<< "$names"
  echo "==> report"
  printf '%s\n' "${report[@]}"
  if [[ -n $failed ]]; then fail "$failed. To run it alone: ./check.sh $failed"; fi
  echo "OK${only:+: $only only}"
}

run_in_container() {
  local name common certificate status=0
  local build=(--platform linux/amd64 --provenance=false --file development/gate/Dockerfile --iidfile "$gate/image")
  local run=(--rm --init --platform linux/amd64 --user "$(id -u):$(id -g)" --workdir "$root")

  if ! docker info > /dev/null 2>&1; then
    echo "Docker does not answer. Start Docker Desktop, or in an agent's container run:"
    echo "  (setsid dockerd > /tmp/dockerd.log 2>&1 &)"
    fail "docker. Nothing was checked."
  fi

  # Docker can't make this folder inside a checkout that is mounted read-only.
  mkdir -p "$gate"
  rm -f "$gate/image"
  run+=(--mount "type=bind,src=$root,dst=$root,readonly")
  # The .git of a linked worktree is a file that points into the main checkout.
  common=$(git rev-parse --path-format=absolute --git-common-dir) || fail "git. Nothing was checked."
  if [[ $common != "$root/.git" ]]; then
    run+=(--mount "type=bind,src=$common,dst=$common,readonly")
  fi
  run+=(--mount "type=bind,src=$gate,dst=$gate")

  # A proxy is passed by name, so that its address is on no command line.
  local proxied=
  for name in HTTPS_PROXY https_proxy HTTP_PROXY http_proxy; do
    if [[ -n ${!name:-} ]]; then proxied=yes; fi
  done
  if [[ -n $proxied ]]; then
    build+=(--network host)
    run+=(--network host)
    for name in HTTPS_PROXY https_proxy HTTP_PROXY http_proxy NO_PROXY no_proxy; do
      if [[ -n ${!name:-} ]]; then
        build+=(--build-arg "$name")
        run+=(--env "$name")
      fi
    done
    certificate=${SSL_CERT_FILE:-${CURL_CA_BUNDLE:-}}
    if [[ -n $certificate ]]; then
      build+=(--secret "id=ca,src=$certificate")
      run+=(--mount "type=bind,src=$certificate,dst=/run/ca.pem,readonly")
      run+=(--env SSL_CERT_FILE=/run/ca.pem --env CURL_CA_BUNDLE=/run/ca.pem --env CARGO_HTTP_CAINFO=/run/ca.pem)
    fi
  fi

  echo "==> image"
  docker build "${build[@]}" . || fail "image. Nothing was checked."
  docker run "${run[@]}" "$(cat "$gate/image")" ./check.sh ${only:+"$only"} || status=$?
  # From 125 on, Docker could not start the gate or it was killed, and it has not said so itself.
  if [[ $status -ge 125 ]]; then fail "container. It stopped before the end."; fi
  exit "$status"
}

names=$(steps)
only=${1:-}
if [[ $# -gt 1 ]] || { [[ $# -eq 1 ]] && ! grep -qxF -e "$only" <<< "$names"; } || [[ $# -eq 1 && -z $only ]]; then
  printf 'usage: ./check.sh [STEP]\nThe steps:\n%s\n' "$names" >&2
  exit 2
fi

if [[ -n ${ORRERY_IN_GATE:-} ]]; then
  run_steps
else
  run_in_container
fi
