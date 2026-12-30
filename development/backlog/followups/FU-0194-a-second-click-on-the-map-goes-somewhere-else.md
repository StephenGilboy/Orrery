---
id: FU-0194
picked_up_by: "APP-0035"
status: "done"
---

`a_click_goes_into_what_is_seen_there` in `crates/app/tests/zoom/in_and_out.rs` failed in CI's macOS job on Dec 29, 2026, for #292 at 057b2b0e, which touches nothing of the app. A click led into the group `Shared`, where the test expects that it leads nowhere. The random case was

- packages `[((1, 0), 10, [0]), ((3, 2), 10, [0]), ((2, 0), 10, [0]), ((0, 0), 10, [0])]`
- level `0`, x `60.72039506226323`, y `16.896369310668074`, size `0.2761893840540582`, taller `1.0`
- points `(256.48355, 294.3295)`, then `(313.22952, 327.332)`

As a fixed case it fails every time, also on Linux and on `main` at d7356792. The second click alone does what the test expects. Behind the first one, which goes into another group, it is wrong at `(293.2, 327.3)` and `(315.2, 327.3)` too, so it isn't about an edge. A third click at the same place is right again, and so is the second one if a click on the background comes between. The test puts the camera back with `look_from` and lets a frame pass before each click, so something of the first click seems to outlast that. Whether the map or the test is wrong wasn't known.

**Found by APP-0035** (Dec 29, 2026): the test was wrong. It left the pointer on the group that it had clicked. The name under the pointer finds room before the others (D-150), so the name of the shared packages stood where the second click went, and a click on a name leads into its group.

It waits because it needs a certain place of the camera and two clicks. But it can turn the check of any pull request red, so the next builder at `crates/app/src/zoom` should take it.

What settles it: the case stands in the tests as a fixed one, and passes since the cause was found.
