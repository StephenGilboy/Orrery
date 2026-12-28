# STO: `crates/store`

Owns: the cache, the event log, the slot table.

## Slice 1a

The story files are what counts. They were cut from the drafts in `development/plan.md` (D-40).

| Story | Outcome | Depends on |
| --- | --- | --- |
| [STO-0001](../stories/STO-0001-cache.md) | The cache keyed by blob | CORE-0001 |
| [STO-0002](../stories/STO-0002-walkthrough-events-and-slots.md) | Walkthrough events and the slot table | CORE-0004, CORE-0005 |

## Later chunks

A chunk is one outcome for one epic. It becomes one story or several when its milestone is broken down, after the gate before it has passed. Open questions are in `requirements/open-questions.md`.

### Zoom 1: into a function

| Story | Outcome | Depends on |
| --- | --- | --- |
| [STO-0003](../stories/STO-0003-groups-and-tours-in-the-state-file.md) | The place of each Application and the Tour are kept | CORE-0014, CORE-0015, STO-0002 |
| [STO-0004](../stories/STO-0004-annotations-in-the-state-file.md) | Annotations are kept | CORE-0016, STO-0003 |
| [STO-0005](../stories/STO-0005-questions-in-the-state-file.md) | Questions are kept | CORE-0017, STO-0004 |
| [STO-0006](../stories/STO-0006-explanations-of-functions.md) | What Claude wrote about a Function is there after a restart (D-185) | CORE-0022, STO-0004 |

### Milestone 1b: show what it reaches

| Chunk | Epic | Outcome | Known | Decide first |
| --- | --- | --- | --- | --- |
| Edges in the cache | STO | Edges are cached, so a second open resolves nothing again | An edge can depend on more than one blob | The cache key for an edge. The Orchestrator decides |
