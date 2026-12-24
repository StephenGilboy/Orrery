---
id: FU-0024
picked_up_by: ""
status: "open"
---

The last review of GIT-0001 left two small things about how renames are found. The code is right in both. They wait because putting them right changes nothing that the app shows, and are for the next story that changes `crates/git/src/changes/`.

- **D-74 and acceptance line 3 of GIT-0001 are too narrow.** They say that git takes different lines of a large File for equal. It also does so in small ones: to git, a line that holds only zero bytes equals an empty line. So a File with three lines of one zero byte and one with three empty lines are a rename to git, and here a deleted File and an added one. Only binary Files are touched, and the answer here is the better one. Say it without "large" when one of the two is next changed.
- **No test holds that the file name counts when the worst of the four kept pairs is looked for** (`keep_best` in `crates/git/src/changes/renames.rs`). With `rank.0` in place of `*rank` every test passes. To hold it, add a case to `crates/git/tests/changes.rs`: the old Files `a/z`, `b`, `c`, `d` and `e/z`, each half alike to the new Files `n/z` and `p/z`. Git and this code give `a/z` to `n/z` and `e/z` to `p/z`. The broken code takes `b` for `p/z`.
