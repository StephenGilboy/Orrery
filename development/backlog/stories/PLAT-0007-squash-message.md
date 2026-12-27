---
id: PLAT-0007
context: Platform
epic: PLAT
title: Review verdicts and the squash message
status: done
type: platform
wave: 3
branch: story/PLAT-0007-squash-message
model_tier: mid
paths:
  - development/scripts/build-merge-message.py
  - development/scripts/lib/verdicts.py
  - "development/scripts/tests/message/**"
  - development/merge-message-template.md
  - development/review/reviewer-brief.md
  - AGENTS.md
  - development/backlog/plans/SVC-0007.md
depends_on: [PLAT-0002]
decisions: [D-29, D-30, D-40, D-93, D-110]
blocked_by_oq: []
acceptance:
  - "From a story, its plan, its notes and a pull request number written in the test, the message equals the stored one, in the layout of development/merge-message-template.md; the notes' Looking back and Handoff sections are not in it"
  - "A required section that is missing or empty is refused by name, and nothing is written"
  - "The subject is at most 72 characters: a long title is cut at a word, and the id and the number never are"
  - "The last verdict line of a review section gives its word, round, tier and commit; a line with two different verdict words is refused as ambiguous, and so is a line that gives a verdict in another form or place"
  - "A last verdict of CHANGES or ESCALATE is refused, and so is a Code review with no Not checked list"
  - "Of a story in several pull requests, the message tells what the notes on main don't have yet, and says that it is a part and whether the story is done"
  - "The code reviews that main has stand first and unchanged in the notes, and at least one follows them; anything else is refused"
security:
  - "Given notes, a plan or a story that hold an email address or a session link, when the message is built, then it is refused and names which file holds it"
  - "Given a verdict line inside a code block or an HTML comment, when the verdict is read, then it does not count"
tasks:
  - "The verdict reader"
  - "The message builder"
  - "A stored message to compare with"
---

## Intent
The history on main says what was wanted, what was done, who reviewed it and what they could not check, without anyone writing it twice. The verdict reader is shared with the merge script, so both read a review the same way.

## Interface
`build-merge-message.py --dir FACTS --out OUT`. `lib/verdicts.py` holds the reader.

FACTS holds `story.md`, `plan.md`, `notes.md`, `notes-before.md` (the notes as `main` has them, empty when it has none), `title` and `number` of the pull request, `decisions-added` and `trailers`. All have to be there. OUT gets `subject.txt` and `body.txt`. Exit 0 written; 1 refused, with a line for each reason and nothing written; 2 bad usage.

## Notes
- Build only what is above. Polyphony's `build-merge-message.py`, 476 lines, and the verdict part of its `merge_rules.py`, with 323 lines of tests, are where the reasons are. Without the messages for follow-up fixes and stacked pull requests, expect about 400 lines and 300 of tests, in one pull request.
- Attribution trailers of commits are kept as they are. They are the one place an address is allowed.
- It changes `development/scripts/`, so Stephen merges it.

## Out of scope
Sending the message to GitHub (PLAT-0004).
