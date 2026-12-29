# Glossary

One name per concept, used by you, the stories and the code. Capitalised words in the plan, the stories and the code mean exactly this. In this file “you” is Stephen. A story that adds a concept adds its word here in the same pull request.

Use the word most engineers already know for a thing. Make one up only when nothing accepted fits (D-65).

A pull request in lower case is one of Orrery’s own on GitHub. A Pull request is the thing the app opens.

| Term | Meaning |
| --- | --- |
| Repository | A local git checkout the app is pointed at. The app reads it and never writes to it. |
| Commit | One commit in the Repository, named by its id. |
| Snapshot | Everything the app knows about one Commit: its Packages, Files and Functions. |
| System | One software system as a whole: everything a team builds and runs under one name. In slice 1a it is everything the Repository builds. Later its code may come from several Repositories. In Polyphony: all of it. |
| Package | One member of a Cargo or pnpm workspace, but not the workspace's own folder, unless another workspace lists it (D-46, D-87). In Polyphony: each crate, npm package and Worker. The Repository root is drawn as a Package too, and holds whatever no member contains. Older documents say System or Part for this (D-65). |
| Application | One or more Packages that make up one named thing that runs. In Polyphony: Cadence, which is one Package, and Fugue, which is four. Which Packages belong together goes by their names and folders (D-124). Libraries and the Repository root stand at the same level, and so does one cube with the packages that several share (D-123). From Zoom 1 (D-80). |
| Library | One or more Packages that others use and that don't run by themselves. In Polyphony: Counterpoint, which is three. It has no Entry point, so nothing stands in for one. From Zoom 1 (D-80). |
| Entry point | One way into an Application, and what runs from there, such as a web request or a timer. From Zoom 2 (D-80). |
| Directory | A folder inside a Package, such as `src/domain`. |
| File | One source file. |
| Function | A named function or method, with its doc comment, signature and body. |
| Type | The shape of what goes into a Function or comes out of it. Zoom 1 shows it, and in Zoom 2 it opens into its fields (D-80). |
| Level | How far into the code the map shows. In Zoom 1: System, Application, File or Function (D-136). Zoom 2 adds Type, and Entry points (D-80, open question 21). |
| Symbol | The 3D flowchart shape of one step inside a Function, such as a diamond that decides or a funnel that filters. A step inside a Function is not a Step of a Walkthrough. From Zoom 1 (D-80). |
| Way | One of the answers that a diamond can give, such as `yes`, `no` or a pattern, with the steps that then run. One that ends by leaving says what it leaves, such as the call or a round of a loop. From Zoom 1 (D-119, D-184). |
| Block | What stands on a Floor of the map and opens: a group of Packages, a File or a Function (D-80, D-136). |
| Slot | The numbered place on the System's Floor that an Application, a Library or another cube there keeps from one Pull request to the next (D-137). |
| View | One place shown on the map by the Narrator: where, before or after, what is lit up, and a sentence or two. Always labelled as generated. From the milestone of the Tours (D-139, D-189). |
| Tour | A list of Views that you go through with Next and Back. A Tour shows where things are, and a Walkthrough is your own way through the Steps. From the milestone of the Tours (D-139, D-189). |
| Weight | A measure shown as height: the lines of code of a group of Packages, or the lines of a Function. |
| World | The whole System with everything in its place, as the map shows it and the Core hands it to the interface to draw: the groups of Packages, their Files and their Functions, each on the Floor of what it is in. The Core makes it once for a Pull request, from both Commits. From Zoom 1 (D-137, D-140). |
| Touched | Of a Package: one of its Files changed, left it for another Package, or only one of the two Commits has it. What a Pull request touched is shown as a list, by folder, Package, File and Function (D-181, D-187). |
| Floor | What you stand on when you have gone into something on the map: a rectangle of 100 by 60 in units of its own, with what is inside standing on it. From Zoom 1 (D-122, D-137). |
| Band | A part of the Floor of a diamond, for one of its ways: the answer at its left end, then the steps on that way. The steps of its condition have one before the others. From Zoom 1 (D-122, D-161). |
| Pull request | Two Commits, a base and a head, plus the message that came with the head. |
| Diff | The Files and Hunks that differ between base and head. |
| Hunk | One run of removed and added lines in one File. |
| Diff line | One line of a File as the diff shows it: added, removed, or context, which is any other line it shows. |
| Kind | What a File is for: code, tests or paper trail. |
| Function change | What happened to one Function: added, removed, signature, body or doc only. |
| Origin | The Function of the base that at least half of a new Function’s lines came from, with whether it was moved from there or is a copy (D-183, D-192). |
| Reach | The Functions, Files and Packages a change affects without changing their code. Slice 1b. |
| Step | One stop in a Pull request walkthrough: a set of Hunks read together. |
| Reading order | The fixed order of Steps. In slice 1a: what changed, the proof, the paper trail. Slice 1b adds what it reaches, after what changed. |
| Walkthrough | A session that moves through the Steps of one Pull request. Later, through the Stops of one Path. |
| Marker | Where you are in a Walkthrough, shown on the map and in the step list. |
| Understood | Your mark that a Step is understood. Only you set it. |
| Narration | The plain-language explanation of a Step. Always labelled as generated. |
| Annotation | A few lines of a File of a Step with a sentence or two on what they do. A Narration can have up to 8, shown at its lines, which you go through with Next and Back (D-153). |
| Function explanation | What the Narrator says of the steps of one Function: a line for each of some steps, what some values are, which code a step calls and how a call gets here. Always labelled as generated (D-185, D-201). |
| Lines | One or more lines of a File that follow each other, on one side, the base or the head. An Annotation and a Question are about some (D-153). |
| Question | What you ask Claude about some lines of a Step, with Claude's answer, if there is one. It keeps the Annotations at those lines, and can be a reply to an answer. Only you write it (D-155). |
| Narrator | Whatever writes Narration. In version one, the Claude app. |
| Path | The route of one request through the code, as an ordered list of Stops. Later slice. |
| Stop | One Function on a Path. |
| Score | The strip that shows a Path left to right, one staff per Package. |
| Boundary | Where one Package hands over to another. Slice 1b. |
| Guard | The scope, key or check a crossing of a Boundary must pass. Slice 1b. |
| Indexer | The part that turns a File’s bytes into Functions. |
| Core | The pure crate that holds every rule. |

Reserved for later slices and not used yet: Run, Stand-in.
