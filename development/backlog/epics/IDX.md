# IDX: `crates/index`

Owns: the Indexers and Packages.

## Slice 1a

The story files are what counts. They were cut from the drafts in `development/plan.md` (D-40).

| Story | Outcome | Depends on |
| --- | --- | --- |
| [IDX-0001](../stories/IDX-0001-rust-functions.md) | Functions in Rust Files | CORE-0001 |
| [IDX-0002](../stories/IDX-0002-packages.md) | Packages | CORE-0001 |
| [IDX-0003](../stories/IDX-0003-typescript-functions.md) | Functions in TypeScript Files | CORE-0001 |

## Later chunks

A chunk is one outcome for one epic. It becomes one story or several when its milestone is broken down, after the gate before it has passed. Open questions are in `requirements/open-questions.md`.

### Zoom 1: into a function

| Chunk | Epic | Outcome | Known | Decide first |
| --- | --- | --- | --- | --- |
| The inside of a Function | IDX | What each part of a body does to the data: decide, filter, map, reduce, call another Function, or anything else | In the Functions of #565 read by hand, the syntax was enough, and the parser of slice 1a gives that | What counts as one step, what is left out, and which code gets which symbol. The gate of Zoom 1 is checked by that rule. The Orchestrator decides |

### Milestone 1b: show what it reaches

| Chunk | Epic | Outcome | Known | Decide first |
| --- | --- | --- | --- | --- |
| Call edges in Rust | IDX | For each Function, the Functions it calls, inside a crate and across crates | rust-analyzer can run with build scripts and procedural macros turned off. rustdoc’s JSON output is still unstable | Open question 10 |
| Call edges in TypeScript | IDX | The same for TypeScript | scip-typescript exists and needs Node | Open question 10, or resolving imports on top of tree-sitter |
| The hop from TypeScript into Rust | IDX | An edge from a TypeScript call to the Rust Function behind the WASM wrapper | `checkCall` and `check_call` are linked only by name through wasm-bindgen | Open question 8 |
| Worker bindings | IDX | An edge from a binding in a Worker’s `wrangler.jsonc` to the entrypoint it names | Bindings are plain configuration. In Cadence, `MOTIF_TONIC` names `TonicMotif` | Open question 8 |

### Zoom 2: all five levels

| Chunk | Epic | Outcome | Known | Decide first |
| --- | --- | --- | --- | --- |
| What remembers | IDX | A step that reads or writes something that is kept is told from the others | In Cadence: the registry | How it is told. The Orchestrator decides |
| Entry points | IDX | The ways into each Application are found by rule | In Cadence: a web request, a timer, its registry and the public chat | Open questions 18 and 19 |
| Types and their fields | IDX | Named Types, with their fields | `ScopeClaims` has eight. TypeScript that leaves a type out needs a type checker | Open question 10, for the types left out |
