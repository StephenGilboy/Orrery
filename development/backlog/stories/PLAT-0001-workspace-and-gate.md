---
id: PLAT-0001
context: Platform
epic: PLAT
title: Workspace, lints and the gate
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
decisions: [D-10, D-21, D-23, D-29, D-35, D-41, D-55]
blocked_by_oq: []
acceptance:
  - "check.sh exits 0 on the new workspace, locally and in CI, inside one container image pinned by digest; a test fails if the workflow and the script name different images"
  - "check.sh exits non-zero on an unwrap(), expect() or panic! outside tests and on an unsafe block anywhere; the first three pass inside tests"
  - "check.sh exits non-zero on any use of std::process or tokio::process in the workspace, tests included"
  - "check.sh exits non-zero and names the dependency when a version is not exact, or when core gains a normal dependency other than serde and thiserror or a dev-dependency other than those, serde_json and proptest"
  - "check.sh prints each step's name, time and result; a step that did not run shows as not checked, never as passed; the last line is OK, or FAILED with the step and the command that runs it alone"
  - "A test reads the CI workflow and fails if it has a build step besides check.sh, or if its token may do more than read the contents"
  - "check.sh runs development/scripts/test_scoreboard.py, every suite under development/scripts/tests/ and the tests of every manifest under spikes/; one that does not exist yet is not a failure"
security:
  - "Given a commit on the branch that adds a fake private key or token, planted by the test, when check.sh runs, then the secret scan of the branch's commits fails and names the file without printing the secret"
tasks:
  - "The manifest, the seven crates and their empty modules"
  - "The lints and the process ban"
  - "check.sh and the image file"
  - "The secret scan, as Polyphony's secrets step does it"
  - "The CI workflow, with actions pinned by commit id"
---

## Intent
Every later story starts from one workspace and is judged by one gate, so a rule is enforced the same way on any machine and in CI. This goes first, alone, because everything else is built on it.

## Interface
Seven crates under `crates/`: `core`, `git`, `index`, `store`, `service`, `app`, `mcp`, with the dependencies `development/architecture.md` allows. The package in `crates/core` is named `core-rules`, because one named `core` breaks every crate that uses it (D-55). Each module is a folder with a `mod.rs`, already declared in its `lib.rs` (D-41):

- `core`: `model`, `change/kinds`, `change/functions`, `change/lines`, `steps`, `walk`, `map`
- `git`: `repo`, `commits`, `changes`, and `fixtures` behind the feature `fixtures`
- `index`: `functions/rust`, `functions/typescript`, `systems`
- `store`: `cache`, `state`
- `service`: `snapshot`, `open`, `api/commands`, `api/queries`, `socket`
- `app`: `strata`, `panels`, `shell`, `wire`, and a `main.rs`
- `mcp`: a `main.rs`

## Notes
- `check.sh` starts the container itself when it is not already inside it. Agent containers have Docker, but its daemon may have to be started first.
- The image needs Python 3 and git as well as the Rust toolchain: PLAT-0002 and the stories after it are Python scripts tested against small git repositories. The process ban is for Rust code in the workspace, not for these scripts.
- `fn main` returns a `Result`, since `std::process::ExitCode` falls under the ban too.
- Polyphony's `development/scripts/check.sh` is 999 lines, most of it for Workers and deploys. Take its secret scan (gitleaks, pinned by sha256) and its shape, not the whole.
- The planted fake is made when the test runs, so that no string that looks like a secret is ever committed. GitHub's own scanning would stop the push.
- The CI token can only read, so no step may count on writing a comment or a label.
- The first real call is CI on this story's own pull request. It changes `.github/` and `check.sh`, so Stephen merges it, and HUMAN-05 follows.

## Out of scope
The backlog lint (PLAT-0002), a macOS job (PLAT-0008), a graphics driver in the image (APP-0001 adds what it needs), an advisory check of dependencies (FU-0001).
