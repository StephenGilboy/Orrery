---
id: FU-0096
picked_up_by: ""
status: "open"
---

The last code review of APP-0011 found two small things that wait for the next change to these files.

- `crates/app/src/strata/mod.rs`: the order of `CurrentStep::files` matters since D-117, because the selection goes to the first of them that is on the map. Its comment doesn't say that they are in the order of the diff, and the comment of `Strata::new` still says `the first Files Block`.
- `crates/app/src/panels/mod.rs`: an answer that the panes before were waiting for counts for the new ones, as `Panes::new` says. If you leave a Pull request, open it again and press Return on a Block of another Step, all before the old command is answered, that answer also drops the way to that Block, or marks the move as done. The diff would then start at its top. This is from reading the code; nobody has seen it.

What settles it: the two comments, and for the second a number for each command, so that an answer says which one it belongs to.
