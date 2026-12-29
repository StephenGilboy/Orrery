---
id: FU-0175
picked_up_by: "APP-0031"
status: "done: APP-0031, D-188"
---

The list of `core::touched` has two things that D-181 gives no words for (D-187):

- A Package can be touched and have no changed File, or fewer than what happened to it: `moved_out` names the Files that were in it in the base and are in another Package now. It has an orange dot and is `changed`. The row should say why, such as `2 files moved out`, and perhaps where they went. In Polyphony's #690 `motif-echo` has two and `(root)` has two. No pull request of the last 400 there has a Package with nothing else.
- `(root)` is always there. If nothing in it changed it has no Steps, and D-181 gives an untouched Package no dot.

`TouchedPackage::presence` says `new` and `removed` of a Package, which can hold without a changed File in it too.
