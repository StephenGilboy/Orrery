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

A chunk is one outcome for one epic. It becomes one story or several when its milestone is broken down, after the gate before it has passed. Zoom 1 was begun before the gate of 1a, because Stephen asked for it on Dec 26, 2026. Open questions are in `requirements/open-questions.md`.

### Zoom 1: into a function

| Story | Outcome | Depends on |
| --- | --- | --- |
| [IDX-0004](../stories/IDX-0004-steps-in-rust.md) | The steps inside a Rust Function | CORE-0010, IDX-0001 |
| [IDX-0005](../stories/IDX-0005-steps-in-typescript.md) | The steps inside a TypeScript Function | IDX-0004, IDX-0003 |
| [IDX-0006](../stories/IDX-0006-what-a-step-uses-in-rust.md) | What each step uses, in Rust | IDX-0005 |
| [IDX-0007](../stories/IDX-0007-what-a-step-uses-in-typescript.md) | What each step uses, in TypeScript | IDX-0005, IDX-0006 |
| [IDX-0008](../stories/IDX-0008-where-a-called-function-is.md) | Whether what a step calls is in the same File, only where that is certain (D-186) | CORE-0021 |
| [IDX-0009](../stories/IDX-0009-names-taken-from-promise-all.md) | Names taken from `Promise.all` stand at their steps, and following one leads to its own step (FU-0187) | IDX-0007, PLAT-0010 |
| [IDX-0010](../stories/IDX-0010-where-more-calls-lead.md) | More calls say where they lead: names by `use super::*` in Rust, Functions around, and each call of a step (FU-0173, FU-0190) | IDX-0008, APP-0035 |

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
