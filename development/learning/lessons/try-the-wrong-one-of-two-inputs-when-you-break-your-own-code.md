---
title: When you break your own code to try its tests, swap the inputs too, not only the operators
happened: 2026-12-24
basis: measured
themes: [testing, code-review]
applies_when: checking your own tests by mutation before a review, in code that takes two versions of one thing
evidence: ["https://github.com/StephenGilboy/Orrery/pull/14", "https://github.com/StephenGilboy/Orrery/pull/16", "development/backlog/pr-notes/CORE-0005.md"]
---

## What happened
Before each review of CORE-0005 a script changed the code one operator, number or call at a time, and nearly every change failed a test. The reviewers then made changes by hand and eleven of them passed: the base's name for the head's, the whole table for one parent's part of it, only the changed Files for all of them. The code was right each time, but two of the pull requests took extra rounds.

## What we learned
A script knows the operators of a language and not the meaning of two values of one type. Where a function takes a base and a head, an old and a new path, or a list and a part of it, use the wrong one on purpose. A property test that works the answer out a second, slower way catches most of these at once.

This is the second half of `development/learning/lessons/break-your-own-code-before-you-ask-for-review.md`, which is about the script.

## What changed because of it
For the third pull request 34 such changes were made by hand before the review, and the property test compares every Block with a second way of working it out. No rule is changed yet: the retrospective of slice 1a can say whether other stories met the same.
