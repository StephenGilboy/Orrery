---
id: FU-0008
picked_up_by: "PLAT-0009"
status: "done: PLAT-0009"
---

The code review of PLAT-0001 changed about 70 things in the gate. These went unnoticed, and none lets a banned line through today: `Child`, `Stdio`, `Output`, `ExitStatus`, `output`, `status` and tokio's functions taken off the lists in `clippy.toml`; `CARGO_HTTP_CAINFO` and the platform of the run in `check.sh`; `fixtures` no longer behind its feature. Three gaps are known and open: `expect()` under an `#[allow]` passes, because `#[tokio::main]` needs that; code under `cfg(not(feature = ...))` or `cfg(not(clippy))` is not linted; and neither is `unsafe` in a doc test. They wait because PLAT-0001 holds everyone up. PLAT-0009 changes the same files. A scan for `allow(` in `crates/` would close the first.
