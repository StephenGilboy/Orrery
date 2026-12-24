---
id: IDX-0002
context: index
epic: IDX
title: Systems
type: shell
wave: 2
branch: story/IDX-0002-systems
model_tier: mid
paths:
  - crates/index/Cargo.toml
  - "crates/index/src/systems/**"
  - crates/index/tests/systems.rs
depends_on: [CORE-0001]
decisions: [D-03, D-24, D-46, D-61]
blocked_by_oq: []
acceptance:
  - "The fixture gives four Systems, named from Cargo.toml and package.json, and (root), which holds the README"
  - "The package.json outside both workspaces is not a System, and its Files belong to the root"
  - "A workspace file that lists no members adds no System, and neither does a workspace file's own folder; a folder that is a member of both a Cargo and a pnpm workspace is one System, a crate, named from Cargo.toml"
  - "Member patterns of the form dir/* and plain paths are matched, relative to the workspace file's folder; any other pattern, and an exclude list, is a named problem and the other Systems are still found"
  - "A folder that matches dir/* and holds no manifest is passed over; a plain path that holds none is a named problem"
  - "A manifest that does not parse, or has no name, is a named problem, and the other Systems are still found"
security:
  - "Given a crate whose build.rs would write a marker file, when Systems are found, then the marker does not exist"
  - "Given a member pattern that is absolute or climbs out with .., when Systems are found, then it is a named problem and matches nothing"
tasks:
  - "Cargo workspaces"
  - "pnpm workspaces"
  - "Problems"
---

## Intent
Every File gets a place on the map: the crate, package or Worker it is part of, or the root. The list is read from the Repository's own manifests, not typed in.

## Interface
In: a Commit's paths and the bytes of its manifests (`Cargo.toml`, `package.json`, `pnpm-workspace.yaml`). Out: Systems and problems. It reads nothing itself.

## Notes
Before asking for review, the builder runs this code once on a real clone of Polyphony, outside CI, and puts the output in the notes: every System found at `bafd109`, which should be 32 and the root, and every problem. The fixture: a Cargo workspace with two crates at the root, a pnpm workspace with two packages in a subfolder, as Polyphony has in `edge/`, a `package.json` in neither, a second workspace file with no members, and a README at the root. Which System a File is in is CORE-0001's function. At trust boundary B2.

## Out of scope
Grouping Systems under Stephen's names (open question 6).
