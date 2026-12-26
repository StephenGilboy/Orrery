---
id: SVC-0007
context: service
epic: SVC
title: A quicker first opening
type: shell
wave: 8
branch: story/SVC-0007-a-quicker-first-opening
model_tier: mid
paths:
  - crates/index/src/functions/syntax.rs
  - crates/index/tests/functions_rust.rs
  - crates/index/tests/functions_typescript.rs
depends_on: [SVC-0002, PLAT-0003]
decisions: [D-12, D-77, D-83, D-88]
blocked_by_oq: []
acceptance:
  - "The notes say how long reading, parsing and storing take in a first Snapshot of Polyphony's #565, in a container and on the Mac mini, each more than once and with several numbers of threads, before and after the change"
  - "A File that the parser reads without an error is parsed without the parser's log, up to a fixed amount of work that is the same on every machine"
  - "For any generated text, and for each File of Polyphony, the Functions, the lines and the number of errors are what they were before, so the Indexers' versions stay and no cache starts again"
  - "check-real.sh finds all as written, and a first opening of #565 on the Mac mini takes at most half of the 3.3 s it took"
security:
  - "Given each costly text in the tests, such as `;-` over and over, bare or padded, when it is parsed, then it is given up as before, with no Functions and one error"
  - "Given these texts at any length, when they are parsed without the log, then that parse ends by itself or is stopped at its limit, and the most memory it takes is no more than what the guard of D-77 lets through today"
  - "Given a File with an error that is parsed a second time, when the second parse starts, then nothing of the first is held any more"
tasks:
  - "Measure"
  - "The parse without the log, with a limit of its own"
  - "Measure again"
---

## Intent
The first time you open a Pull request on the Mac you wait three seconds, and you should wait as little as the machine allows. What keeps costly text from hurting the app stays as strict as it is.

## Interface
None changes. `Indexer::parse` gives the same answers.

## Notes
- It picks up FU-0060. Measured before this was written: in a container parsing is 82% of a first Snapshot, on the Mac mini 94%. Most of that is tree-sitter's log, which the guard of D-77 reads. The parser formats a line of text for each character it looks at. On the Mac the threads seem to wait for each other in that: with the log, eight threads are slower than one. Neither the disk nor the cache matters.
- At trust boundary B2, so the review looks at the guard first.

## Out of scope
The number of threads and the size of a batch (D-88). Texts that no limit stops today (FU-0029). A changed copy of tree-sitter. Showing the three times in the app or the log: they were needed once, to find this.
