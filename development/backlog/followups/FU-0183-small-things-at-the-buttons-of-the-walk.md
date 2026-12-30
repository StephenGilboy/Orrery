---
id: FU-0183
picked_up_by: "APP-0035"
status: "open"
---

Four small things that review round 2 of the last part of APP-0034 found and didn't block on. APP-0035 works in the same files.

- No test notices if the arrows and the page keys don't scroll the card while `Go into it` has the focus (`crates/app/src/follow/below.rs`).
- `P` on `Go into it` at the first stop does nothing to the walk, but the focus goes to `Next`. It should stay.
- No test notices if the list behind `4 more` scrolls with a movement when the focus goes on in it (`crates/app/src/follow/inputs.rs`, D-54).
- The table under “Following a value through a Function” in `development/design/pull-request-view.md` doesn't say that a second click on a faint step with steps in it goes into it, as D-184 has it.
