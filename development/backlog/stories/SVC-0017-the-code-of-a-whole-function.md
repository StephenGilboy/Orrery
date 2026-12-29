---
id: SVC-0017
context: service
epic: SVC
title: The code of a whole Function, before and after, for the window
status: done
type: shell
wave: 26
branch: story/SVC-0017-the-code-of-a-whole-function
model_tier: mid
paths:
  - "crates/service/src/api/**"
  - "crates/service/tests/**"
  - "crates/core/src/change/lines/**"
  - "crates/core/src/inside/**"
  - "crates/core/tests/**"
depends_on: [CORE-0021]
decisions: [D-94, D-164, D-179, D-180, D-184]
blocked_by_oq: []
acceptance:
  - "For the id that a Function has on the map the answer has its text in each Commit that has it, from its doc comment to its last line, and the lines that only this Commit has: in the head those that a Hunk adds, in the base those that one removes"
  - "In a renamed File the base has its old path, a Function that only one Commit has comes with that one, and a Function in a File without a change has no changed lines"
  - "An id that no Function has, and a Pull request that isn't open, are refused as opening a Function refuses them"
  - "For a stop of a value the Core gives the names that count, those of what the step uses of the value and the one it gives, also out of a pattern such as { slug, version: v }, and where they stand as whole names in a line; x.slug isn't slug, and ..slug is; what a loop, a list call or a way hands inward has no name there, not even that of the step itself (FU-0181)"
  - "With what the service exports alone a window gets from an id on the map to the lit names of a stop, and each of the 22 plain Types and &'_ str has a row in the test of the first value"
tasks:
  - "The changed lines of a Function"
  - "Both Commits in one answer"
  - "The names that count"
---

## Intent
Beside the map stands the whole Function while you follow a value through it, with what changed in it marked and the names lit that the value has at this step. For that the window needs the code from the service and the names from the Core, so that it holds no rule of its own.

## Interface
`Service::function_sources(&BlockId) -> Result<Sides<FunctionSource>, OpenFunctionError>`, with `FunctionSource::changed` beside its text. In the Core `ComparedInside::names_at(&Followed, Side)` and `places_of(names, line)`.

## Notes
Cut from APP-0034, which would have come to four pull requests. It takes FU-0167 with it. Nothing in `app` changes, so it can be built beside APP-0031.

## Out of scope
Drawing any of it (APP-0034). The source of what a step calls. What a name means: names are found by their letters, as D-184 says for the whole walk.
