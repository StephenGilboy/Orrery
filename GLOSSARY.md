# Glossary

One name per concept, used by you, the stories and the code. Capitalised words in the plan, the stories and the code mean exactly this. In this file “you” is Stephen. A story that adds a concept adds its word here in the same pull request.

A pull request in lower case is one of Orrery’s own on GitHub. A Pull request is the thing the app opens.

| Term | Meaning |
| --- | --- |
| Repository | A local git checkout the app is pointed at. The app reads it and never writes to it. |
| Commit | One commit in the Repository, named by its id. |
| Snapshot | Everything the app knows about one Commit: its Parts, Files and Functions. |
| System | Everything the Repository builds, taken as one whole. In Polyphony: all of it. Decisions up to D-60, `requirements/` and the plan say System for what is now a Part (D-62). |
| Part | One buildable piece: a member of a Cargo or pnpm workspace. The Repository root is a Part too, and holds whatever no member contains. In Polyphony: each crate, package and Worker, and the root. |
| Module | A directory inside a Part, such as `src/domain`. |
| File | One source file. |
| Function | A named function or method, with its doc comment, signature and body. |
| Level | Part, Module, File or Function. |
| Strata | The map: Plates stacked one above another. Slice 1a draws three: Parts, Files and Functions. |
| Plate | One Level drawn as a flat sheet that holds Blocks. |
| Block | One Part, File or Function on a Plate. Its height is its Weight. |
| Weight | A measure shown as height or tint. In slice 1a: lines of code. |
| Scene | The finished list of Plates and Blocks, with positions and, for each Block, the one it belongs to if any, that the Core hands the interface to draw. |
| Pull request | Two Commits, a base and a head, plus the message that came with the head. |
| Change set | The Files and Hunks that differ between base and head. |
| Hunk | One run of removed and added lines in one File. |
| Kind | What a File is for: code, tests or paper trail. |
| Function change | What happened to one Function: added, removed, signature, body or doc only. |
| Reach | The Functions, Files and Parts a change affects without changing their code. Slice 1b. |
| Step | One stop in a Pull request walkthrough: a set of Hunks read together. |
| Reading order | The fixed order of Steps. In slice 1a: what changed, the proof, the paper trail. Slice 1b adds what it reaches, after what changed. |
| Walkthrough | A session that moves through the Steps of one Pull request. Later, through the Stops of one Path. |
| Marker | Where you are in a Walkthrough, shown on the map and in the step list. |
| Understood | Your mark that a Step is understood. Only you set it. |
| Narration | The plain-language explanation of a Step. Always labelled as generated. |
| Narrator | Whatever writes Narration. In version one, the Claude app. |
| Path | The route of one request through the code, as an ordered list of Stops. Later slice. |
| Stop | One Function on a Path. |
| Score | The strip that shows a Path left to right, one staff per Part. |
| Boundary | Where one Part hands over to another. Slice 1b. |
| Guard | The scope, key or check a crossing of a Boundary must pass. Slice 1b. |
| Indexer | The part that turns a File’s bytes into Functions. |
| Core | The pure crate that holds every rule. |

Reserved for later slices and not used yet: Run, Stand-in, Town.
