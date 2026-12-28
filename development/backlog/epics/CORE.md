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

A chunk is one outcome for one epic. It becomes one story or several when its milestone is broken down, after the gate before it has passed. Zoom 1 was begun before the gate of 1a, because Stephen asked for it on Dec 26, 2026. Open questions are in `requirements/open-questions.md`.

### Zoom 1: into a function

| Story | Outcome | Depends on |
| --- | --- | --- |
| [CORE-0010](../stories/CORE-0010-inside-a-function.md) | The model of the inside of a Function | CORE-0001 |
| [CORE-0011](../stories/CORE-0011-the-inside-before-and-after.md) | The inside of a Function, before and after | CORE-0010 |
| [CORE-0012](../stories/CORE-0012-the-steps-in-place.md) | Where the steps inside a Function stand | CORE-0011 |
| [CORE-0013](../stories/CORE-0013-packages-in-applications.md) | Packages in Applications | CORE-0001 |
| [CORE-0014](../stories/CORE-0014-the-system-in-place.md) | Every Application, File and Function has one place | CORE-0013, CORE-0008 |
| [CORE-0015](../stories/CORE-0015-views-and-tours.md) | What Claude may show on the map, and a Tour of it | CORE-0004 |
| [CORE-0016](../stories/CORE-0016-annotations.md) | A few lines with words of their own, as part of a Narration | CORE-0015 |
| [CORE-0017](../stories/CORE-0017-questions-about-lines.md) | What you ask about lines, and what is answered. Comes after Zoom 1 (D-155) | CORE-0016, IDX-0007, PLAT-0010, APP-0022, APP-0028, MCP-0008, MCP-0009 |
| [CORE-0018](../stories/CORE-0018-an-explanation-newer-than-your-mark.md) | An explanation set after your mark says so, and the mark stays (D-156) | CORE-0016, APP-0018 |
| [CORE-0019](../stories/CORE-0019-what-a-pull-request-touched.md) | Every Package, and in those that were touched the Files and Functions (D-181) | CORE-0003 |
| [CORE-0020](../stories/CORE-0020-what-a-new-function-comes-from.md) | A new Function that was moved or copied is known as such, within a File (D-183) | CORE-0006, CORE-0011 |
| [CORE-0021](../stories/CORE-0021-following-a-value.md) | Which steps a value goes through, and what each way leaves (D-184) | IDX-0007, APP-0023 |
| [CORE-0022](../stories/CORE-0022-an-explanation-of-a-function.md) | Claude’s lines for the steps of a Function, at the right step or not at all (D-185, D-186) | IDX-0008, CORE-0016 |

### Milestone 1b: show what it reaches

| Chunk | Epic | Outcome | Known | Decide first |
| --- | --- | --- | --- | --- |
| Reach, Boundary and Guard | CORE | From a Function change: its callers to a set depth, each Boundary crossed and the Guard on it | For #565, read by hand: `claims_for_call` and `check_call` end in `claims_for_routed` | Open question 13 |
| A fourth Step | CORE | “What it reaches”, after “What changed” | The Reading order already names it | Nothing |
| Renamed Functions | CORE | A renamed Function is shown as one change | Since D-183 it is said and compared within a File. It is still a removal and an addition | Whether one row is better, once D-183 has been used |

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
