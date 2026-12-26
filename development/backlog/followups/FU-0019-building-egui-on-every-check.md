---
id: FU-0019
picked_up_by: "PLAT-0008"
status: "done: PLAT-0008, D-105"
---

CI keeps nothing between runs, so every check builds each dependency again, and since APP-0002 egui is one of them. This was measured on Dec 25, 2026, so that nobody has to do it again. Nothing is built. It goes with PLAT-0008, which changes the workflows too, so that Stephen reads that area once, or earlier if a check takes more than 8 minutes.

**What a check costs.** Between 4 and 7 minutes over 37 runs that day. One on `main`, 4 min 46 s from start to end: 34 s for the image, 33 s for clippy to compile, 68 s to compile the tests, about 109 s to run them, 21 s for the gate's own suite, and the rest small.

**Change 1: keep the compiled dependencies.** `actions/cache`, pinned by its commit, keeps `target/gate/build` and `target/gate/cargo`. Every check may read it and only a push to `main` saves it, so no pull request changes what another's check runs. The key is made of `Cargo.lock`, `rust-toolchain.toml`, `development/gate/Dockerfile` and the build profile. Our own crates and `incremental` are deleted before it is saved.

- Measured in a cloud container with 4 cores, outside the gate's image: clippy and the tests compile in 73 s from nothing and in 16 s with the dependencies kept.
- The build folder is 5.1 GB then, and 2.1 GB without our own crates and `incremental`, which is 1.5 GB packed with `gzip -1`. The downloaded crates come on top. GitHub keeps 10 GB for a repository for free.
- Estimated for CI: 101 s of compiling fall to about 25 s, and fetching the cache takes about 30 s. That leaves about 45 s.

**Change 2, only together with change 1:** `opt-level = 1` for the dependencies and not for our own code, under `[profile.dev.package."*"]` in the root `Cargo.toml`.

- Measured there: the 83 tests that draw the map took 11.6 s in the gate's image instead of 23 to 28 s, and every stored image still matched exactly.
- Compiling the tests from nothing took 147 s instead of 50 s, so without the cache this loses time, and so does the first check after a dependency changes.
- Not measured: the other tests with it, and clippy.

Together the check on `main` would take a little under 4 minutes instead of 4 min 46 s: 45 s less from change 1, and 11 to 16 s less for the map's tests from change 2. That is an estimate.

**What didn't help:** leaving out the debug information of the dependencies. Compiling took 82 s that way, and the folder was 3.5 GB instead of 5.1 GB.

**What it touches:** `.github/workflows/check.yml`, and `development/scripts/tests/gate/workflow_rules.py` with its test, which allow no step but the checkout and `./check.sh`. These are owner paths, so Stephen merges it. Change 2 also touches the root `Cargo.toml`, but not its lint tables. PLAT-0008's `paths` name neither `check.yml` nor `Cargo.toml`, so its plan has to add both.

**Way back:** delete the cache's steps and the profile's lines.
