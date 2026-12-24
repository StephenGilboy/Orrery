# APP: `crates/app`

Owns: the window.

## Slice 1a

The story files are what counts. They were cut from the drafts in `development/plan.md` (D-40).

| Story | Outcome | Depends on |
| --- | --- | --- |
| [APP-0001](../stories/APP-0001-ui-spike.md) | Spike: prove the interface stack | PLAT-0009 |
| [APP-0002](../stories/APP-0002-strata-view.md) | The Strata view | APP-0001, CORE-0008 |
| [APP-0003](../stories/APP-0003-steps-and-diff.md) | Step list, Narration and diff | APP-0002, SVC-0005 |
| [APP-0004](../stories/APP-0004-opening-and-errors.md) | Opening, empty and error states | APP-0002, APP-0003 |
| [APP-0006](../stories/APP-0006-one-change-at-a-time.md) | Read one change at a time | APP-0002, APP-0003 |
| [APP-0005](../stories/APP-0005-running-app.md) | The running app | APP-0004, APP-0006, SVC-0004 |

## Later chunks

A chunk is one outcome for one epic. It becomes one story or several when its milestone is broken down, after the gate before it has passed. Open questions are in `requirements/open-questions.md`.

### Milestone 1b: show what it reaches

| Chunk | Epic | Outcome | Known | Decide first |
| --- | --- | --- | --- | --- |
| Reached Blocks and edges | APP | Reached Blocks are outlined, and edges are drawn between Plates | The Phase 1 pull request board shows the look | Nothing |
| Groups of Packages | CORE, then APP | Packages are grouped under your names | Slice 1a draws 32 Blocks and the root | Open question 6 |

### Milestone 2: Score strip on a real path

| Chunk | Epic | Outcome | Known | Decide first |
| --- | --- | --- | --- | --- |
| The Score strip | APP | The strip under the map, with the Marker in step on both | The Phase 1 pull request board shows it at a smaller scale | Nothing |

### Milestone 3: before and after

| Chunk | Epic | Outcome | Known | Decide first |
| --- | --- | --- | --- | --- |
| The input editor | APP | Inputs can be edited, from the Function’s types | The Phase 1 run board shows the look | Open question 15 |

### Milestone 4: request walkthrough, and Town

| Chunk | Epic | Outcome | Known | Decide first |
| --- | --- | --- | --- | --- |
| The walkthrough view | APP | The Phase 1 walkthrough board, working | That board | Nothing |
