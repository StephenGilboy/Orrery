---
title: Ask a fresh reader before building from a plan
happened: 2026-12-23
basis: measured
themes: [planning, agents, code-review]
applies_when: a plan is finished and building is about to start
evidence: ["https://github.com/StephenGilboy/Orrery/blob/main/development/plan.md"]
---

## What happened
An agent that had not seen the plan being written read it cold and tried it out on two story drafts and one chunk. It returned 30 findings, 10 of them blocking. Four pieces that everything else needed had no story: the shared types, the reading of file contents, the service's queries and the final wiring. Each builder would have invented its own.

## What we learned
The gaps were between the stories, where no single story's author was looking.

## What changed because of it
The plan covered those pieces before anything was built ("Review record" in `development/plan.md`). Each milestone's stories are challenged by a fresh reviewer before they start.
