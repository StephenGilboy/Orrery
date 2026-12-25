### D-87 How the Packages of a Commit are read [ENGINEERING 2026-12-25]

**Workspace files.** Every `Cargo.toml` with a `[workspace]` table and every `pnpm-workspace.yaml` is one, wherever it lies in the Repository. So every `Cargo.toml` is parsed, and one that can't be is a problem even if nobody lists it, since it may have been a workspace file. A `package.json` is read only for a member of a pnpm workspace. A mistake anywhere in a workspace file loses all of its members, with one problem.

**Members.** A pattern is a plain path or `dir/*` (D-46), from the workspace file's folder. Segments that are `.` and a slash at the end don't matter, and `*` alone is every folder beside the workspace file. One that is absolute or has a `..` in it matches nothing, also if it would lead back in. One with any of `* ? [ ] { } ( ) ! | \` elsewhere is not understood. A workspace file never makes a Package of its own folder. Another workspace's file can: a crate may hold a `pnpm-workspace.yaml` with nothing but settings, and would otherwise vanish from the map without a word. This amends D-46.

**Both workspaces.** Cargo names a folder only if it holds a `Cargo.toml`. Such a folder is a crate, or nothing if its `Cargo.toml` can't be read or has no name. One without it is an npm package if pnpm lists it.

**Problems.** There is one for each manifest and reason, with a count and, for patterns, the first of them, escaped and cut to 100 characters. No text of a parser's error is passed on. A name over 1,000 bytes is a problem, as for Functions (D-77).

**Parsers.** TOML is read with `toml`, into its own table and not through `serde`, on a thread with a stack of 32 MB. The crate allows 80 parts in a key and 80 values inside one another, which together make a table 6,640 levels deep, and letting go of it takes a call for each level. In a debug build on Linux that took over 5 MB and at most 6 MB. The two limits are constants of version 1.2.3, and its feature `unbounded` lifts them: measure again before a new version, and never turn that on. YAML is read with `saphyr-parser`, event by event. It has no limit on lists inside lists, and its `load` calls itself for each one, so `load` is not used.

**What is not done.** Cargo also makes a member of every path dependency inside the workspace's folder; only what a list names counts here. pnpm passes over `node_modules` and folders that start with a dot; this doesn't. One manifest of 2 MB can take over a second and over 1.1 GB for a moment, the most found so far and no bound (FU-0047).

A pattern is compared with the folders as it is written, without its workspace's path in front. That path can be as long as a listing allows (D-67), and a file of 2 MB holds 280,000 patterns: with the path kept for each, a clone of 372 KB took over 11 GB. Now 2 MB of patterns take 0.3 s and under 100 MB, whatever the path.

*Why:* D-24 and D-46 say what a Package is, and left open how a list is spelt and what a broken file does. `serde_yaml` is given up by its author and `serde_yml` has an advisory. One list out of a small file needs only events.

*Way back:* Each of these is one function or one constant in `index::packages`. Patterns can be added as real Repositories need them (D-46).
