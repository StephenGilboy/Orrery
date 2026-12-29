---
id: FU-0187
picked_up_by: "IDX-0009"
status: "done"
---

`const [key, sealKey, …] = await Promise.all([a(), b(), …])` gives five steps that have no names, and `const read = await Promise.all(xs.map(…))` a hexagon without `read`. PLAT-0010 found both by hand, in `startEnrolment` and `readR2` of Polyphony's #538. By D-119 a call of `Promise.all` is left out and what is in it stands as steps, and the name of the whole goes with the call that was left out.

**Does following a value stop there?** No. The lines of use are there. In `readR2` the loop over `read` comes from the hexagon, as it should. In `startEnrolment` whatever uses one of the five names has a line from all five steps. `if (sealKey === null || fingerprint === null)` uses two of them and has five lines, and so do `sealOwnerTotp` and `checkOwnerCode`. So nothing is lost on the way, but three steps look as if they had to do with a value and don't, and no step says which name is its own.

**How often?** Counted on Dec 29, 2026, in the TypeScript of Polyphony, with the Functions as the Indexer finds them:

| | A pattern takes it apart | One name for all | Any other use of `Promise.all` or `allSettled` |
| --- | --- | --- | --- |
| Changed or added in #565 | 0 | 0 | 0 |
| Changed or added in #538 | 1, `startEnrolment` | 1, `readR2` | 2 |
| Changed or added in #710 | 0 | 1, `publicState`, in a test | 0 |
| All 6,902 Functions at 7e6f9521 | 8 | 9 | 22 |

- In all eight the pattern and the list pair up one to one, with 2 to 5 names. No pattern takes apart what `Promise.allSettled` gives.
- The eight: `authenticatorSource`, `ownerTotpFor`, `ownerPagesPanel`, `list` and `viewOf` of `page.ts`, `ask` of `ask.ts`, `importTool` and `proposeTool`. None is in a test. `startEnrolment` isn't among them any more.
- 103 more calls of the two stand in no Function of their own, nearly all in tests that are closures. They aren't in the table.
- The search was by text and not by the tree, and I read the place of each of the 39.

It waits because PLAT-0010 changes nothing in another crate. It is rare, but the eight are at the start of the Functions that check who the owner is, where a reader most needs the names.

**What is done, and what stays:** since IDX-0009 (D-197) each of the names in a pattern stands at the step that gives its value and leads to that step alone. Where no step gives it, as for `ctx.store.inPublic()` in `importTool`, the name leads to what the entry uses. One name for the whole, such as `read` in `readR2`, stays as it was: the call that gives it is left out by D-119, so the hexagon has no name, and following `read` leads from it as before. Nobody plans to change that.
