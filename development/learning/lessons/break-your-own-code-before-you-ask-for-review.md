---
title: Break your own code one line at a time before you ask for a review, and plan for two to three times the tests you first guess
happened: 2026-12-24
basis: measured
themes: [testing, code-review, planning]
applies_when: a change with many rules is about to go to review, or its size is being estimated
evidence: ["https://github.com/StephenGilboy/Orrery/pull/9", "https://github.com/StephenGilboy/Orrery/pull/12", "https://github.com/StephenGilboy/Orrery/pull/13", "development/backlog/pr-notes/CORE-0001.md", "development/backlog/pr-notes/CORE-0005.md"]
---

## What happened
CORE-0001, the shared model, came in three pull requests, and the first code review of each asked for changes. The reviewers broke the code on purpose, 269 times in those three reviews and one change at a time. In 22 cases every test still passed. A few of those changed nothing that can be seen; the rest were gaps in the tests, and only the third review found a fault in the code itself. Before the reviews of the second and the third, the builder had done the same, and found three gaps and then two. The reviews of both still found more.

The tests were also larger than planned: 640 lines where the plan of the first pull request said 220. PLAT-0001 had gone the same way, with 820 where its plan said 330.

## What we learned
A test that passes shows that the code does something right, not that the test would notice if it stopped. A small script that flips a comparison, changes a number or drops a call, runs the tests and undoes the change finds some of the gaps in a minute, where each one left for the review costs part of a round.

It does not find them all, and a clean run proves little. CORE-0005's builder ran such a script, and the reviews still found rules that no test held: a filter left out, a path looked up in the wrong Snapshot. So after the script, go through the rules by hand and ask of each which test fails without it. What to try by hand is in `development/learning/lessons/try-the-wrong-one-of-two-inputs-when-you-break-your-own-code.md`.

Estimates went wrong because they counted rules, and tests are written per case. Count the cases, or take two to three times the first guess.

## What changed because of it
The implementer brief asks for it, under Tests (`development/implementer-brief.md`). There is no shared script: CORE-0005's builder wrote one and didn't keep it in the repository.
