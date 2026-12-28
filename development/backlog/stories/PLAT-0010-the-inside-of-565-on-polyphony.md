---
id: PLAT-0010
context: Platform
epic: PLAT
title: The inside of real Functions on Polyphony
type: platform
wave: 20
branch: story/PLAT-0010-the-inside-of-565-on-polyphony
model_tier: mid
paths:
  - check-real.sh
  - crates/service/examples/real/
depends_on: [PLAT-0003, SVC-0008]
decisions: [D-08, D-22, D-90, D-119, D-120, D-121, D-164, D-165]
blocked_by_oq: []
acceptance:
  - "On Commit bafd109, claims_for_routed opens as CORE-0011 has it: the filter only in the base, std::iter::once only in the head, ScopeClaims::new changed, all else the same"
  - "BoundMotifs::claims_for_call, whose doc comment alone changed, has two steps, route and claims_for_routed, both the same"
  - "Every Function that #565 and #538 changed or added, in Rust and TypeScript Files, opens or says why not, and the check prints how many of each"
  - "check-real.sh --inside with a path and a Function's name prints its steps at both Commits with their line numbers, and the calls that were left out"
  - "On Commit 4740416, publishing in edge/workers/motif-fugue/src/shell/page-tools.ts opens with 18 steps on its own floor at the head, and publishPage with 14 at the base and one, asking, at the head"
  - "It prints the time of the slowest Function to open, and of claims_for_routed"
  - "With --inside and a name that isn't there it stops and says so, and without --inside it does what it did before"
tasks:
  - "The comparison"
  - "The list to check by hand"
---

## Intent
The gate of Zoom 1 is checked by hand against the code. This prints the list to check, from the real checkout, and finds what the built fixtures hid before Stephen does. Since D-189 the Function is one from a Pull request that Stephen picks.

## Interface
`check-real.sh <path to a full clone of Polyphony> [--inside <path> <Function>]`.

## Notes
The builder checks `claims_for_routed`, `BoundMotifs::check_call`, `publishing` of #710 and five Functions of #538 by hand, line by line, and writes in the notes what was drawn, what was left out and whether anything is missing by D-119. A Function that follows the rule and still reads badly is a finding against D-119, for the Orchestrator. It never runs in CI.

`publishing` is the Function that Stephen was in at the third walk, and the one the plan for following a value goes by. Until SVC-0015 all its steps are new; after it, the comparison with `publishPage` has the 14 steps that D-183 says are the same, and that story makes the check print it.

## Out of scope
Fixing what it finds in another crate.
