---
id: FU-0169
picked_up_by: ""
status: "open"
---

Two small things that IDX-0007 left, both found when its last part was approved.

- In `given_100000_try_and_names_in_many_when_opened_then_an_answer_comes_back`, in `crates/index/tests/inside_typescript.rs`, the last body can't fail for what its comment says. It has `let a0, a1, … y;`, which gives no name a value, so there is nothing that could be handed on. With `let [a0, a1, …] = x;` it fails if a `finally` hands on what it binds itself, as it should. An older row there, `try {} finally { let y = x;`, fails for the same mistake, so nothing goes unseen today.
- The comment on `InnerStep::uses` in `crates/core/src/inside/step.rs` still says that it is always empty for TypeScript.

What would settle it: whoever changes one of these files next puts it right. Each is one line.
