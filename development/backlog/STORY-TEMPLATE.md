---
id: <EPIC>-<nnnn>
context: <the crate's name, or Platform>
epic: <PLAT | CORE | GIT | IDX | STO | SVC | APP | MCP>
title: <short title>
type: <domain | shell | platform | security | spike>
wave: <n>
branch: story/<ID>-<slug>
model_tier: <mid | top>
paths:
  - <a file or a folder/** this story may change; the plan may add more>
depends_on: []
decisions: []
blocked_by_oq: []
acceptance:
  - "<a behaviour, in Glossary words, with its expected value; failure cases are lines here too>"
security:
  - "Given <attacker's position>, when <what they try>, then <how it fails closed>"
tasks:
  - <best-guess steps; the plan replaces these>
---

## Intent
The outcome and why it matters, in two or three sentences of Glossary words. This is the part that binds: everything else in this file is the best guess at the time it was written, and the Implementer's approved plan may change it.

## Interface
Sketch of the types, if it helps. A starting point, not a contract.

## Notes
Constraints, links, anything the survey should look at. Anything faked names the first real call that will prove it.

## Out of scope
What this story deliberately leaves to others.
