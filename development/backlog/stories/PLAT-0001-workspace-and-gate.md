---
id: PLAT-0001
context: Platform
epic: PLAT
title: Workspace, lints and the gate
status: done
type: platform
wave: 0
branch: story/PLAT-0001-workspace-and-gate
model_tier: mid
paths:
  - Cargo.toml
  - Cargo.lock
  - rust-toolchain.toml
  - clippy.toml
  - ".gitignore"
  - ".dockerignore"
  - "crates/**"
  - check.sh
  - "development/gate/**"
  - "development/scripts/tests/gate/**"
  - ".github/workflows/check.yml"
depends_on: []
decisions: [D-10, D-21, D-23, D-29, D-35, D-40, D-41, D-55, D-57, D-59]
blocked_by_oq: []
acceptance:
  - "check.sh exits 0 on the new workspace, locally and in CI, inside a container it builds from development/gate/Dockerfile, whose Ubuntu base image is pinned by digest and whose packages come from a dated snapshot of Ubuntu's archive"
  - "check.sh passes when it is run from a linked worktree, and git works inside the container there"
  - "check.sh passes in an agent's cloud container, where the network goes through a proxy with a CA certificate of its own; the notes hold that run, and nothing of the proxy or the certificate is left in the image"
  - "check.sh exits non-zero on an unwrap(), expect() or panic! outside tests and on an unsafe block anywhere; the first three pass inside tests"
  - "check.sh exits non-zero on any use of std::process or tokio::process in the workspace, tests included"
  - "A test reads the CI workflow and fails if it has a build step besides check.sh, names a container image of its own, or gives its token more than reading the contents"
security:
  - "Given a workflow, changed or added, that has a build step, a container, a wider token, an action not pinned by commit id or a trigger that runs with this repository's rights, when the gate runs, then it fails and names what it found"
  - "Given a proxy address and a certificate in the environment, when the image is built and the gate runs, then neither the address nor the certificate is on a command line or in the image"
  - "Given a settings file of Cargo, clippy or rustfmt beside the code, committed build output, or a crate built from outside the workspace, when the gate runs, then it fails and names it"
tasks:
  - "The manifest, the seven crates and their empty modules"
  - "The lints and the process ban"
  - "The Dockerfile and check.sh"
  - "The CI workflow, with actions pinned by commit id"
---

## Intent
Every later story starts from one workspace and is judged by one gate, so a rule is enforced the same way on any machine and in CI. This goes first, alone, because everything else is built on it, so it holds only what makes the gate work.

## Interface
Seven crates under `crates/`: `core`, `git`, `index`, `store`, `service`, `app`, `mcp`, with the dependencies `development/architecture.md` allows. The package in `crates/core` is named `core-rules`, because one named `core` breaks every crate that uses it (D-55). Each module is a folder with a `mod.rs`, already declared in its `lib.rs` (D-41):

- `core`: `model`, `change/kinds`, `change/functions`, `change/lines`, `steps`, `walk`, `map`
- `git`: `repo`, `commits`, `changes`, and `fixtures` behind the feature `fixtures`
- `index`: `functions/rust`, `functions/typescript`, `packages`
- `store`: `cache`, `state`
- `service`: `folder`, `snapshot`, `open`, `api/commands`, `api/queries`, `socket`
- `app`: `look`, `strata`, `panels`, `shell`, `wire`, and a `main.rs`
- `mcp`: a `main.rs`

## Notes
- `check.sh` starts the container itself when it is not already inside it, and the workflow only calls `check.sh` (D-57). Agent containers have Docker, but its daemon may have to be started first.
- The proxy, tried on Dec 23, 2026: a plain `docker build` failed on the network and on the certificate. It worked with `--network host`, the proxy's variables passed in and the CA certificate installed. When the environment has no proxy, `check.sh` passes none. Give the certificate to the build as a secret mount, not with `COPY`, and with mode 0444, since apt reads it as a user of its own. `deb.debian.org` and `snapshot.debian.org` can't be reached from there; `snapshot.ubuntu.com`, `static.rust-lang.org` and the crates registry can.
- A linked worktree's `.git` is a file that points into the main checkout. With only the worktree mounted, git inside the container says `not a git repository`. Mount the folder that `git rev-parse --git-common-dir` names too, at the same path and read-only.
- The image needs Python 3 and git as well as the Rust toolchain: the Platform stories are Python scripts tested against small git repositories. The process ban is for Rust code in the workspace, not for these scripts.
- `fn main` returns a `Result`, since `std::process::ExitCode` falls under the ban too.
- A file under `crates/*/tests/` starts with a `//!` line and `#![cfg(test)]`. Without the first it fails on a missing doc comment; without the second its helpers may not use `unwrap`, since clippy counts only `#[test]` functions and `#[cfg(test)]` code as tests.
- The process ban is clippy and a scan of the source text (D-59).
- Until PLAT-0009 there is no runner for suites: `check.sh` runs this story's own suite, `development/scripts/tests/gate/`, by name. It prints each step's name as it starts, and ends with OK or with FAILED and the step.
- Polyphony's `development/scripts/check.sh` is 999 lines, most of it for Workers and deploys. Take its shape, not the whole.
- The first real call is CI on this story's own pull request. It changes `.github/` and `check.sh`, so Stephen merges it, and HUMAN-05 follows.

## Out of scope
The checks on dependencies and secrets, the full report and the runner for suites (PLAT-0009). The backlog lint (PLAT-0002), a macOS job (PLAT-0008), a graphics driver in the image (APP-0001 adds what it needs).
