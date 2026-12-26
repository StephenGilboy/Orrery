### D-105 What CI keeps between runs, and what it runs on macOS [ENGINEERING 2026-12-25]

The workflow `check` keeps the compiled dependencies and the crates Cargo downloaded, with `actions/cache` pinned by commit. Only a push to `main` saves them, and it always compiles everything from nothing, so no cache is ever made from another one. A pull request reads them. Our own crates are never kept. The key is the hash of `Cargo.lock`, the root `Cargo.toml`, `rust-toolchain.toml` and the gate's Dockerfile, without a fallback to an older key. A cache holds for one checkout path only, since Cargo writes that path into its folder.

Dependencies are compiled with `opt-level = 1` in the `dev` profile, our own code is not.

A second workflow, `macos`, runs three commands on the standard runner `macos-26`: clippy with the gate's rules, a build of both programs, and the tests, without comparing stored images. The gate's suite holds both workflows to their exact steps. `check.sh` stays the one thing that says whether a change is good (D-21). The macOS job stands beside it, and whether `main` requires it is Stephen's.

*Why:* A check had grown to between 6 and 10 minutes, half of it spent on compiling what had not changed and on slow code in the libraries that draw. The optimised dependencies take longer to compile, which only pays when they are kept. A cache decides what a check runs, so it may come only from code that is merged. The macOS job sees what the Linux container can't: code compiled only there (FU-0007), and paths that have two spellings (FU-0021).

*Way back:* Delete the two cache steps, the profile's lines or `macos.yml`, each on its own, with its rules in `development/scripts/tests/gate/workflow_rules.py`.
