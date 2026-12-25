---
id: IDX-0002
context: index
epic: IDX
title: Packages
status: done
type: shell
wave: 2
branch: story/IDX-0002-packages
model_tier: mid
paths:
  - crates/index/Cargo.toml
  - "crates/index/src/packages/**"
  - crates/index/tests/packages.rs
  - crates/index/src/lib.rs
  - crates/index/src/deep_stack.rs
  - crates/index/src/functions/syntax.rs
  - crates/core/tests/model.rs
depends_on: [CORE-0001]
decisions: [D-03, D-24, D-46, D-61, D-65, D-66, D-87]
blocked_by_oq: []
acceptance:
  - "The fixture gives four Packages, named from Cargo.toml and package.json, and (root), which holds the README"
  - "The package.json outside both workspaces is not a Package, and its Files belong to the root"
  - "A workspace file that lists no members adds no Package, and neither does a workspace file's own folder, unless another workspace lists it; a folder that is a member of both a Cargo and a pnpm workspace is one Package, a crate, named from Cargo.toml"
  - "Member patterns of the form dir/* and plain paths are matched, relative to the workspace file's folder, whatever . segments and slash at the end they are spelt with, and * alone is every folder beside the workspace file; any other pattern, and an exclude list, is a named problem and the other Packages are still found"
  - "A folder that matches dir/* and holds no manifest of the workspace's own sort is passed over; a plain path that holds none is a named problem"
  - "A manifest that does not parse, has no bytes, has no name or one over 1,000 bytes is a named problem, and the other Packages are still found"
  - "With no manifest at all there is one Package, the root, and no problem"
security:
  - "Given a crate whose build.rs would write a marker file, when Packages are found, then the marker does not exist"
  - "Given a member pattern that is absolute or climbs out with .., when Packages are found, then it is a named problem and matches nothing"
  - "Given manifests of any bytes, when Packages are found, then nothing panics and the root is there"
  - "Given a manifest of 2 MB that nests without end in brackets, tables, dotted keys inside inline tables or YAML's lists and keys, repeats aliases or holds only bad patterns, when Packages are found on a thread with a 2 MB stack, then an answer comes back and has at most one problem for each manifest and reason"
  - "Given a name or a pattern with a quote, a line break or a mark that turns text around, when Packages are found, then the name comes back unchanged and the problem holds the pattern escaped"
tasks:
  - "Cargo workspaces"
  - "pnpm workspaces"
  - "Problems"
---

## Intent
Every File gets a place on the map: the crate, package or Worker it is part of, or the root. The list is read from the Repository's own manifests, not typed in.

## Interface
In: every manifest of a Commit (`Cargo.toml`, `package.json`, `pnpm-workspace.yaml`) by its path, with its bytes, or none for one that is a link or too large. Out: Packages and problems. It reads nothing itself.

## Notes
Before asking for review, the builder runs this code once on a real clone of Polyphony, outside CI, and puts the output in the notes: every Package found at `bafd109`, which should be 32 and the root, and every problem. The fixture: a Cargo workspace with two crates at the root, a pnpm workspace with two packages in a subfolder, as Polyphony has in `edge/`, a `package.json` in neither, a second workspace file with no members, and a README at the root. The folder in both workspaces is a second, small fixture; if its `Cargo.toml` does not parse or has no name, that is a named problem and the folder is not a Package. Which Package a File is in is CORE-0001's function. At trust boundary B2.

## Out of scope
Grouping Packages under Stephen's names (open question 6).
