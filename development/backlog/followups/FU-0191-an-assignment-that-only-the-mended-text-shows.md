---
id: FU-0191
picked_up_by: ""
status: "open"
---

By D-198 a call isn't known if anything in the File gives its name another value. The search for that also goes through the mended text of a Function, but only if the File has an error. So `-(own as any)!++`, and the same behind `!`, `typeof` or `v +`, goes unseen: the parser reads it wrong without an error. The call still says “in this Function” or “in this File”. It throws then, since `++` makes a number of the Function, so it never leads to other code.

To always search the mended text settles it inside the Function that is open. The search for it with an error in the File has no test yet. This File is one: `function f() { function own() {} -(own as any)!++; own(); }` and `function (` on the line behind it.
