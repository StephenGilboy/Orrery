---
id: CORE-0018
context: core
epic: CORE
title: An explanation that is newer than your mark
type: domain
wave: 21
branch: story/CORE-0018-an-explanation-newer-than-your-mark
model_tier: mid
paths:
  - "crates/core/src/walk/**"
  - "crates/core/tests/**"
  - "crates/service/tests/**"
  - "crates/app/src/panels/**"
  - "crates/app/tests/**"
  - development/design/pull-request-view.md
depends_on: [CORE-0016, APP-0018]
decisions: [D-49, D-50, D-82, D-95, D-112, D-126, D-156]
blocked_by_oq: []
acceptance:
  - "A Step that is Understood and then gets a Narration stays Understood, and says that its Narration is newer than the mark; so does one that had no Narration before, and one that gets the same text again"
  - "A Step that has its Narration first and is then marked doesn't say it, and neither does one that isn't Understood"
  - "Taking the mark away ends it, and marking the Step again doesn't bring it back; a further Narration does; marking a Step that is Understood already ends it too"
  - "It is the same after the Pull request is opened again with the same Steps, and after a restart of the app from the state file, where only the newest event of each subject is left; when the Step holds something else, the mark, the Narration and this are all gone"
  - "A Narration of one Step says nothing about another, and a Marker move or a Tour changes nothing about it"
  - "In the window the frame has the sentence of D-156 under the line that says who wrote it, and the row of the Step begins its second line with New explanation: as D-156 says, for a Step of code and for one of tests; without a newer Narration both are as they are today"
  - "The counts and ✓ understood stay whole in the row in the narrowest steps pane, and a screen reader hears the words of D-156 in the row and the sentence in the frame"
security:
  - "Given a program that writes a Narration on a Step you marked, when you look at the list from another Step in a pane 420 wide, then the row of that Step says so"
  - "Given a program that writes a Narration that says it is older than your mark, when you read it, then Orrery's own sentence stands above it, outside the generated text"
tasks:
  - "The flag in the fold"
  - "The sentence and the row"
  - "The design page and the stored images"
---

## Intent
A Step's mark says that you understood it with the explanation that stood beside it. If another explanation takes its place, you see that it did, and your mark stays yours.

## Interface
`WalkStep::is_narration_newer()` in `core_rules::walk`, or a better name.

## Notes
- Nothing new is stored. The order of the events tells it, and the store keeps that order when it replaces an event of the same subject (`ORDER BY id`, and a new row for each). A test that folds all events and one that folds what the store keeps have to agree.
- `WalkStep` is built only in `core::walk`, so a new field breaks no test elsewhere.
- It comes right after CORE-0016, which changes the same files in `core::walk` and `app::panels`. APP-0027 does too, and can't be built beside this one (D-41). Annotations come with their Narration in one event, so they need no rule of their own here.
- `Row::draw` in `panels/steps.rs` cuts the words before the counts if there is no room, so in a narrow one `New explanation: ` can lose its end. The frame and the screen reader still have all of it. Today it draws words there only for a Step with a Package, so those of tests and paper trail are a new case.
- An explanation can arrive just before you press Understood. The mark is then the newer one, though you may not have read the text. For a Marker that moves then, D-106 counts what was drawn before the press. The plan says whether an explanation needs the same.
- What the tools say of it is MCP-0008's.

## Out of scope
Showing what differs between the two explanations: the older one isn't kept. A press that says "seen" without touching the mark.
