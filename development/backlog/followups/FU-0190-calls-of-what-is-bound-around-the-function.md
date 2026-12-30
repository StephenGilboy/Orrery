---
id: FU-0190
picked_up_by: "IDX-0010"
status: "done"
---

By D-198 a call is “in this Function” if the Function that is open binds the name, and “in this File” if the module does. Between the two stands what a Function *around* this one binds, and that is “not known”: two Functions that a factory makes side by side and that call each other, or an inner Function that calls itself.

TypeScript's own compiler knows where the name leads in 233 such calls of Polyphony at 7e6f9521, all bound once to a closure or an inner Function. That is about 1% of the 20,155 steps there that say where their call leads or that nobody knows. Rust has few, since an `fn` in an `fn` is rare.

Such a Function often has a name of its own in the File, such as `factory.save`, so the answer could be “in this File” with that name. For the others there are no words yet. “In this Function” would be wrong, since the reader has another one open.

**Done by IDX-0010** (Dec 30, 2026, D-213, B): such a call is “in this File” with the name that the Function has there. On Polyphony at 7e6f9521 that is 223 steps in TypeScript and 4 in Rust. 16 more lead to a Function without a name in the File, which the window can't open. Those stay “not known”.
