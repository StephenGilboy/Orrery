### D-124 How Packages are grouped into Applications [ENGINEERING 2026-12-26]

In D-80 “Packages are grouped into Applications” means Libraries too. The Core groups Packages by a rule on their names and folders, not by a list of Polyphony's names.

1. **The short name.** From the name in the manifest, leave out an npm scope such as `@polyphony/`, then `motif-` at the start, then one of `-core`, `-wasm` and `-worker` at the end. A scope, a start or an ending is left out only if something is left after it. So `@polyphony/motif-fugue`, `fugue-core` and `@polyphony/fugue` are all `fugue`, and `motif` stays `motif`. Upper and lower case differ.
2. **Applications and Libraries.** Packages with one short name belong together. They are an Application if one of them stands in a folder directly inside one called `workers`. If none does, they are a Library if one of them had `-core` or `-wasm` left out, as Counterpoint and Arpeggio.
3. **The others** are together in one group, the shared packages. If there are no others, there is no such group. If there is neither an Application nor a Library, each Package is a group of its own under its name in the manifest, and there are no shared packages.
4. **The root** is always a group of its own.

An Application or a Library is shown under its short name with spaces for `-` and a capital at the start: `mail-capture` is “Mail capture”. Two ids that differ only in a capital, or an odd name such as `-core`, may look alike or strange there; their ids still differ. The last two are “Shared packages” and `(root)`.

For a Pull request the rule is applied once, to the Packages of both Commits together. A Package that is in both, by its folder, is one, with its name and kind in the head. So a Library that gets its first Worker in the head is one Application, not two things.

A group's id is its short name, or the Package's folder if it is alone, or that it is the shared packages or the root. Whether it is an Application or a Library is not in it. So Fugue keeps its id, and with it its place, when a crate is added to it, and Arpeggio when it gets a Worker.

At `bafd109`, `58111b8` and `c9588bc` of Polyphony, with 32, 33 and 34 Packages, a throwaway script by this rule gives the cubes of D-123: ten Applications, two Libraries, the shared packages and the root.

*Why:* A list of names would have to be changed in Orrery for each new Worker or crate in Polyphony, and a Package that nobody had listed yet would be in the wrong cube without a word. Orrery never writes into the Repository, and has no settings a person can edit yet (D-48), so there is nowhere else to keep one. The rule leans on Polyphony's conventions, as D-08 allows. For a Repository with others, one cube for each Package is better than one cube for all.

**What it doesn't do.** A shared crate whose name ends in `-core` or `-wasm` would be a Library of its own. None in Polyphony does.

*Way back:* The rule is one function of the Core. When settings come, a list can go before it. If the rule changes, a group with a new id gets a new place and the others keep theirs.
