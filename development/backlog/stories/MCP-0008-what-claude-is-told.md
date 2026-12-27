---
id: MCP-0008
context: mcp
epic: MCP
title: Claude is told what the window tells you
type: security
wave: 22
branch: story/MCP-0008-what-claude-is-told
model_tier: mid
paths:
  - "crates/mcp/**"
  - "crates/service/src/socket/**"
  - "crates/service/tests/**"
  - "development/rehearsal/**"
  - "development/threat-model.md"
depends_on: [CORE-0018, MCP-0003, APP-0016]
decisions: [D-20, D-53, D-96, D-99, D-126, D-128, D-143, D-156]
blocked_by_oq: []
acceptance:
  - "steps has the name of the Package in the record of each Step of code, before its title, and the records of the other Steps are as today"
  - "steps gives in narration_newer_than_mark the numbers of the Steps whose Narration is newer than their mark, with part 1, and step says it of its own Step; so do the answers of set_narration and move_marker; with no such Step the list is empty"
  - "pull_request has no record of a problem, whatever the Repository has; with a refused name whose File changed, with a search for moved Files that was cut short, and with both, may_be_missing is the first sentence of D-156, the second, and the first and the second with a blank between them, in every part, and without either the field isn't there"
  - "A File of a Step that was read in part has the first sentence of D-156 right under its record, and the second if all its changed lines are in the answer; it has the first alone if its lines are too many for one answer or if one side is binary, too large, a link or a submodule; a File read in full has neither"
  - "The descriptions of the four tools are those of D-156, as pinned in a test"
  - "The rehearsal reads Polyphony's #695 (acc7e64c) from the running app: its Steps of code have the names (root), @polyphony/motif and @polyphony/motif-repertoire, and of its Files only edge/workers/motif-repertoire/test/configuration.test.ts has the sentences"
security:
  - "Given a Package whose name is written like a record or holds a newline, when steps returns it, then it stands in quotes inside the record of its Step and can be told from one"
  - "Given a File whose name or lines have the words of D-156, when step returns it, then Orrery's own sentence can be told from them"
  - "Given a refused name in a changed File, when pull_request answers, then the name is nowhere in the answer"
tasks:
  - "What the socket gives"
  - "The records and the fields"
  - "The words"
  - "The rehearsal"
---

## Intent
Claude and you look at the same Pull request, so they should have the same names for its Steps and hear the same about what is missing. Claude also learns when an explanation it changes is one that you had already marked.

## Interface
In `service::socket`: `StepState` says whether its Narration is newer than the mark, `FileOfStep` whether its code was read in full, as `FileDiff` has it, and `PullRequestAnswer` has the `DiffGaps` of the `Summary` in place of `problems`. No new tool and no new message.

## Notes
- At trust boundaries B3 and B4. Its review is one round and security-minded.
- `service` and `mcp` are built together, so the form of an answer can change.
- When all changed lines are there is what the window asks too: `is_missing` and `is_unshown` in `crates/app/src/panels/rows.rs`, and D-143 for a File that was only moved, got another mode or is empty.
- `development/rehearsal/rehearse.py` knows the records of today, in `steps_of`, `STEPS_TEXT` and `files_of_step`, and has to learn the new ones.
- `content.rs`, `log.rs`, `server/main.rs` and `server/security.rs` in `crates/mcp/tests` hold the records of the problems. What they guard, that text from the Repository can't pass for a record, is still held for the records that stay.
- MCP-0006 changes the same tools and `set_narration`'s description too, from `Where to look` on, and SVC-0012 the same files of the socket. Neither can be built beside this one (D-41). Which comes first doesn't matter: D-154 and D-156 change different sentences.
- The names that the window shows for `(root)` and the others come from the Package, as in `Content::package`.

## Out of scope
Moved code (FU-0129). A list of Pull requests, or a tool that opens one: the window is yours. The writer's name (D-156).
