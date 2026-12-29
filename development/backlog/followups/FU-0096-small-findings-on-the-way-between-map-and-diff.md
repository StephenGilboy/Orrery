---
id: FU-0096
picked_up_by: "APP-0032"
status: "done: APP-0032"
---

The last code review of APP-0011 found two small things that wait for the next change to these files. The first, two comments in `crates/app/src/strata/mod.rs`, is mended with APP-0018. The second is open:

- `crates/app/src/panels/mod.rs`: an answer that the panes before were waiting for counts for the new ones, as `Panes::new` says. If you leave a Pull request, open it again and press Return on a Block of another Step, all before the old command is answered, that answer also drops the way to that Block, or marks the move as done. The diff would then start at its top. This is from reading the code; nobody has seen it.

What settles it: a number for each command, so that an answer says which one it belongs to.

APP-0032 settled it in its first pull request: each command has a number, and an answer to any but the last one of these panes changes nothing (D-200).
