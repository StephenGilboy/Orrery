# CORE: `crates/core`

Owns: every rule: Kinds, Function changes, Steps, the Strata layout, Walkthrough state. Later: Reach, Path, Score, Run.

## Slice 1a

The drafts are in `development/plan.md`, under “Slice 1a: the stories”. Each becomes a story file under `development/backlog/stories/` once it passes the ready test, and from then on the story file is what counts.

| Story | Intent | Depends on |
| --- | --- | --- |
| CORE-0001 | Give every crate the same checked types and the Indexer trait, so stories built side by side agree on what they exchange | PLAT-0001 |
| CORE-0002 | Sort Files into Kinds, so code, tests and paper trail are read apart | CORE-0001 |
| CORE-0006 | Say what happened to each Function, so a real change is told apart from a reworded comment | CORE-0001 |
| CORE-0003 | Build the Steps in Reading order with every Hunk in exactly one of them, which is the guarantee the walkthrough rests on | CORE-0002, CORE-0006 |
| CORE-0004 | Keep Walkthrough state as a fold of events, so the Marker, Understood and Narration can be stored and replayed | CORE-0001 |
| CORE-0005 | Lay out the Strata Scene so that a System stays in the same place from one Pull request to the next | CORE-0001 |

## Later chunks

A chunk is one outcome for one epic. It becomes one story or several when its milestone is broken down, after the gate before it has passed. Open questions are in `requirements/open-questions.md`.

### Milestone 1b: show what it reaches

| Chunk | Epic | Outcome | Known | Decide first |
| --- | --- | --- | --- | --- |
| Reach, Boundary and Guard | CORE | From a Function change: its callers to a set depth, each Boundary crossed and the Guard on it | For #565, read by hand: `claims_for_call` and `check_call` end in `claims_for_routed` | Open question 13 |
| A fourth Step | CORE | “What it reaches”, after “What changed” | The Reading order already names it | Nothing |
| Groups of Systems | CORE, then APP | Systems are grouped under your names | Slice 1a draws 32 Blocks and the root | Open question 6 |
| Renamed Functions | CORE | A renamed Function is shown as one change | Slice 1a shows a removal and an addition | Open question 7 |

### Milestone 2: Score strip on a real path

| Chunk | Epic | Outcome | Known | Decide first |
| --- | --- | --- | --- | --- |
| Path and Stop | CORE | A path file’s format, and a check that every Stop is a Function in the Snapshot | Two hops of a Polyphony request cannot be followed by reading code: the MCP SDK’s callback and the service binding. That is why a Path is written down and not derived | Open question 11 |
| The Score layout | CORE | One staff per System, Stops left to right | The Phase 1 board, Direction A | Nothing |

### Milestone 3: before and after

| Chunk | Epic | Outcome | Known | Decide first |
| --- | --- | --- | --- | --- |
| Run and Stand-in | CORE | Inputs, outputs and the comparison of two results | Both terms are reserved in the Glossary | Open question 15 |
| Stand-ins for impure Functions | CORE, then SVC | A Function that reads a store or calls a binding runs against a stand-in | D-06 puts these after the pure ones | Open question 16 |

### Milestone 4: request walkthrough, and Town

| Chunk | Epic | Outcome | Known | Decide first |
| --- | --- | --- | --- | --- |
| A Walkthrough over a Path | CORE | The Marker, Understood and Narration work on Stops as they do on Steps | The Glossary already defines a Walkthrough over both | Nothing |
