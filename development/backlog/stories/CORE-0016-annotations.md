---
id: CORE-0016
context: core
epic: CORE
title: Annotations of a Narration
status: done
type: domain
wave: 20
branch: story/CORE-0016-annotations
model_tier: mid
paths:
  - "crates/core/src/walk/**"
  - "crates/core/src/change/lines/**"
  - "crates/core/tests/**"
  - "crates/service/**"
  - "crates/app/src/panels/**"
  - "crates/app/tests/**"
  - "crates/mcp/tests/**"
  - "GLOSSARY.md"
depends_on: [CORE-0015]
decisions: [D-20, D-32, D-66, D-82, D-126, D-130, D-153, D-154, D-157]
blocked_by_oq: []
acceptance:
  - "An Annotation has Lines, which are a side, a RepoPath and a LineRange; a part of its line or none; and words. A Narration has 0 to 8 Annotations, in the order in which they were given"
  - "Words of 1 and of 300 characters are kept as given, and of none, of 301 or of nothing but white space and control characters are refused, counted as in a Narration (D-82); the same for a part, with 200"
  - "An Annotation of 20 lines is taken and one of 21 is refused; so are a ninth Annotation, and a part in an Annotation of more than one line"
  - "Two Annotations can have the same lines, and also the same part of them"
  - "A refusal says which Annotation it is, counted from 1, and holds no text that was handed in; it is the first that is wrong, looked at for its words, its lines, its path and its part, in this order"
  - "A Narration with Annotations is written as JSON and read back equal, through the same checks; one that was stored without the field reads as one without Annotations, as a test shows with the text that the version of today writes"
  - "The lines of a File by its changes can be asked for with Annotations: under the change of the first changed line of each, or of the changed line nearest to it, measured as D-153 says, stand all its unchanged lines too, and each Annotation comes with that change; nothing that is shown without Annotations is missing, no changed line is there twice, and without any the answer is what it is today"
  - "In #565 an Annotation of 468 to 470 of calls.rs stands under claims_for_routed, whose run from 470 then begins at 468; in #259 one of 205 to 207 of token.ts stands under token with all three lines, and one of 184 to 188 under token.revokeGrant with 184 while 185 to 188 stay under token"
  - "An Annotation of lines that the text of its side doesn't have is left out of it and named"
  - "In the lines by change each run says under which change it stands, also a run without a changed line, and in the lines from the top down it is that of its first changed line; the window groups the runs by that; in #259 line 205 is such a run under token, and all lines after it are still shown"
  - "SetNarration takes the Annotations with the text, and a new Narration of a Step replaces both"
tasks:
  - "The type and its limits"
  - "The Narration that has them"
  - "The lines of a diff with those of the Annotations"
---

## Intent
A Narration can say of a few lines of code what they do. The Core holds what may be said and how much, so that no part around it needs a rule of its own.

## Interface
`Annotation`, `AnnotationDraft`, `AnnotationError`, `Lines`, `Narration::with_annotations` and `Narration::annotations()` in `core_rules::walk`, and `LinesByChange` in `core_rules::change::lines`.

## Notes
- `Lines` is also what a note beside the code (D-135) will point with, so it knows nothing of Annotations.
- Whether a File is in the Step is SVC-0012's to look at.
- `pick_by_change` in `change/lines/runs.rs` is linear in the lines, and has to stay so with eight Annotations or a hundred Questions. A run may not go past a line of another change (D-130), so an Annotation can be more than one run, and one of them can have no changed line. Until now each run had one: `LineRun::change()` and `runs_by_change` in `panels/rows.rs` count on it, and would drop all that comes after without a word.
- Questions (CORE-0017) use the same, so it takes `Lines`.
- It can be two pull requests: the type, then the lines.
- `Command::SetNarration` gets a field, so `service` has to change to compile. It hands in none until SVC-0012.
- A Narration without Annotations is written as it is today, with no field for them, so a state file of version 3 never gets a JSON that its version doesn't know (D-144). Nothing but tests may store one with Annotations before STO-0004 is merged.
- The new field breaks what builds the command in the tests of `app`, `mcp` and `service`; that is why they are in the paths.

## Out of scope
The new version of the state file (STO-0004). The check against the Step (SVC-0012).
