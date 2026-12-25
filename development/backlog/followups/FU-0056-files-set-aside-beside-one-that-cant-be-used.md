---
id: FU-0056
picked_up_by: "SVC-0003"
status: "waived: SVC-0003. The warning comes back once the state file can be used, and nothing is lost in between"
---

D-89 says that each state file that was set aside gives a warning at every opening. That doesn't hold while the state file itself can't be used, for example because a newer Orrery made it. `State::open` then gives an error and no list, so the answer has `StateUnusable` alone. Found by the code review of SVC-0001.

What would settle it: `State::open` names the files that are set aside with its error too. It changes `crates/store/src/state/`, which SVC-0003 would have to add to its paths. The warning comes back by itself once the state file can be used again.
