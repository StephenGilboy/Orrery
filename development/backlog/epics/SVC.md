# SVC: `crates/service`

Owns: the use cases and queries.

## Slice 1a

The story files are what counts. They were cut from the drafts in `development/plan.md` (D-40).

| Story | Outcome | Depends on |
| --- | --- | --- |
| [SVC-0002](../stories/SVC-0002-snapshot.md) | The Snapshot of a Commit | GIT-0003, IDX-0001, IDX-0002, IDX-0003, STO-0001 |
| [SVC-0001](../stories/SVC-0001-open-a-pull-request.md) | Open a Pull request | GIT-0001, GIT-0002, SVC-0002, CORE-0003, CORE-0005, STO-0002 |
| [SVC-0003](../stories/SVC-0003-commands.md) | Commands and the Walkthrough | SVC-0001, CORE-0004 |
| [SVC-0005](../stories/SVC-0005-queries.md) | Queries | SVC-0003, CORE-0009 |
| [SVC-0004](../stories/SVC-0004-narrator-socket.md) | The socket for the Narrator | SVC-0005, MCP-0002 |
| [SVC-0006](../stories/SVC-0006-openings-in-order.md) | Openings in the order they were asked for | SVC-0004 |
| [SVC-0007](../stories/SVC-0007-a-quicker-first-opening.md) | A quicker first opening | SVC-0002, PLAT-0003 |

## Later chunks

A chunk is one outcome for one epic. It becomes one story or several when its milestone is broken down, after the gate before it has passed. Zoom 1 was begun before the gate of 1a, because Stephen asked for it on Dec 26, 2026. Open questions are in `requirements/open-questions.md`.

### Zoom 1: into a function

| Story | Outcome | Depends on |
| --- | --- | --- |
| [SVC-0008](../stories/SVC-0008-open-a-function.md) | A query gives the inside of a Function at both Commits | SVC-0005, CORE-0011, IDX-0004, IDX-0005 |
| [SVC-0009](../stories/SVC-0009-an-open-function-in-place.md) | The same with its places, for the window. | SVC-0008, CORE-0012 |
| [SVC-0010](../stories/SVC-0010-the-system-for-the-window.md) | The whole System with its places, for the window | CORE-0014, STO-0003, SVC-0005 |
| [SVC-0012](../stories/SVC-0012-annotations-over-the-socket.md) | Annotations come over the socket, only for lines of its changed Files | STO-0004, SVC-0004 |
| [SVC-0013](../stories/SVC-0013-questions-over-the-socket.md) | You ask, and the Narrator reads and answers | STO-0005, SVC-0012 |
| [SVC-0014](../stories/SVC-0014-what-was-touched-for-the-window.md) | What was touched, for the window | CORE-0019, SVC-0005 |
| [SVC-0015](../stories/SVC-0015-a-moved-function-opened-and-named.md) | A moved Function opens compared with where it came from, and the window says so | CORE-0020, SVC-0014, APP-0031, PLAT-0010 |
| [SVC-0016](../stories/SVC-0016-steps-and-explanations-over-the-socket.md) | The steps and their explanation, for Claude | STO-0006, SVC-0012, SVC-0015 |
| [SVC-0018](../stories/SVC-0018-an-explanation-for-the-window.md) | An explanation in the window without a second opening, and the map that is open for Claude | SVC-0016 |

### Milestone 1b: show what it reaches

| Chunk | Epic | Outcome | Known | Decide first |
| --- | --- | --- | --- | --- |
| Reach in the Snapshot and the queries | SVC | The Snapshot carries edges, and a query returns what a Step reaches | SVC-0002 and SVC-0003 are the pattern | Nothing |

### Tours: Claude shows you around

| Story | Outcome | Depends on |
| --- | --- | --- |
| [SVC-0011](../stories/SVC-0011-views-tours-and-where-you-are.md) | The Narrator reads where you are, and puts a View or a Tour in the window | CORE-0015, STO-0003, SVC-0009, SVC-0010, SVC-0004 |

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

### Milestone 4: request walkthrough

| Chunk | Epic | Outcome | Known | Decide first |
| --- | --- | --- | --- | --- |
| Commands and queries for a Path | SVC | The window and the Narrator can walk a Path | SVC-0003 is the pattern | Nothing |
