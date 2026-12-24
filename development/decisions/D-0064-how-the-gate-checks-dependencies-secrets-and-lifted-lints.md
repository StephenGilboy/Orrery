### D-64 How the gate checks dependencies, secrets and lifted lints [ENGINEERING 2026-12-24]

**Dependencies.** Every version is exact, `=1.2.3`, in the workspace and in each spike. A package taken from git also names a full commit id. The Core may use only serde and thiserror, in tests also serde_json and proptest, each from crates.io. The answers come from `cargo metadata`, which sees renames, optional dependencies and patches.

**Secrets.** Gitleaks 8.30.1 comes from the project's own image, pinned by digest. It reads every commit that `HEAD` reaches, not only the branch's, and merge commits and binary files too. No file or comment in the checkout can excuse a finding. Only `development/gate/secret-rules.toml` can, and it waits for Stephen (D-63).

**Lifted lints.** `development/gate/lint_escapes.py` reads every Rust file, spikes included, and refuses an `allow` or `expect` attribute, `#[ignore]`, a `cfg` on clippy, `unsafe` in a doc example, and source taken in from a file that does not end in `.rs`.

**Spikes.** Each manifest under `spikes/` runs its tests as a step of its own. It needs its own `[workspace]` table and its own `Cargo.lock`, or Cargo refuses it. Its examples and benches run too, and it may not switch a test off.

**Manifests and Python tests.** A `Cargo.toml` outside `crates/<name>/` and `spikes/`, and a Python test that no step would run, are refused by `settings`.

*Why:* GitHub's release files are closed to agents' containers, and Docker Hub, which serves the base image, is not. The whole history needs no idea of where `main` is, and is scanned in under a second. Tried on Dec 24, 2026, gitleaks as it comes finds nothing in a merge commit or a binary file, obeys a `.gitleaksignore` that the same pull request adds, and says “no leaks” when git fails. Clippy can't see that an attribute lifted `expect_used`, which has to stay liftable for `#[tokio::main]`.

*Way back:* Gitleaks gets security patches only since 2026; Betterleaks, by the same author, is the likely next one. Scan a range of commits once the whole history is slow. Give `lint_escapes.py` a list of allowed attributes once one is needed.
