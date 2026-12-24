# Open questions

Sixteen things are not decided. Only question 17 is needed for slice 1a, and it is yours at hand-over. Questions 1 to 4 were closed on Dec 23, 2026 as D-27 to D-30. The others keep their numbers.

| No. | Question | Who decides | Needed before |
| --- | --- | --- | --- |
| 5 | Open pull requests. Fetching one needs the network and, for a private repository, a credential. Slice 1a handles merged pull requests and any two local Commits. | You, because it touches credentials | Milestone 1b |
| 6 | How to group Packages into Applications and Libraries under the names you use. Counterpoint is two crates and a package, and slice 1a draws them as three Blocks among 33. Proposed: the 12 named in Polyphony’s Glossary, one group of shared Packages, and the root. | The Orchestrator proposes, you confirm | Milestone Zoom 1 |
| 7 | Renamed and moved Functions. Slice 1a shows them as one removed and one added. | The Orchestrator | Milestone 1b |
| 8 | Where the rules for crossing from TypeScript into Rust and across a Worker binding live: built in, or in the per-Repository settings. | The Orchestrator | Milestone 1b |
| 9 | Handing the app to anyone else. A signed macOS build needs a paid Apple developer account. Running from source needs nothing. | You, because it costs money | Only if the app is distributed |
| 10 | Whether a pinned analyser, which is not part of the opened Repository, may be started as a process. The gate bans starting any process today. | The Orchestrator, with a two-round security review | Milestone 1b |
| 11 | Where path files live, and links written down by hand, given that Orrery never writes into the opened Repository. | The Orchestrator proposes, you confirm | Milestone Zoom 2 |
| 12 | How code from a Repository is run safely: the sandbox, and how both Commits are built without trusting their build scripts. | You, after the Orchestrator sets out the options | Milestone 3 |
| 13 | How deep Reach goes, and what counts as a Guard in Polyphony. | The Orchestrator proposes, you confirm | Milestone 1b |
| 14 | Who writes the first path file, and who keeps a path file current when the code moves. | The Orchestrator | Milestone 2 |
| 15 | What Run and Stand-in mean exactly, and how a Function’s types become an editable form. | The Orchestrator | Milestone 3 |
| 16 | Which stand-ins come first. | The Orchestrator proposes, you confirm | Milestone 3 |
| 17 | Which GitHub account the agents use on orrery. I could not see how Polyphony’s is set up. | You | The first pull request |
| 18 | What counts as a way into an Application, so that Entry points are found by rule. | The Orchestrator proposes, you confirm | Milestone Zoom 2 |
| 19 | How the map finds what keeps running, such as a daemon or a thread, so that the Entry point that starts it can be marked. | The Orchestrator | Milestone Zoom 2 |
| 20 | When a Function that only passes a call on is thin enough to be folded away, with a count of what was folded. | The Orchestrator | Milestone Zoom 2 |

“You” is Stephen. An answered question becomes a numbered decision and is marked closed here with that number. A chunk that waits on an open question gets no stories yet.
