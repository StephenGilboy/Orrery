# Product

In this file “you” is Stephen, the owner. The text is taken from his brief and his two follow-ups, and changes only with his OK.

**What it is.** Orrery is a way to see a codebase the way you used to hold one in your head: one 3D map you zoom through without a break, from the whole system to an application, a file, a function and a type, with the flow of data visible, so you can tell where things meet, where concerns separate and where the bottlenecks are. An agent walks you along one path at a time. You can stop anywhere and ask why.

**Why.** Agents now write most of the code. Diffs and text editors were built for writing and line-by-line change. The human job has become understanding, and nothing you use is built for that.

**Who it is for.** You, on your own machine, looking at code you own that agents built. Polyphony is the first subject: if the tool helps you understand Polyphony, it works.

**The first job it does.** Walk a pull request: see the diff, see it on the map, and be helped through it until you understand it.

**The form it takes.** A desktop app in Rust, written from scratch, carrying none of the weight of an existing editor.

**What it is not.** It does not write or edit code. It does not approve or merge pull requests. It never runs the code it is looking at while indexing. It is not a hosted service.

**Done, for slice 1a.** You open Polyphony at pull request #565. The app shows 10 files sorted into 1 of code, 5 of tests and 4 of paper trail. The eight functions it touches are marked on the map. Two are in the code file: one changed in its body, the other only in its doc comment. The other six are tests: one edited, three added and two removed, where a renamed test counts as one removed and one added. You walk three steps with the diff beside the map while Claude explains each one, and you mark each step understood.

## Milestones and their gates

Eight milestones, in this order. Each ends at a gate you can check yourself, and the next one is planned and challenged only after that gate passes. There are no dates. The chunks each one is cut into are in the epic files, `development/backlog/epics/`.

| Milestone | Outcome | Gate |
| --- | --- | --- |
| 1a. Show the change | Open a pull request, see it on the map and walk it Step by Step with Narration. | You walk a pull request that you don't know yet, #259, in the app, close it, and say from memory what changed and what it touches, which is the code that depends on it (HUMAN-04). It helped if you can still picture what changed. What it touches is told and not drawn in 1a, so that half is judged at the gate of 1b. The first walk, of #565 on Dec 26, 2026, didn't pass, so the explanations were changed (D-126). The one of #259 passed on Dec 27, 2026, though nobody checked that the app was closed. |
| Zoom 1. Into a function | A review leads from a list of what the Pull request touched to the map of one Function, with the steps inside it before and after the change. You follow a value through it, one press at a time (D-80, D-189). | On a Pull request that you don't know, you open a changed Function from the list and follow a value that goes into it. You see where it is used, where a call can end early, and what changed. Every step drawn is in the code and none is missing, checked by hand. Then you close the app and say from memory what changed. |
| 1b. Show what it reaches | A change shows the code that depends on it, across languages and Workers. D-12 already says a resolving Indexer is added beside the tree-sitter one. | For #565, every caller the map shows for `claims_for_routed` is real, checked by hand against the code, and none is missing. Then you walk #565 again, close the app, and can still picture what it touches. |
| Tours. Claude shows you around | One zoom from the System to an Application, a File and a Function, and Claude can move that map and leave a tour (D-136, D-189). | On #565 you go from Polyphony into `claims_for_routed` and back without losing your place. Then you walk another Pull request with a tour that Claude wrote, close the app, and say from memory what changed. |
| Zoom 2. All five levels | Entry points, links between Applications, and types that open into their fields (D-80). | You go from Polyphony to `ScopeClaims` through Cadence and back. Every link leads to the right Function, checked by hand. |
| 2. Score strip on a real path | One request is drawn as a strip under the map, from a path file checked against the index (D-04). | The 14-Stop path of `tools/call tonic.projects` plays on the strip and on the map. |
| 3. Before and after | One pure Function is run at both Commits and the values are compared. This is the first milestone that runs code from a Repository, and nothing built before it may. | `claims_for_routed` runs at both Commits of #565, and the app shows that the Scopes in the claims differ. The expected difference is known from reading the code and has not been run: before #565 the claims carried every Scope the token holds of the Motif, and after it only the Scope the Tool requires. |
| 4. Request walkthrough | Walk one request across Applications. | You walk one request Stop by Stop with Narration. |
