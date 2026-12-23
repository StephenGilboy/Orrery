---
title: Keep a pull request in draft until its review is done
happened: 2026-12-23
basis: observed
themes: [code-review, planning]
applies_when: opening a pull request that someone else can merge
evidence: ["https://github.com/StephenGilboy/Orrery/pull/1", "https://github.com/StephenGilboy/Orrery/pull/2"]
---

## What happened
The first pull request, with the whole planning set, was opened as ready and merged 78 seconds later. The fixes from its review had not been pushed yet, so they missed the merge and needed a second pull request and a second visit from Stephen.

## What we learned
"Ready" on GitHub reads as "please merge". Whoever merges can't see that fixes are still on their way. Draft is the signal that already exists for that.

## What changed because of it
Story pull requests already start as drafts. `AGENTS.md` (Orchestrator) now says the same for every other pull request.
