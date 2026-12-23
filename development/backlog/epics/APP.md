# APP: `crates/app`

Owns: the window.

## Slice 1a

The drafts are in `development/plan.md`, under “Slice 1a: the stories”. Each becomes a story file under `development/backlog/stories/` once it passes the ready test, and from then on the story file is what counts.

| Story | Intent | Depends on |
| --- | --- | --- |
| APP-0001 | A spike. Prove that an all-Rust window can draw the map and a diff, and be tested with no display, before anything depends on that choice | PLAT-0001 |
| APP-0002 | Draw the Strata Scene so it can be used by keyboard and read through the accessibility tree | APP-0001, CORE-0005 |
| APP-0003 | Show the step list, Narration and the diff beside the map, so a Step can be read and marked Understood | APP-0001, SVC-0003 |
| APP-0004 | Cover opening a Repository and the empty and error states, so the app is usable without a terminal | APP-0002, APP-0003 |
| APP-0005 | Wire the real service and the socket into the running app, and start it on your Mac with one command | APP-0004, SVC-0004 |

## Later chunks

A chunk is one outcome for one epic. It becomes one story or several when its milestone is broken down, after the gate before it has passed. Open questions are in `requirements/open-questions.md`.

### Milestone 1b: show what it reaches

| Chunk | Epic | Outcome | Known | Decide first |
| --- | --- | --- | --- | --- |
| Reached Blocks and edges | APP | Reached Blocks are outlined, and edges are drawn between Plates | The Phase 1 pull request board shows the look | Nothing |
| Groups of Systems | CORE, then APP | Systems are grouped under your names | Slice 1a draws 32 Blocks and the root | Open question 6 |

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
