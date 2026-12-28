# Decisions

One series of numbers, two homes (D-33). A merged decision is never renumbered and never edited away: it changes only by a new entry that names the one it amends.

- **`requirements/decisions/`** holds Stephen's decisions, tagged `[DECIDED <date>]`. A new one merges only with his OK.
- **`development/decisions/`** holds the engineering decisions the Orchestrator makes, tagged `[ENGINEERING <date>]`. They merge like any story file and reach Stephen as a list. He can overturn one by saying so.

Each decision is its own file, `D-<number>-<slug>.md`, with the number padded to four digits so the folder lists them in order. It starts with its `### D-nn Title [TAG]` line and gives its reason and its way back. How the next number is taken is D-37.

## Stephen's decisions

| No. | Decision |
| --- | --- |
| D-01 | [The map is Strata](decisions/D-0001-the-map-is-strata.md) |
| D-02 | [A desktop app in Rust, written from scratch](decisions/D-0002-a-desktop-app-in-rust-written-from-scratch.md) |
| D-03 | [Indexing never executes Repository code](decisions/D-0003-indexing-never-executes-repository-code.md) |
| D-04 | [A Path comes from a checked path file](decisions/D-0004-a-path-comes-from-a-checked-path-file.md) |
| D-05 | [Timing comes from local replay](decisions/D-0005-timing-comes-from-local-replay.md) |
| D-06 | [Running starts with pure Functions](decisions/D-0006-running-starts-with-pure-functions.md) |
| D-07 | [The Claude app is the Narrator](decisions/D-0007-the-claude-app-is-the-narrator.md) |
| D-08 | [Version one assumes Polyphony's conventions](decisions/D-0008-version-one-assumes-polyphony-s-conventions.md) |
| D-09 | [The first slice is the Pull request walkthrough](decisions/D-0009-the-first-slice-is-the-pull-request-walkthrough.md) |
| D-27 | [The project is named Orrery](decisions/D-0027-the-project-is-named-orrery.md) |
| D-28 | [The interface is egui and wgpu](decisions/D-0028-the-interface-is-egui-and-wgpu.md) |
| D-29 | [Public from the first commit, PolyForm Noncommercial](decisions/D-0029-public-from-the-first-commit-polyform-noncommercial.md) |
| D-30 | [Built the way Polyphony is built](decisions/D-0030-built-the-way-polyphony-is-built.md) |
| D-31 | [At most two builders at a time](decisions/D-0031-at-most-two-builders-at-a-time.md) |
| D-36 | [Orrery is not on Lantern's board](decisions/D-0036-orrery-is-not-on-lantern-s-board.md) |
| D-80 | [The map is one continuous zoom](decisions/D-0080-the-map-is-one-continuous-zoom.md) |
| D-123 | [Polyphony has fourteen cubes on the first level](decisions/D-0123-polyphony-has-fourteen-cubes-on-the-first-level.md) |
| D-136 | [Files are a level, each kind of thing has its own look, and Claude can move the map](decisions/D-0136-files-are-a-level-and-each-kind-of-thing-has-its-own-look.md) |
| D-189 | [Zoom 1 is judged by one function that you walk through](decisions/D-0189-zoom-1-is-judged-by-one-function.md) |

The engineering decisions are listed by their folder, `development/decisions/`, and not here, so that adding one never touches `requirements/`.
