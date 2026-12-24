### D-59 How the gate bans processes and runs its container [ENGINEERING 2026-12-24]

The ban on `std::process` and `tokio::process` has two halves. Clippy refuses their types and functions wherever the compiler sees them, also under another name. `development/gate/process_ban.py` reads every Rust file of the checkout, with and without its comments, and refuses the path itself and any renaming or `*` import of `std` or `tokio` that would hide it.

The gate's settings stand in the root folder only. Its first step, `development/gate/settings.py`, refuses any other file that Cargo, clippy or rustfmt would read settings from, committed build output, a crate built from a folder that is not a member of the workspace under `crates/`, and a crate with its tests switched off.

`check.sh` runs the container as the caller, with the checkout mounted read-only and only `target/gate` writable. The image is linux/amd64 on every machine. A proxy and its certificate are passed only when the environment has them, and by name or as a mounted file.

*Why:* Clippy alone can't do it. Rust's generated test code names `std::process::ExitCode`, so banning that type breaks every test. Clippy on Linux also never sees code under `cfg(target_os = "macos")`, where a macOS app would start a process. The code review of PLAT-0001 got a green gate with a banned line in six ways, each through a settings file or a crate the gate never looked at. The read-only checkout keeps the gate from changing what it judges and leaves no files owned by root. One platform gives every machine the same tools and, later, the same stored images.

*Way back:* Drop the scan if clippy can one day do both. Let the image follow the machine if amd64 is too slow on Apple silicon.
