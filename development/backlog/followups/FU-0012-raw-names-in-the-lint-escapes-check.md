---
id: FU-0012
picked_up_by: ""
status: "open"
---

`development/gate/lint_escapes.py` refuses `#[ignore]`, and `#[path = "..."]` when the file does not end in `.rs`, but not the same attributes written with a raw name, `#[r#ignore]` and `#[r#path = "..."]`. The compiler reads both forms alike. Under `cfg_attr` the raw names are refused already. The third review round of PLAT-0009 tried each on the whole gate, and each gave `OK`: a failing test under `#[r#ignore]`, and a file without the ending `.rs`, taken in with `#[r#path]`, that lifts `expect_used` and calls `.expect(...)`.

It waits because nobody writes this by accident, and because a change under `development/gate/` waits for Stephen (D-63).

For the next story that changes `lint_escapes.py`: allow `(?:r#)?` before `ignore` and `path`, as the rule for `allow` and `expect` already does, with a test for each. If that turns out to be wrong, name raw names among the known gaps in `development/threat-model.md`.
