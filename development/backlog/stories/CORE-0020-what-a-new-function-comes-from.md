---
id: CORE-0020
context: core
epic: CORE
title: What a new Function comes from
status: done
type: domain
wave: 24
branch: story/CORE-0020-what-a-new-function-comes-from
model_tier: mid
paths:
  - "crates/core/src/change/**"
  - "crates/core/src/inside/**"
  - "crates/core/tests/comes_from.rs"
  - "crates/core/tests/comes_from/**"
  - "crates/core/tests/inside_change.rs"
depends_on: [CORE-0006, CORE-0011]
decisions: [D-10, D-16, D-47, D-75, D-121, D-160, D-176, D-183, D-192]
blocked_by_oq: []
acceptance:
  - "In a File written like page-tools.ts of #710, publishing comes from publishPage, which is still there without those lines, so the words are moved from"
  - "With 10 lines that count, a Function comes from the one that 5 of them were in, and from none with 4; blank lines, lines without a letter or a digit and the doc comment change neither number"
  - "Where two Functions of the base fit, the one with more lines wins, and with as many the one that starts first; two new Functions can come from the same one; a line in a Function within a Function counts for the inner one alone"
  - "If the head still has a Function of the old name in that File with at least half of those lines by their text without the spaces at its ends, the answer says that it is a copy, and with fewer that it was moved; a line that is there twice counts twice only if both have it twice"
  - "In a renamed File the Functions of the old path count; a Function that both Commits have by its name, one that only the base has, and one in a File that only the head has come from none"
  - "For a moved Function the Core says by D-183 whether something that isn't drawn changed: yes for another constant given back, a left-out call that came or went, async in the signature, and a comment in the body; no for another name or doc comment alone, for a signature that is only broken into other lines, and where a step differs"
  - "Texts that the Hunks don't fit are refused, and a File without Hunks has no origins"
  - "With a File of 100,000 lines and 10,000 new Functions the time grows no faster than n log n"
  - "The notes have every new Function outside tests that the rule finds an origin for in the 250 commits of Polyphony up to 42634600, 46, the 42 of D-183 and 4 methods, each read by hand, with how many of the words are right; if more than one in ten is wrong, the rule goes back to planning"
tasks:
  - "The rule"
  - "What isn't drawn"
  - "The 46 by hand"
---

## Intent
A Function that was only moved or renamed is known as such, so that a review shows what changed in it and not all of it.

## Interface
```rust
pub fn comes_from(file: &FileChange, base: FileSide<'_>, head: FileSide<'_>) -> Result<Vec<Origin>, LinesError>;

impl ComparedInside {
    pub fn moved_hides_a_change(&self, base: Written<'_>, head: Written<'_>) -> bool;
}
```
A `FileSide` is the Functions of the File in one Commit and its text. An `Origin` has the two names and whether it was moved or is a copy. A `Written` is one Function and the text of its File.

## Notes
- The text is needed for blank lines, for lines of signs alone and to tell a copy. A Snapshot has no texts, so whoever calls it hands them in.
- Which lines are unchanged follows from the Hunks of the File. No other matching is made.
- The list of the 42 was made by a rough script that isn't in this repository, and it missed four methods. The builder makes the list again with the rule itself and says how the two differ. The code of Polyphony isn't copied into the notes, only names and counts.
- It changes `crates/core/src/inside`, as APP-0023 does, so it starts once the last part of that has merged (D-41). The rule itself, in `change`, can be a first pull request before that. CORE-0021 changes the same files and goes first.

## Out of scope
Moves between Files (FU-0129). Reading the texts and saying the words (SVC-0015).
