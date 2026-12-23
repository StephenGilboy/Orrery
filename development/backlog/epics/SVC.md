# SVC: `crates/service`

Owns: the use cases and queries.

## Slice 1a

The drafts are in `development/plan.md`, under “Slice 1a: the stories”. Each becomes a story file under `development/backlog/stories/` once it passes the ready test, and from then on the story file is what counts.

| Story | Intent | Depends on |
| --- | --- | --- |
| SVC-0002 | Build the Snapshot of a Commit by joining git, the Indexers and the cache, so only changed Files are parsed | GIT-0003, IDX-0001, IDX-0002, IDX-0003, STO-0001 |
| SVC-0001 | Open a Pull request end to end behind one call | GIT-0002, SVC-0002, CORE-0003, CORE-0005, STO-0002 |
| SVC-0003 | Give the window and the Narrator every command and query they need, so neither holds a rule | SVC-0001, CORE-0004 |
| SVC-0004 | Listen on a local socket for exactly the six things the Narrator may do, so an outside program can do nothing else | SVC-0003 |

## Later chunks

A chunk is one outcome for one epic. It becomes one story or several when its milestone is broken down, after the gate before it has passed. Open questions are in `requirements/open-questions.md`.

### Milestone 1b: show what it reaches

| Chunk | Epic | Outcome | Known | Decide first |
| --- | --- | --- | --- | --- |
| Reach in the Snapshot and the queries | SVC | The Snapshot carries edges, and a query returns what a Step reaches | SVC-0002 and SVC-0003 are the pattern | Nothing |

### Milestone 2: Score strip on a real path

| Chunk | Epic | Outcome | Known | Decide first |
| --- | --- | --- | --- | --- |
| Loading a path file | SVC | A path file is read, checked against the Snapshot, and its problems are reported | SVC-0002 is the pattern | Nothing |

### Milestone 3: before and after

| Chunk | Epic | Outcome | Known | Decide first |
| --- | --- | --- | --- | --- |
| Building both Commits | Decision, then SVC | Runnable code for the base and the head | Running starts with pure TypeScript and the Rust the WASM wrappers expose (D-06). A build runs the Repository’s own scripts | Open question 12 |
| The runner | SVC | A Function is run with given inputs inside the approved sandbox | Its review is two rounds and security-minded | Open question 12 |
| Stand-ins for impure Functions | CORE, then SVC | A Function that reads a store or calls a binding runs against a stand-in | D-06 puts these after the pure ones | Open question 16 |
| Timing | SVC | A duration per Stop from local replay | D-05. Polyphony’s logs give one duration per request, not per Function | Nothing |

### Milestone 4: request walkthrough, and Town

| Chunk | Epic | Outcome | Known | Decide first |
| --- | --- | --- | --- | --- |
| Commands and queries for a Path | SVC | The window and the Narrator can walk a Path | SVC-0003 is the pattern | Nothing |
