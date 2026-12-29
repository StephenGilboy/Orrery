---
id: FU-0177
picked_up_by: "APP-0031"
status: "done: APP-0031, D-188"
---

Things that the code reviews of #257 saw in the rows of the list (`crates/app/src/touched/rows.rs`), for the pull request that draws them:

- `Row::More` doesn't say whether it is of the current Step, and `Rows::of_the_step` ends at the last row that can be selected. So `1 more function` under the last File of the Step is outside the Step's rows: it would have no tint and wouldn't be brought into view with them.
- Where 2,000 rows end, the heading of a folder can be the last one, with nothing under it before `… more are not shown`.
- `Row::Others.names` holds the names as they are. What draws them has to show a comma in one as `[U+002C]` (D-188 point 3), as `told` does, or `a, b` would be two Packages.

A row that says so, a comma drawn as its number and a heading that goes with what it stands over, each with a test, close it.
