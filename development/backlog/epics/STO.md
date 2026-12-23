# STO: `crates/store`

Owns: the cache, the event log, the slot table.

## Slice 1a

The drafts are in `development/plan.md`, under “Slice 1a: the stories”. Each becomes a story file under `development/backlog/stories/` once it passes the ready test, and from then on the story file is what counts.

| Story | Intent | Depends on |
| --- | --- | --- |
| STO-0001 | Cache parsed Files by blob, so a File is parsed once and base and head share everything unchanged | CORE-0001 |
| STO-0002 | Keep Walkthrough events and the slot table in a file that is never rebuilt, so what you marked is not lost | CORE-0004, CORE-0005 |

## Later chunks

A chunk is one outcome for one epic. It becomes one story or several when its milestone is broken down, after the gate before it has passed. Open questions are in `requirements/open-questions.md`.

### Milestone 1b: show what it reaches

| Chunk | Epic | Outcome | Known | Decide first |
| --- | --- | --- | --- | --- |
| Edges in the cache | STO | Edges are cached, so a second open resolves nothing again | An edge can depend on more than one blob | The cache key for an edge. The Orchestrator decides |
