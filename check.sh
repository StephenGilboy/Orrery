#!/usr/bin/env bash
# The gate (D-21). Locally and in CI, this is the one thing that says whether a change is good.
#   ./check.sh
# Outside its container it builds the image from development/gate/Dockerfile and runs itself
# in it (D-57, D-59). Inside, it runs each step and stops at the first that fails. The last
# line is OK, or FAILED with the step. Exit 0 green, 1 not, 2 on bad usage.
# The first half runs on macOS too, so it keeps to bash 3.2.
set -euo pipefail

if [[ $# -gt 0 ]]; then
  echo "usage: ./check.sh (it takes no arguments)" >&2
  exit 2
fi
cd "$(dirname "${BASH_SOURCE[0]}")"
root=$(pwd -P)
gate=$root/target/gate

fail() {
  echo "FAILED: $1"
  exit 1
}

step() {
  local name=$1
  shift
  echo "==> $name"
  "$@" || fail "$name"
}

run_steps() {
  export CARGO_HOME=$gate/cargo CARGO_TARGET_DIR=$gate/build
  step "settings" python3 -I development/gate/settings.py
  step "format" cargo fmt --all --check
  step "lint" cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
  step "process ban" python3 -I development/gate/process_ban.py .
  step "tests" cargo test --workspace --all-features --locked
  step "gate suite" python3 -I -m unittest discover -s development/scripts/tests/gate
  echo "OK"
}

run_in_container() {
  local name common certificate status=0
  local build=(--platform linux/amd64 --provenance=false --file development/gate/Dockerfile --iidfile "$gate/image")
  local run=(--rm --init --platform linux/amd64 --user "$(id -u):$(id -g)" --workdir "$root")

  if ! docker info > /dev/null 2>&1; then
    echo "Docker does not answer. Start Docker Desktop, or in an agent's container run:"
    echo "  (setsid dockerd > /tmp/dockerd.log 2>&1 &)"
    fail "docker"
  fi

  # Docker can't make this folder inside a checkout that is mounted read-only.
  mkdir -p "$gate"
  rm -f "$gate/image"
  run+=(--mount "type=bind,src=$root,dst=$root,readonly")
  # The .git of a linked worktree is a file that points into the main checkout.
  common=$(git rev-parse --path-format=absolute --git-common-dir) || fail "git"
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

  step "image" docker build "${build[@]}" .
  docker run "${run[@]}" "$(cat "$gate/image")" ./check.sh || status=$?
  # From 125 on, Docker could not start the gate, which has then not said so itself.
  if [[ $status -ge 125 ]]; then fail "container"; fi
  exit "$status"
}

if [[ -n ${ORRERY_IN_GATE:-} ]]; then
  run_steps
else
  run_in_container
fi
