---
id: APP-0008
context: app
epic: APP
title: Warnings and diagnostics
status: done
type: shell
wave: 10
branch: story/APP-0008-warnings-and-diagnostics
model_tier: mid
paths:
  - "crates/app/src/shell/**"
  - crates/app/src/panels/mod.rs
  - crates/app/src/panels/words.rs
  - crates/app/src/panels/steps.rs
  - crates/app/src/panels/rows.rs
  - crates/app/src/panels/rows/tests.rs
  - crates/app/src/panels/scroll.rs
  - crates/app/src/panels/draw.rs
  - crates/app/src/panels/diff.rs
  - crates/app/src/panels/letters.rs
  - crates/app/tests/shell.rs
  - "crates/app/tests/shell/**"
  - crates/app/tests/panels.rs
  - crates/app/tests/panels/explanation.rs
  - "crates/app/tests/snapshots/shell/**"
  - development/design/pull-request-view.md
depends_on: [APP-0004, APP-0006]
decisions: [D-44, D-52, D-53, D-54, D-84, D-89, D-92, D-94, D-95, D-97, D-98, D-102, D-103]
blocked_by_oq: []
acceptance:
  - "The diagnostics panel shows the last run's stage durations and counts and the problems by name, and says so when there has been no run"
  - "Without a run the panel says No pull request was opened since Orrery started; the panel and the button that dismisses are reached by Tab, Escape closes the panel, and both are read in the accessibility tree"
  - "A state file that was moved aside is told in one sentence that names where it went, and that can be dismissed"
  - "A state file that can't be used is told with the reason, without saying that marks are lost, since they may be kept"
  - "Marks, Narration and Marker moves that can't be read are told with their number; if an Opened is among what can't be read, so is that a mark may be shown that you set before its Step changed, or be missing"
  - "The button that dismisses a sentence says for how long: until the next start; one that is dismissed hides no other, whether it is of another file, another Repository or another Pull request, and one that got worse since, or came back after it was gone, is told again"
  - "With several of these sentences one is shown at a time, with how many more there are"
  - "A change to your marks that can't be kept says so in the steps pane, and that opening the Pull request again can help; the sentence of a state file that can't be used says that explanations may not be kept either"
  - "A File without lines says which side, before or after the change, is binary, over 2 MB, a symbolic link or a commit of another repository, or if that isn't known, that one of the two is; never only that the File is it, so that code on the other side doesn't go unseen (FU-0071)"
security:
  - "Given a problem or a path with a character that can't be seen or that turns text around, when it is shown, then its number stands in its place"
  - "Given 100,000 problems, when the panel shows them, then only the rows in view are laid out"
tasks:
  - "The warnings, one at a time"
  - "Words for what can't be kept"
  - "Words for a File without lines"
  - "Diagnostics"
---

## Intent
When something went wrong beside the Pull request you see, the window tells you, once and in plain words, and you can look up what the last opening did.

## Interface
The three warnings come with the opened Pull request (`OpenWarning`), and `NotKept` as the answer to a command. The last run is `Service::last_run`, which copies all its problems: ask when the panel opens and when a Pull request has opened, not in every frame.

## Notes
Cut from APP-0004 (D-98); the lines on the panel and on the file that was moved aside are that story's. APP-0006 comes first, because both change the shell and the panes. It picks up FU-0055 and FU-0058. A Narration that can't be kept is refused to Claude, who sent it, and the window isn't told (D-103). `StateSetAside` comes back at each opening until the file is moved away, one for each file. Each Repository has a state file of its own, so a dismissed `StateUnusable` belongs to its Repository.

First launch has one button and nothing else to act on (APP-0004), so the panel is reached from the list and from the Pull request.

## Out of scope
Repairing a state file, or bringing back what one that was moved aside holds.
