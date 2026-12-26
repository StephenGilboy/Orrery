---
title: Measure each stage on the machine that will run it, and one thread against many
happened: 2026-12-26
basis: measured
themes: [performance]
applies_when: something is slower on one machine than on another, or work was spread over threads and timed on one machine only
evidence: ["https://github.com/StephenGilboy/Orrery/pull/127", "development/backlog/pr-notes/SVC-0007.md", "development/decisions/D-0115-a-file-is-parsed-without-the-parsers-log-first.md"]
---

## What happened
A first opening took 3.3 s on a Mac mini and 2.0 s in a slower cloud container. Two guesses were written down: the disk, and the Mac's slower cores. A script that timed each stage of the largest part, the Snapshot, with one to eight threads, showed that both were wrong. On the Mac eight threads took 3.1 s and one took 2.4 s. The parser wrote a log line for each character, and on macOS threads hold each other up in formatting text. Without the log the Snapshot takes 0.6 s and the whole opening 0.8 s.

## What we learned
That more threads help had been measured in the container only, where it was true. The total alone would never have shown it: one run with a single thread did. So time the stages apart, run once with one thread, and do both on the machine that people will use, before guessing a cause.

## What changed because of it
Files are parsed without the log first (D-115). No rule is changed yet.
