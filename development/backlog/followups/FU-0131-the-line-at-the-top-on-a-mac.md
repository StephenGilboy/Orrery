---
id: FU-0131
picked_up_by: ""
status: "open"
---

`whatever_is_folded_or_opened_the_line_at_the_top_stays_or_the_next_one_is_there` in `crates/app/tests/panels/place.rs` failed once in CI's macOS job, on Dec 27, 2026, for #190 at 5331672, which touches nothing of the diff. It was called `whatever_is_hidden_or_shown_...` then. After folding, the row of the change that had been at the top wasn't there, and the end of the diff wasn't in view either. The random case was

- parts `[(0, 0, 0, 1), (1, 0, 3, 1), (2, 3, 0, 1), (2, 0, 0, 1), (0, 0, 0, 1), (0, 0, 0, 1)]`
- choices `[(1850537984, false), (611477118, false)]`
- downs `7`

On `main` at f6b0a29 this case holds on Linux, in the gate's image. The head 5331672 doesn't have #188 yet, which changed that code and renamed the test. On the Mac mini the test passed ten runs of ten at 2555e3f, with 200 random cases each. So the failure was in older code and nobody has seen it since. That doesn't prove that it is repaired: nobody has run this very case on a Mac on today's code.

It waits because it is of low priority: take it up if it shows again.

What settles it: the next builder at the diff adds this case to the test as a fixed one, and CI's macOS job runs it. If it passes there, close this. If it fails, either the diff loses its place on a Mac, which is to be repaired, or the test is wrong about when the end is in view (`is_at_the_end`).
