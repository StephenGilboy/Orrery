---
id: IDX-0009
context: index
epic: IDX
title: Names taken from Promise.all stand at their steps
status: done
type: domain
wave: 26
branch: story/IDX-0009-names-taken-from-promise-all
model_tier: mid
paths:
  - "crates/index/src/inside/**"
  - "crates/index/tests/**"
depends_on: [IDX-0007, PLAT-0010]
decisions: [D-119, D-125, D-131, D-151, D-172, D-178, D-197]
blocked_by_oq: []
acceptance:
  - "const [a, b] = await Promise.all([f(), g()]) has two steps, f bound to a and g bound to b, and what uses a later has a line from f and none from g"
  - "The same with Promise.allSettled, with let and var, and where the names are assigned in a statement of their own and not declared"
  - "An entry with several steps gives its name to the one whose value the entry is; an entry that is no step, such as a constant or a call that is left out, takes nothing from its neighbours, and its name leads to what the entry uses; if the names are assigned, to the cube of the assignment, which uses that"
  - "A gap in the pattern moves no name to another step, and a pattern in the pattern, such as [{ a, b }, c], gives its step all its names"
  - "Everything else is as today: a rest, a spread, a list that isn't written there or one of another length, one name for the whole, a Promise.all without await, and Promise.all of something that isn't the global Promise, such as a parameter called Promise"
  - "startEnrolment of Polyphony's #538 has key, sealKey, fingerprint, sessionRef and backupKey at their five steps, the decision on sealKey and fingerprint has lines from those two of the five alone, and the eight Functions of FU-0187 are right when read by hand"
  - "Every other Function of Polyphony at the Commit of FU-0187 has the same steps, names and lines as before"
tasks:
  - "The names at the steps"
  - "The lines from each name to its own step"
---

## Intent
You walk through a Function by following its values. Where several calls run side by side, each step says which value is its own, and following that value leads to that step and to no other.

## Interface
None new. `bound_to` of a step and the lines of use say more than before.

## Notes
- FU-0187 has what was measured: following doesn't stop today, but what uses one of the names leads to all the steps in the list. 8 of 6,902 TypeScript Functions of Polyphony have it, always one to one. So the rule needs only that case, and the Orchestrator ruled on Dec 29, 2026, that all else stays as it is.
- The builder settles the rule in a decision of its own that amends D-119, and asks the Orchestrator for its number.
- `./check-real.sh CLONE --inside PATH FUNCTION '#538'` prints the steps with their names. It doesn't print the lines of use, so those need a throwaway program or a test.
- Stephen's walk through one Function doesn't wait for it, since nothing is lost and only too many lines are drawn. It changes the same files as IDX-0008, so the two aren't built beside each other (D-41).

## Out of scope
One name for a whole list, such as `const read = await Promise.all(xs.map(f))`: following it works, and only the name isn't at the hexagon. `Promise.race` and `Promise.any`, which give one value that can come from each. The same in Rust, such as `tokio::join!`: calls in a macro have rules of their own.
