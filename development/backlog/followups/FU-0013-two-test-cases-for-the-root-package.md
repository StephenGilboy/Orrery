---
id: FU-0013
picked_up_by: "IDX-0002"
status: "done in IDX-0002"
---

`Packages::new` adds the root Package itself and refuses one that is handed in. The code is right, but the last review of CORE-0001 found two ways to break that check that no test notices:

- Looking only at the first member. The test hands in the root first.
- Knowing the root by its name. That would refuse a folder's Package that is named `(root)`.

It waits because nothing calls `Packages::new` yet. IDX-0002 is the first that does.

Add two cases to the tests of `Packages` in `crates/core/tests/model.rs`: the root handed in last is refused, and a folder's Package named `(root)` is accepted. That file is not in IDX-0002's `paths`, so its plan adds it.
