---
id: CORE-0002
context: core
epic: CORE
title: Kinds
status: done
type: domain
wave: 2
branch: story/CORE-0002-kinds
model_tier: mid
paths:
  - "crates/core/src/change/kinds/**"
  - crates/core/tests/kinds.rs
depends_on: [CORE-0001]
decisions: [D-16, D-26, D-48]
blocked_by_oq: []
acceptance:
  - "The ten paths of #565 give code 1, tests 5 and paper trail 4"
  - "development/scripts/check.sh is code, and crates/x/tests/README.md is tests, because the tests rule comes first"
  - "a.test.ts, a.spec.ts and a_test.rs are tests, and contest/a.rs and latest.ts are code; case counts, so Tests/a.rs, a.TEST.ts and README.MD are code"
  - "A rule list written in the test that makes .sql files paper trail is applied in order, and the first match wins"
  - "With an empty rule list every File is code"
tasks:
  - "The rule type"
  - "The default list"
---

## Intent
Code, tests and paper trail are read apart, so you see first how much of a Pull request is the change itself.

## Interface
The default rules, in this order: a path segment `test` or `tests`, or a name ending in `.test.ts`, `.spec.ts` or `_test.rs`, is tests; a name ending in `.md` is paper trail; everything else is code. `KindRules::kind_of` gives the Kind of a path, and `|path| rules.kind_of(path)` is what the Strata layout asks for.

## Notes
The ten paths come from `git diff --name-only ca7b004 bafd109` in Polyphony. A File that is itself named `test` has that segment, so it is tests. A renamed File is judged by its new path.

## Out of scope
Storing or editing the rules (D-48).
