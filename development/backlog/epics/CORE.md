# CORE: `crates/core`

Owns: every rule: Kinds, Function changes, Steps, the Strata layout, Walkthrough state. Later: Reach, Path, Score, Run.

## Slice 1a

The story files are what counts. They were cut from the drafts in `development/plan.md` (D-40).

| Story | Outcome | Depends on |
| --- | --- | --- |
| [CORE-0001](../stories/CORE-0001-model.md) | The model and the Indexer trait | PLAT-0001 |
| [CORE-0002](../stories/CORE-0002-kinds.md) | Kinds | CORE-0001 |
| [CORE-0004](../stories/CORE-0004-walkthrough-state.md) | Walkthrough state | CORE-0001 |
| [CORE-0005](../stories/CORE-0005-strata-layout.md) | The Strata layout | CORE-0001 |
| [CORE-0006](../stories/CORE-0006-function-changes.md) | Function changes | CORE-0001 |
| [CORE-0007](../stories/CORE-0007-diff-lines.md) | The lines of a diff | CORE-0001 |
| [CORE-0008](../stories/CORE-0008-wider-grid.md) | The wider grid | CORE-0005 |
| [CORE-0009](../stories/CORE-0009-hidden-changes.md) | The lines of a diff with some changes hidden | CORE-0005, CORE-0006, CORE-0007 |
| [CORE-0003](../stories/CORE-0003-steps.md) | Steps in Reading order | CORE-0002, CORE-0006 |

## Later chunks

A chunk is one outcome for one epic. It becomes one story or several when its milestone is broken down, after the gate before it has passed. Zoom 1 was begun before the gate of 1a, because Stephen asked for it on Dec 26, 2026; what his walk can change is marked in the stories. Open questions are in `requirements/open-questions.md`.

### Zoom 1: into a function

| Story | Outcome | Depends on |
| --- | --- | --- |
| [CORE-0010](../stories/CORE-0010-inside-a-function.md) | The model of the inside of a Function | CORE-0001 |
| [CORE-0011](../stories/CORE-0011-the-inside-before-and-after.md) | The inside of a Function, before and after | CORE-0010 |
| [CORE-0012](../stories/CORE-0012-the-steps-in-place.md) | Where the steps inside a Function stand. Waits for Stephen’s walk of #565 | CORE-0011 |
| [CORE-0013](../stories/CORE-0013-packages-in-applications.md) | Packages in Applications | CORE-0001 |

Still chunks:

| Chunk | Epic | Outcome | Known | Decide first |
| --- | --- | --- | --- | --- |
| The Scene of the zoom | CORE | Each level holds the next, and everything in it has one place that it keeps | The Scene is a tree, and the slot table is keyed by parent and child (D-61). The inside of a Function has its places in D-122. #538, with 64 Files, is one of its cases: on the map of slice 1a it can’t be read at its first view (FU-0084). The first level has the groups of D-123 and D-124; its cubes get a new place once | What Stephen’s walk of #565 says about the map. Which Functions an open Application shows: all of them, or those that changed. How a Function keeps its place when Entry points come between it and its Application in Zoom 2. The Orchestrator decides |

### Milestone 1b: show what it reaches

| Chunk | Epic | Outcome | Known | Decide first |
| --- | --- | --- | --- | --- |
| Reach, Boundary and Guard | CORE | From a Function change: its callers to a set depth, each Boundary crossed and the Guard on it | For #565, read by hand: `claims_for_call` and `check_call` end in `claims_for_routed` | Open question 13 |
| A fourth Step | CORE | “What it reaches”, after “What changed” | The Reading order already names it | Nothing |
| Renamed Functions | CORE | A renamed Function is shown as one change | Slice 1a shows a removal and an addition | Open question 7 |

### Zoom 2: all five levels

| Chunk | Epic | Outcome | Known | Decide first |
| --- | --- | --- | --- | --- |
| Links written down by hand | CORE | A link that can't be read from the code is written down, checked against the Snapshot and drawn dashed | Cadence hands `callMotif` to the MCP library, which calls it back. D-04 does the same for a Path | Open question 11, since such a file has the same home |
| Links between Applications | CORE | Code used in one Application and placed in another is a link, and Functions that only pass a call on are folded into it | Between Cadence and `check_call` three Functions do that. It needs the call edges of 1b | Open question 20 |

### Milestone 2: Score strip on a real path

| Chunk | Epic | Outcome | Known | Decide first |
| --- | --- | --- | --- | --- |
| Path and Stop | CORE | A path file’s format, and a check that every Stop is a Function in the Snapshot | Two hops of a Polyphony request cannot be followed by reading code: the MCP SDK’s callback and the service binding. That is why a Path is written down and not derived | Open question 11 |
| The Score layout | CORE | One staff per Package, Stops left to right | The Phase 1 board, Direction A | Nothing |

### Milestone 3: before and after

| Chunk | Epic | Outcome | Known | Decide first |
| --- | --- | --- | --- | --- |
| Run and Stand-in | CORE | Inputs, outputs and the comparison of two results | Both terms are reserved in the Glossary | Open question 15 |
| Stand-ins for impure Functions | CORE, then SVC | A Function that reads a store or calls a binding runs against a stand-in | D-06 puts these after the pure ones | Open question 16 |

### Milestone 4: request walkthrough

| Chunk | Epic | Outcome | Known | Decide first |
| --- | --- | --- | --- | --- |
| A Walkthrough over a Path | CORE | The Marker, Understood and Narration work on Stops as they do on Steps | The Glossary already defines a Walkthrough over both | Nothing |
