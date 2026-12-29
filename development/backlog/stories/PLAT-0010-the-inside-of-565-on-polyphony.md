---
id: PLAT-0010
context: Platform
epic: PLAT
title: The inside of real Functions on Polyphony
status: done
type: platform
wave: 20
branch: story/PLAT-0010-the-inside-of-565-on-polyphony
model_tier: mid
paths:
  - check-real.sh
  - crates/service/examples/real/
depends_on: [PLAT-0003, SVC-0008]
decisions: [D-08, D-22, D-90, D-119, D-120, D-121, D-125, D-131, D-151, D-160, D-164, D-165, D-176, D-179, D-184, D-189]
blocked_by_oq: []
acceptance:
  - "On Commit bafd109, claims_for_routed opens as CORE-0011 has it: the filter only in the base, std::iter::once only in the head, ScopeClaims::new changed, all else the same"
  - "BoundMotifs::claims_for_call, whose doc comment alone changed, has two steps, route and claims_for_routed, both the same"
  - "Every Function that #565, #538, #64 and #710 changed or added, in Rust and TypeScript Files, opens or says why not, and the check prints how many of each; one that has a body and doesn't open whole makes the check fail"
  - "check-real.sh --inside with a path and a Function's name prints its steps at both Commits with their line numbers, and the calls that were left out, in the first Pull request of the check that changed or added it, or in the Commit that is given"
  - "A Function without anything prints 'No steps to show here', one with other rows and no step 'It has no steps', and without a left-out call 'No calls were left out'"
  - "A changed Function of which no step, way, sheet or call differs prints that what a step uses changed, or something that isn't drawn here"
  - "On Commit 4740416, publishing in edge/workers/motif-fugue/src/shell/page-tools.ts opens with 18 steps on its own floor at the head, and publishPage with 14 at the base and one, asking, at the head"
  - "It prints the time of the slowest Function to open, and of claims_for_routed"
  - "With --inside and a name that isn't there it stops and says so, and without --inside it still compares all that it did before"
tasks:
  - "The comparison"
  - "The list to check by hand"
---

## Intent
The gate of Zoom 1 is checked by hand against the code. This prints the list to check, from the real checkout, and finds what the built fixtures hid before Stephen does. Since D-189 the Function is one from a Pull request that Stephen picks.

## Interface
`check-real.sh <path to a full clone of Polyphony> [--inside <path> <Function> [<Commit>]]`. The Commit is an id, the start of one, or `#` and a pull request's number. Without one it is the first of #565, #538, #64 and #710 that changed or added the Function, or else the first that has it.

## Notes
The builder checks `claims_for_routed`, `BoundMotifs::check_call`, `publishing` of #710 and five Functions of #538 by hand, line by line, and writes in the notes what was drawn, what was left out and whether anything is missing by D-119. A Function that follows the rule and still reads badly is a finding against D-119, for the Orchestrator. It never runs in CI.

`publishing` is the Function that Stephen was in at the third walk, and the one the plan for following a value goes by. Until SVC-0015 all its steps are new; after it, the comparison with `publishPage` has the 14 steps that D-183 says are the same, and that story makes the check print it.

## Out of scope
Fixing what it finds in another crate.
