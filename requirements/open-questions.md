# Open questions

Sixteen things are not decided. Only question 17 is needed for slice 1a, and it is yours at hand-over. Questions 1 to 4 were closed on Dec 23, 2026 as D-27 to D-30, and question 6 on Dec 26, 2026 as D-123. The others keep their numbers.

| No. | Question | Who decides | Needed before |
| --- | --- | --- | --- |
| 5 | Open pull requests. Fetching one needs the network and, for a private repository, a credential. Slice 1a handles merged pull requests and any two local Commits. | You, because it touches credentials | Milestone 1b |
| 7 | Renamed and moved Functions. Slice 1a shows them as one removed and one added. | The Orchestrator | Milestone 1b |
| 8 | Where the rules for crossing from TypeScript into Rust and across a Worker binding live: built in, or in the per-Repository settings. | The Orchestrator | Milestone 1b |
| 9 | Handing the app to anyone else. A signed macOS build needs a paid Apple developer account. Running from source needs nothing. | You, because it costs money | Only if the app is distributed |
| 10 | Whether a pinned analyser, which is not part of the opened Repository, may be started as a process. The gate bans starting any process today. The Indexer's parser needs a process of its own before Orrery opens Pull requests from people Stephen doesn't know, because a short crafted File can end the app (FU-0029). | The Orchestrator, with a two-round security review | Milestone 1b, or the first Pull request from someone Stephen doesn't know |
| 11 | Where path files and links written down by hand live, given that Orrery never writes into the opened Repository. | The Orchestrator proposes, you confirm | Milestone Zoom 2 |
| 12 | How code from a Repository is run safely: the sandbox, and how both Commits are built without trusting their build scripts. | You, after the Orchestrator sets out the options | Milestone 3 |
| 13 | How deep Reach goes, and what counts as a Guard in Polyphony. | The Orchestrator proposes, you confirm | Milestone 1b |
| 14 | Who writes the first path file, and who keeps a path file current when the code moves. | The Orchestrator | Milestone 2 |
| 15 | What Run and Stand-in mean exactly, and how a Function’s types become an editable form. | The Orchestrator | Milestone 3 |
| 16 | Which stand-ins come first. | The Orchestrator proposes, you confirm | Milestone 3 |
| 17 | Which GitHub account the agents use on orrery. I could not see how Polyphony’s is set up. | You | The first pull request |
| 18 | What counts as a way into an Application, so that Entry points are found by rule. | The Orchestrator proposes, you confirm | Milestone Zoom 2 |
| 19 | How the map finds what keeps running, such as a daemon or a thread, so that the Entry point that starts it can be marked. | The Orchestrator | Milestone Zoom 2 |
| 20 | When a Function that only passes a call on is thin enough to be folded away, with a count of what was folded. | The Orchestrator | Milestone Zoom 2 |
| 21 | Where Entry points stand now that Files are a level (D-136): a mark on the Function that a request or a timer enters by, or a level of their own. The Orchestrator leans to the mark, since then no File moves. | The Orchestrator proposes, you confirm | Milestone Zoom 2 |

“You” is Stephen. An answered question becomes a numbered decision and is marked closed here with that number. A chunk that waits on an open question gets no stories yet.
