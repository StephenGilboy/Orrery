---
id: APP-0016
context: app
epic: APP
title: Problems only where they matter
status: done
type: shell
wave: 18
branch: story/APP-0016-problems-where-they-matter
model_tier: mid
paths:
  - "crates/git/src/**"
  - "crates/git/tests/**"
  - "crates/core/src/model/**"
  - "crates/core/tests/**"
  - "crates/service/src/**"
  - "crates/service/tests/**"
  - "crates/app/src/panels/**"
  - "crates/app/src/shell/**"
  - "crates/app/tests/**"
  - development/design/pull-request-view.md
depends_on: [APP-0015]
decisions: [D-15, D-44, D-94, D-103, D-112, D-128, D-143]
blocked_by_oq: []
acceptance:
  - "The steps pane has no button for problems, whatever the Repository has"
  - "A File of the Step whose code couldn't be read in full, in the base, in the head or in both, has the first sentence of D-128 once under its path, below what happened to it, and the second after it. The second isn't there if the File says that lines are missing, or that one of its sides is binary, too large, a link or a submodule. A moved File has it also if only the old path is concerned. A File of the Pull request without such a place, and one of the Repository that isn't in the Pull request, change nothing in the panes"
  - "A manifest in the Pull request that Orrery couldn't understand is only in the diagnostics"
  - "With a refused name whose File differs between the two Commits, or is only in one, the first sentence for the steps pane stands under the title; with the search for moved Files cut short, the second; with both, both. Without either nothing stands there, also if a refused name is the same File in both"
  - "The diagnostics have the first line of D-128 above the list if there is a problem, with the sentences of the steps pane in it if they hold. With none they say Nothing was left out., as before. The list has every problem that it had"
  - "In #565 of Polyphony the sentence stands under the path of policy.test.ts and nowhere else, checked by hand and written in the notes of the pull request"
security:
  - "Given a File whose name has the words of a problem or of our sentences, when the Pull request opens, then what is said is the same as with any other name"
tasks:
  - "A File that was read in part says so in the diff: what the service says, and the sentence"
  - "What may be missing from the diff, in the steps pane and the diagnostics; the button away, the design page and the stored images"
---

## Intent
A number of problems on every pull request made Stephen look for something to do, and there was nothing. Now a sentence stands where something is really missing, and says what.

## Interface
A File of a `StepDiff` says whether its code was read in full. The `Summary` says whether names were refused and whether the search for moved Files was cut short. Both are typed, and the list of problems stays for the diagnostics. `LastRun`, which the diagnostics are drawn from, says the latter two as well, since it can outlive the open Pull request.

## Notes
- `Problem` has only words, a place and a number, and the lists of the Diff and the Snapshots are joined in `service::open::summary`. What is needed is known where each is made: `snapshot/gathered.rs` for places that could not be parsed and Functions left out, `git/repo/tree.rs` for the names and `git/changes` for the search. Whether a refused File differs is told by the ids of its content and its modes in the two trees. The search is cut short in tests by the limits of `diff_within`.
- The cache of parsed Files must give the same answer as a fresh reading. It holds the number of such places already; see that it is enough.
- Closing the diagnostics leads to the button `Diagnostics` in the bar, now the only way in.
- That TypeScript has places we can't read is FU-0038, and is not mended here.

## Out of scope
Newer TypeScript in the parser. What the Narrator is told of problems.
