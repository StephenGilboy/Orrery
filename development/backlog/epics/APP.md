# APP: `crates/app`

Owns: the window.

## Slice 1a

The story files are what counts. They were cut from the drafts in `development/plan.md` (D-40).

| Story | Outcome | Depends on |
| --- | --- | --- |
| [APP-0001](../stories/APP-0001-ui-spike.md) | Spike: prove the interface stack | PLAT-0009 |
| [APP-0002](../stories/APP-0002-strata-view.md) | The Strata view | APP-0001, CORE-0008 |
| [APP-0007](../stories/APP-0007-turn-and-zoom.md) | Turn and zoom the map | APP-0002 |
| [APP-0003](../stories/APP-0003-steps-and-diff.md) | Step list, Narration and diff | APP-0002, SVC-0005 |
| [APP-0004](../stories/APP-0004-opening-and-errors.md) | Opening, empty and error states | APP-0002, APP-0003 |
| [APP-0006](../stories/APP-0006-one-change-at-a-time.md) | Read one change at a time | APP-0004, APP-0007 |
| [APP-0008](../stories/APP-0008-warnings-and-diagnostics.md) | Warnings and diagnostics | APP-0004, APP-0006 |
| [APP-0005](../stories/APP-0005-running-app.md) | The running app | APP-0006, APP-0008, SVC-0004, SVC-0006 |
| [APP-0009](../stories/APP-0009-what-the-first-test-found.md) | What the first test of the window found | APP-0005 |
| [APP-0010](../stories/APP-0010-the-current-step-on-the-map.md) | The current Step on the map | APP-0009 |
| [APP-0011](../stories/APP-0011-map-and-diff-together.md) | The map and the diff lead to each other | APP-0010 |
| [APP-0012](../stories/APP-0012-the-bar-names-what-is-selected.md) | The bar above the diff names what is selected on the map | APP-0011 |

## Later chunks

A chunk is one outcome for one epic. It becomes one story or several when its milestone is broken down, after the gate before it has passed. Open questions are in `requirements/open-questions.md`.

### Zoom 1: into a function

| Chunk | Epic | Outcome | Known | Decide first |
| --- | --- | --- | --- | --- |
| Groups of Packages | CORE, then APP | Packages are grouped into Applications under your names | Slice 1a draws 32 Blocks and the root. Packages get a new place once | Open question 6 |
| The zoom | APP | One camera move from the System into a Function and back, with the way you came in view | It replaces the three Plates of slice 1a. Colours, labels and the accessibility work carry over | Nothing |
| Symbols | APP | Each step inside a Function is drawn as its flowchart symbol. A Type is shown and doesn't open yet | D-80 lists the six that Zoom 1 draws | Nothing |

### Milestone 1b: show what it reaches

| Chunk | Epic | Outcome | Known | Decide first |
| --- | --- | --- | --- | --- |
| Reached Blocks and edges | APP | Reached Blocks are outlined, and edges are drawn between Blocks | The Phase 1 pull request board shows the look, on the Plates that Zoom 1 replaces | Nothing |

### Zoom 2: all five levels

| Chunk | Epic | Outcome | Known | Decide first |
| --- | --- | --- | --- | --- |
| Entry points, links and Types | APP | All five levels are drawn, with the symbols for a link and for something that remembers. A link goes in to the one place the code has, and back out the way you came | D-80 | Nothing |

### Milestone 2: Score strip on a real path

| Chunk | Epic | Outcome | Known | Decide first |
| --- | --- | --- | --- | --- |
| The Score strip | APP | The strip under the map, with the Marker in step on both | The Phase 1 pull request board shows it at a smaller scale | Nothing |

### Milestone 3: before and after

| Chunk | Epic | Outcome | Known | Decide first |
| --- | --- | --- | --- | --- |
| The input editor | APP | Inputs can be edited, from the Function’s types | The Phase 1 run board shows the look | Open question 15 |

### Milestone 4: request walkthrough

| Chunk | Epic | Outcome | Known | Decide first |
| --- | --- | --- | --- | --- |
| The walkthrough view | APP | The Phase 1 walkthrough board, working | That board | Nothing |
