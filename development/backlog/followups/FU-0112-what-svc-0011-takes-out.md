---
id: FU-0112
picked_up_by: "SVC-0011"
status: "open"
---

CORE-0015 left two things in the service that SVC-0011 takes out.

- `CommandError::NoToursYet` and the refusal at the start of `Service::walk`, with its two tests in `crates/service/tests/commands.rs` (`mod tours`) and its `Reason` in `socket/reply.rs`. They are there only until the state file has a version for Tours (STO-0003). `WalkError` then has refusals of places, Views and Tours, which `reply.rs` gives `Reason::Failed` today and which need reasons of their own.
- `SideName` in `socket/wire.rs`. `Side` is in `core::model` now and has the same JSON itself.

What settles it: both names are gone, and the socket's JSON is as it was.
