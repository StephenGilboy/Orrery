# Architecture

In this file “you” is Stephen.

Seven crates. One of them, the Core, holds every rule and does no input or output. The other six read, store, draw and serve.

```mermaid
flowchart TD
  claude["Claude app<br/>the Narrator"]:::out --> mcp["mcp<br/>serves Claude"]
  you["You<br/>screen and keys"]:::out --> app["app<br/>the window"]
  mcp --> service["service<br/>use cases and queries"]
  app --> service
  service --> git["git<br/>reads Commits"]
  service --> index["index<br/>finds Functions"]
  service --> store["store<br/>keeps the cache"]
  git --> core["core<br/>every rule, no input or output"]
  index --> core
  store --> core
  git --> repo["Repository<br/>read only"]:::out
  store --> sqlite["SQLite files<br/>app data folder"]:::out
  classDef out stroke-dasharray: 5 5
```

Arrows show who calls or reads whom. Dashed boxes sit outside the app. `service` also calls the Core directly, and every crate may use the Core’s types while the Core uses none of theirs.

## The crates

| Crate | Owns | Touches | May depend on |
| --- | --- | --- | --- |
| `core` | The change rules (Kinds, Function changes, Steps), the World of the map, the Walkthrough state | Nothing | Nothing in the workspace |
| `git` | Reading a Repository: Commits, trees, blobs, the Diff between two Commits | The checkout, read only | `core` |
| `index` | The Indexers: Functions from Rust and TypeScript Files, Packages from manifests | Only the bytes it is handed | `core` |
| `store` | The cache of parsed Files, keyed by blob id. The Walkthrough event log and the slot table | Two SQLite files per Repository, in the app’s own data folder: a cache that can be rebuilt, and a state file that never is (D-32) | `core` |
| `service` | The use cases: open a Pull request, move the Marker, mark Understood, set Narration. Also the queries the interface and Claude read | Calls the three crates above | `core`, `git`, `index`, `store` |
| `app` | The window: the map, step list, diff pane, empty and error states | Screen, keyboard, pointer | `service` |
| `mcp` | The local server the Claude app starts | Stdio to Claude, a local socket to the app | `service` |

## Rules that hold everywhere

- The Core has no clock, no randomness and no file or network access. Times and ids are passed in.
- `app` and `mcp` contain no rule. They ask `service` and draw or relay the answer.
- Nothing in the workspace starts a process or runs anything from the opened Repository. A lint that bans `std::process::Command` is part of the gate.
- Nothing is written into the opened Repository.
- Unsafe code is forbidden. `unwrap`, `expect` and `panic` are denied by lint, as in Polyphony.
- Each command, and each stage of opening a Pull request, writes one structured log line with its duration. A diagnostics panel shows the last run.
- The build and the gate run in one container, built from a pinned base image (D-57), locally and in CI. The app itself runs natively.

## What happens when a Pull request is opened

1. `service` asks `git` for the head Commit and its first parent, the base.
2. `git` returns the Diff: Files and Hunks. Nothing from the Repository is executed.
3. `service` asks for a Snapshot of each Commit. `store` already holds every File whose blob it has seen, so only changed Files reach an Indexer.
4. The Core sorts Files into Kinds, attaches each Hunk to a Function and builds the Steps. It refuses a result that leaves a Hunk out.
5. The Core puts everything in its place on the map, which gives the World.
6. `app` draws the World, the step list and the diff. `mcp` serves the same answers to Claude.

## How Claude connects

The Claude app starts `mcp` as a local server over stdio, and `mcp` talks to the running app over a local socket. Claude reads the Pull request, the Steps and the source, then writes Narration back. The app stores Narration with the base and head ids and shows it as generated. Text from the Repository reaches Claude marked as content from the Repository, not as instructions.

A remote connector cannot do this job: those connect from Anthropic’s cloud, not from the device, so they cannot reach an app on a laptop ([Claude support](https://support.claude.com/en/articles/11175166-get-started-with-custom-connectors-using-remote-mcp)).
