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
| [APP-0014](../stories/APP-0014-an-explanation-you-can-read.md) | An explanation you can read. From Stephen’s walk of #565 | APP-0012, MCP-0001 |
| [APP-0015](../stories/APP-0015-about-this-pull-request.md) | About this pull request: its title and description in the window | APP-0014 |
| [APP-0016](../stories/APP-0016-problems-where-they-matter.md) | Problems only where they matter | APP-0015 |
| [APP-0017](../stories/APP-0017-files-and-functions-you-can-tell-apart.md) | Files and functions that you can tell apart | APP-0016 |
| [APP-0018](../stories/APP-0018-fold-the-changes.md) | Fold the changes | APP-0017 |
| [APP-0026](../stories/APP-0026-a-click-opens-what-is-folded.md) | A click on the map opens what is folded | APP-0018 |

## Later chunks

A chunk is one outcome for one epic. It becomes one story or several when its milestone is broken down, after the gate before it has passed. Zoom 1 was begun before the gate of 1a, because Stephen asked for it on Dec 26, 2026. Open questions are in `requirements/open-questions.md`.

### Zoom 1: into a function

| Story | Outcome | Depends on |
| --- | --- | --- |
| [APP-0019](../stories/APP-0019-the-levels-of-the-zoom.md) | The System, its Applications, Files and Functions, each with its look | APP-0012, SVC-0010 |
| [APP-0020](../stories/APP-0020-in-and-out.md) | One click goes in, Escape goes out, and you see where you are | APP-0019, APP-0025 |
| [APP-0021](../stories/APP-0021-the-zoom-in-the-window.md) | The zoom takes the place of Strata in the window | APP-0020 |
| [APP-0022](../stories/APP-0022-the-code-of-where-you-are.md) | The code of the Function you are in, changed or not | APP-0021 |
| [APP-0013](../stories/APP-0013-the-symbols.md) | The symbols of the steps inside a Function | APP-0025, SVC-0009 |
| [APP-0023](../stories/APP-0023-into-a-function.md) | From the map into a Function and its steps | APP-0013, APP-0021 |
| [APP-0024](../stories/APP-0024-the-tour-on-the-map.md) | Claude moves the map, and leaves a Tour | APP-0022, APP-0023, APP-0028, SVC-0011 |
| [APP-0025](../stories/APP-0025-the-zoom-in-words.md) | The zoom in words, and floors with nothing on them | APP-0019 |
| [APP-0027](../stories/APP-0027-go-through-the-code.md) | From an explanation through its code, a few lines at a time. Needs nothing of the new map | APP-0018, SVC-0012 |
| [APP-0028](../stories/APP-0028-annotations-on-the-new-map.md) | The new map goes along | APP-0022, APP-0023, APP-0027 |
| [APP-0029](../stories/APP-0029-ask-about-the-lines.md) | You ask about the lines you select, and the answer stands there. Needs nothing of the new map; when it is built is Stephen's (D-155) | APP-0027, SVC-0013 |

### After the gate of Zoom 1: notes beside the code

| Chunk | Epic | Outcome | Known | Decide first |
| --- | --- | --- | --- | --- |
| Notes beside the code | APP | You write a question for Claude or a note for the backlog beside code, and Claude's answer stands there. It needs the state file, the service and two or three tools of the Narrator too | D-135, and `development/design/comments-on-code.md` | How you point at code on the map of Zoom 1, and what came of the walk of #259 |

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
