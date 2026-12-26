---
id: CORE-0013
context: core
epic: CORE
title: Packages in Applications
status: done
type: domain
wave: 16
branch: story/CORE-0013-packages-in-applications
model_tier: mid
paths:
  - crates/core/src/model/application.rs
  - crates/core/src/model/mod.rs
  - crates/core/tests/applications.rs
depends_on: [CORE-0001]
decisions: [D-08, D-46, D-65, D-66, D-80, D-123, D-124]
blocked_by_oq: []
acceptance:
  - "The 34 Packages of Polyphony at c9588bc, written in the test with their folders and names, give the fourteen groups of D-123, each with exactly the Packages that D-123 names: ten Applications, two Libraries, the shared packages and the root"
  - "Every Package of either Commit is in exactly one group, the root in a group of its own, for any generated Packages"
  - "motif, core, -core, motif- and @scope/x-wasm have the short names motif, core, -core, motif- and x; x-core-wasm is x-core; Fugue and fugue are two; @scope/ stays @scope/, and only an npm Package has a scope"
  - "A Package that is in one folder of both Commits is in one group, by its name in the head; one that only the base has is there too; a Library that gets a Worker in the head is one Application, with its crates in it"
  - "Without a Worker, a -core or a -wasm among the Packages, each is a group of its own under its name in the manifest, and there are no shared packages; with no Package but the root, there is the root alone"
  - "A folder called workers counts only directly above the Package's own: edge/workers/x does, workers/a/x and edge/my-workers/x don't"
  - "The id of an Application or a Library is the same after a Package is added to it, after one is taken from it that leaves it an Application or a Library, and after a Library becomes an Application; if what is left has no Worker and no -core or -wasm, its Packages go by rule 3 of D-124; such a group, a Package alone and the shared packages never have the same id, whatever the Packages are called"
  - "Groups come back in one order whatever order the Packages were in: the Applications and Libraries together by their short name, or the Packages alone by their folder, then the shared packages, then the root; and the Packages in a group by their folder. If no Package is left for the shared packages, that group isn't there"
tasks:
  - "The short name"
  - "Groups of two Commits"
---

## Intent
The first level of the zoom shows the things that have a name, such as Cadence and Fugue, and not 34 Packages. This says which Package is in which.

## Interface
```rust
pub enum GroupId { Named(ShortName), Alone(RepoPath), Shared, Root }
pub enum GroupKind { Application, Library, Alone, Shared, Root }
pub struct PackageGroup { id: GroupId, kind: GroupKind, name: String, packages: Vec<Package> }
pub fn group_packages(base: &Packages, head: &Packages) -> Vec<PackageGroup>;
```
The names are the builder's to improve. Fields are read through functions, as in the rest of the model.

## Notes
Pure Core, with no input that an attacker reaches first: names have been through IDX-0002, and are kept as they are. A name is taken apart by characters, so one with letters of several bytes is no panic. The test on Polyphony is the 34 rows as data; D-124 has the counts for two older Commits. Slice 1a's map doesn't change, and nothing calls this until the Scene of the zoom does.

The Glossary has Application and Library already.

## Out of scope
Drawing the groups, their places and slots (the chunk “The Scene of the zoom”). Settings that change the grouping.
