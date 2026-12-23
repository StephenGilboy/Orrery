# Orrery: project plan

> This is the plan as Stephen approved it on Dec 23, 2026, kept whole and not updated. Where a later decision, the State section of `development/orchestrator.md` or a story's approved plan differs, that is what holds. One thing has changed already: Orrery is not tracked on Lantern's board (D-36).

Dec 23, 2026 · @Friend

## Where this stands

Orrery is planned and nothing is built. Stephen approved this plan on Dec 23, 2026. It goes to the Orchestrator, which builds it the way Polyphony was built.

In this document “you” is Stephen, the owner. “I” is the planning session that wrote it. “The Orchestrator” is the coordinating session that takes it from here.

The first thing built is the pull request walkthrough. You open a pull request from a local checkout, see it sorted into code, tests and paper trail, see what changed on the Strata map, and walk it in reading order with the diff beside the map while Claude narrates. It is proved on Polyphony pull request #565.

That is slice 1a: 28 stories, drafted below and cut once after a fresh review. It ends when you walk #565 in the app. Four later milestones are cut into chunks, not stories. The Orchestrator breaks each one down when the milestone before it has passed its gate, by the rules in “How to break the work down”.

Three things differ from the Phase 1 board:

- The interface is in Rust too, drawn with egui and wgpu, not in a web view (D-28). A spike proves it first, and the way back replaces one crate.
- The reading order of a pull request is set by rule, not generated. Claude narrates each step. It does not decide which hunks belong to it.
- The top Plate shows Polyphony’s 32 buildable parts and the root, not the seven named systems drawn on the board. Grouping them under your names is open question 6.

Nothing in this plan costs money.

## What you still owe

Four things, in order. Each says what to do, why it is yours, how long it takes and what done looks like.

- [ ] **1. Create the repository.** About 2 minutes.

  On GitHub, under your personal account, where Polyphony is: a new repository named `orrery`, public, with “Add a README” ticked so that `main` exists. Add no licence file. The first pull request adds PolyForm Noncommercial 1.0.0, as on Polyphony (D-29).

  Why you: creating a repository is an action in your account, so no agent has done it. Done when `StephenGilboy/orrery` exists.
- [ ] **2. Give it the settings Polyphony runs with.** About 3 minutes.

  In the repository’s settings: allow squash merging only, set the default commit message to the pull request’s title and description, and do not let GitHub Actions approve pull requests.

  Later, once the gate runs in CI (PLAT-0001), the Orchestrator asks you to add the rule on `main` that requires a pull request and a green check (HUMAN-05). Added earlier, it would block the first merges.
- [ ] **3. Hand this document to the coordinator project.** About 5 minutes.

  Give it this document, and give its agents access to the `orrery` repository the same way Polyphony’s agents reach Polyphony. I could not see which GitHub account they use, so that step is yours (open question 17). Then send the opening message below. Done when the first pull request is open. It waits for you, because it adds `requirements/`.
- [ ] **4. Do the short tasks during the build.** HUMAN-02 to HUMAN-05, listed under “Your tasks”.

  The Orchestrator brings each one to you with exact steps. The longest is HUMAN-04, about 20 minutes: you walk pull request #565 in the app and say whether it helped. That decides whether slice 1a worked.

### The opening message for the Orchestrator

```text
You are the Orchestrator for Orrery. The attached document, "Orrery: project plan", is the plan Stephen approved on Dec 23, 2026. The repository is StephenGilboy/orrery: public, and empty apart from a README.

Read the whole plan before you do anything. Then, in order:

1. Open the first pull request with the files listed under "What the first pull request holds". Copy the working files from StephenGilboy/polyphony and adapt them, as that section says. This pull request adds requirements/, so it waits for Stephen.
2. Write the 28 slice 1a stories as story files from the drafts in the plan. Check each against the ready test in "How to break the work down" and split any that fail.
3. Have a fresh reviewer challenge the story files. The drafts were revised after one review and have not been challenged since. Fix what it finds.
4. Start PLAT-0001, alone. Once it has merged, keep to two builders at a time. Until PLAT-0004 merges, follow "Before the merge script exists".

Decide engineering details yourself and record each as a numbered decision under development/decisions/, with its reason and its way back. Bring Stephen only what the plan says is his. If you have Lantern's tools, add Orrery to its board; if not, ask Stephen to. Rewrite the State section of development/orchestrator.md at every pause, so a fresh session can carry on from the repository alone.
```

## The product, in your words

This is the text that becomes `requirements/product.md`. It is taken from your brief and your two follow-ups. Correct anything that is not what you meant.

**What it is.** Orrery is a way to see a codebase the way you used to hold one in your head: a 3D map of systems and functions, with the flow of data visible, so you can tell where things meet, where concerns separate and where the bottlenecks are. An agent walks you along one path at a time. You can stop anywhere and ask why.

**Why.** Agents now write most of the code. Diffs and text editors were built for writing and line-by-line change. The human job has become understanding, and nothing you use is built for that.

**Who it is for.** You, on your own machine, looking at code you own that agents built. Polyphony is the first subject: if the tool helps you understand Polyphony, it works.

**The first job it does.** Walk a pull request: see the diff, see it on the map, and be helped through it until you understand it.

**The form it takes.** A desktop app in Rust, written from scratch, carrying none of the weight of an existing editor.

**What it is not.** It does not write or edit code. It does not approve or merge pull requests. It never runs the code it is looking at while indexing. It is not a hosted service.

**Done, for slice 1a.** You open Polyphony at pull request #565. The app shows 10 files sorted into 1 of code, 5 of tests and 4 of paper trail. The two functions that changed are marked on the map: one changed in its body, the other only in its doc comment. You walk three steps with the diff beside the map while Claude explains each one, and you mark each step understood.

## Glossary

One name per concept, used by you, the stories and the code. Capitalised words in the rest of this plan mean exactly this.

| Term | Meaning |
| --- | --- |
| Repository | A local git checkout the app is pointed at. The app reads it and never writes to it. |
| Commit | One commit in the Repository, named by its id. |
| Snapshot | Everything the app knows about one Commit: its Systems, Files and Functions. |
| System | One buildable part: a member of a Cargo or pnpm workspace. The Repository root is a System too, and holds whatever no member contains. In Polyphony: each crate, package and Worker, and the root. |
| Module | A directory inside a System, such as `src/domain`. |
| File | One source file. |
| Function | A named function or method, with its doc comment, signature and body. |
| Level | System, Module, File or Function. |
| Strata | The map: Plates stacked one above another. Slice 1a draws three: Systems, Files and Functions. |
| Plate | One Level drawn as a flat sheet that holds Blocks. |
| Block | One System, File or Function on a Plate. Its height is its Weight. |
| Weight | A measure shown as height or tint. In slice 1a: lines of code. |
| Scene | The finished list of Plates and Blocks, with positions, that the Core hands the interface to draw. |
| Pull request | Two Commits, a base and a head, plus the message that came with the head. |
| Change set | The Files and Hunks that differ between base and head. |
| Hunk | One run of removed and added lines in one File. |
| Kind | What a File is for: code, tests or paper trail. |
| Function change | What happened to one Function: added, removed, signature, body or doc only. |
| Reach | The Functions, Files and Systems a change affects without changing their code. Slice 1b. |
| Step | One stop in a Pull request walkthrough: a set of Hunks read together. |
| Reading order | The fixed order of Steps. In slice 1a: what changed, the proof, the paper trail. Slice 1b adds what it reaches, after what changed. |
| Walkthrough | A session that moves through the Steps of one Pull request. Later, through the Stops of one Path. |
| Marker | Where you are in a Walkthrough, shown on the map and in the step list. |
| Understood | Your mark that a Step is understood. Only you set it. |
| Narration | The plain-language explanation of a Step. Always labelled as generated. |
| Narrator | Whatever writes Narration. In version one, the Claude app. |
| Path | The route of one request through the code, as an ordered list of Stops. Later slice. |
| Stop | One Function on a Path. |
| Score | The strip that shows a Path left to right, one staff per System. |
| Boundary | Where one System hands over to another. Slice 1b. |
| Guard | The scope, key or check a crossing of a Boundary must pass. Slice 1b. |
| Indexer | The part that turns a File’s bytes into Functions. |
| Core | The pure crate that holds every rule. |

Reserved for later slices and not used yet: Run, Stand-in, Town.

## Architecture

Seven crates. One of them, the Core, holds every rule and does no input or output. The other six read, store, draw and serve.

*Diagram: Every rule lives in the Core; six crates around it read, store, draw and serve (architecture · seven crates and four things outside them)*

+ Claude app · the Narrator
+ You · screen and keys
+ mcp · serves Claude
+ app · the window
+ service · use cases and queries
+ git · reads Commits
+ index · finds Functions
+ store · keeps the cache
+ Repository · read only
+ SQLite file · app data folder
+ core · Every rule: Kinds, Function changes, Steps, the Strata layout, Walkthrough state. No input or output.
+ Claude app → mcp
+ You → app
+ mcp → service
+ app → service
+ service → git
+ service → index
+ service → store
+ git → core
+ index → core
+ store → core
+ git → Repository
+ store → SQLite file

Arrows show who calls or reads whom. Dashed boxes sit outside the app. `service` also calls the Core directly, and every crate may use the Core’s types while the Core uses none of theirs.

### The crates

| Crate | Owns | Touches | May depend on |
| --- | --- | --- | --- |
| `core` | The change rules (Kinds, Function changes, Steps), the Strata layout, the Walkthrough state | Nothing | Nothing in the workspace |
| `git` | Reading a Repository: Commits, trees, blobs, the Change set between two Commits | The checkout, read only | `core` |
| `index` | The Indexers: Functions from Rust and TypeScript Files, Systems from manifests | Only the bytes it is handed | `core` |
| `store` | The cache of parsed Files, keyed by blob id. The Walkthrough event log and the slot table | Two SQLite files per Repository, in the app’s own data folder: a cache that can be rebuilt, and a state file that never is (D-32) | `core` |
| `service` | The use cases: open a Pull request, move the Marker, mark Understood, set Narration. Also the queries the interface and Claude read | Calls the three crates above | `core`, `git`, `index`, `store` |
| `app` | The window: Strata view, step list, diff pane, empty and error states | Screen, keyboard, pointer | `service` |
| `mcp` | The local server the Claude app starts | Stdio to Claude, a local socket to the app | `service` |

### Rules that hold everywhere

- The Core has no clock, no randomness and no file or network access. Times and ids are passed in.
- `app` and `mcp` contain no rule. They ask `service` and draw or relay the answer.
- Nothing in the workspace starts a process or runs anything from the opened Repository. A lint that bans `std::process::Command` is part of the gate.
- Nothing is written into the opened Repository.
- Unsafe code is forbidden. `unwrap`, `expect` and `panic` are denied by lint, as in Polyphony.
- Each command, and each stage of opening a Pull request, writes one structured log line with its duration. A diagnostics panel shows the last run.
- The build and the gate run in one pinned container image, locally and in CI. The app itself runs natively.

### What happens when a Pull request is opened

1. `service` asks `git` for the head Commit and its first parent, the base.
2. `git` returns the Change set: Files and Hunks. Nothing from the Repository is executed.
3. `service` asks for a Snapshot of each Commit. `store` already holds every File whose blob it has seen, so only changed Files reach an Indexer.
4. The Core sorts Files into Kinds, attaches each Hunk to a Function and builds the Steps. It refuses a result that leaves a Hunk out.
5. The Core lays out the Scene.
6. `app` draws the Scene, the step list and the diff. `mcp` serves the same answers to Claude.

### How Claude connects

The Claude app starts `mcp` as a local server over stdio, and `mcp` talks to the running app over a local socket. Claude reads the Pull request, the Steps and the source, then writes Narration back. The app stores Narration with the base and head ids and shows it as generated. Text from the Repository reaches Claude marked as content from the Repository, not as instructions.

A remote connector cannot do this job: those connect from Anthropic’s cloud, not from the device, so they cannot reach an app on a laptop ([Claude support](https://support.claude.com/en/articles/11175166-get-started-with-custom-connectors-using-remote-mcp)).

## Decisions so far

D-01 to D-09 and D-27 to D-31 are yours, taken on Dec 23, 2026. The rest are mine, made the same day: D-10 to D-26 while writing and challenging the plan, and D-32 to D-35 after the fresh review. Each of mine has a way back. In the repository your decisions become files under `requirements/decisions/` and mine under `development/decisions/` (D-33). A later change is a new decision that names the one it amends.

| No. | Decision | Why | Way back |
| --- | --- | --- | --- |
| D-01 | The map is Strata. Score is the path strip in a walkthrough. Town is decided later. | Your pick on the Phase 1 board. | Town can be added on the same data. |
| D-02 | A desktop app in Rust, written from scratch, with no existing editor underneath. | Your pick. | None needed. |
| D-03 | Indexing never executes code from the Repository. | Your pick. | Sandboxed execution is added only for running functions, later. |
| D-04 | A Path comes from a path file checked against the index. | Your pick. | Recording can be added as a cross-check. |
| D-05 | Timing comes from local replay, not production logs. | Your pick. | Log reading can be added with your say. |
| D-06 | Running starts with pure TypeScript and the Rust the WASM wrappers expose, then impure functions with stand-ins. | Your pick. | Not applicable. |
| D-07 | The Claude app is the Narrator. No metered model API. | Your pick. No new spend. | A model API can be added with a budget you approve. |
| D-08 | Version one assumes Polyphony’s conventions. | Your pick. | Generalise later, rule by rule. |
| D-09 | The first slice is the Pull request walkthrough. | Your pick. | Not applicable. |
| D-10 | One pure crate, the Core, holds every rule. Shells only sequence calls and move data. | The compiler and pure tests then guard the rules against careless agent code. | Not one to reverse. |
| D-11 | The interface draws a finished Scene. It computes no layout, order or classification. | Keeps rules out of the interface and makes the interface stack replaceable. | Not one to reverse. |
| D-12 | Slice 1a parses with tree-sitter only: Functions and their line ranges. No type checker, no call edges. | Executes nothing, is fast, and is enough to say what changed. | The Indexer sits behind a trait. Slice 1b adds a resolving indexer beside it. |
| D-13 | Parsed Files are cached by blob id in one SQLite file per Repository, outside the Repository. Amended by D-32: that file holds the cache only. | A File is parsed once ever. Base and head share every unchanged File. | Delete the file and it rebuilds. |
| D-14 | A Pull request is two local Commits. A merged one is a Commit and its first parent. No GitHub API. | Works offline, needs no credentials, and fits squash merges. | Open pull requests need a fetch (open question 5). |
| D-15 | Reading order is fixed by rule, and every Hunk belongs to exactly one Step. The Core refuses a Step list that leaves one out. | A guarantee the tool can keep. Generated grouping could not promise it. | Claude may later propose a regrouping for you to accept. |
| D-16 | Kind comes from the path: test directories and test file names are tests, Markdown files are paper trail, the rest is code. The rules sit in a per-Repository settings file kept in the app’s data folder. | Simple, visible and correct for all ten files of #565. | Edit the rules. |
| D-17 | A Function change is one of added, removed, signature, body or doc only. A doc comment directly above a Function belongs to it. A Hunk outside every Function belongs to its File. | Separates a real change from a reworded comment. In #565 that is one body change and one doc-only change. | Add finer kinds later. |
| D-18 | macOS on Apple Silicon first. Nothing platform-specific in the Core. | It is the machine the app will be used on. | Add targets in CI. |
| D-19 | The interface stack is all Rust unless you choose otherwise. Confirmed by D-28. | One language and one toolchain, and the Strata map is boxes, lines and labels. | D-11 keeps the switch to one crate. |
| D-20 | The local server speaks MCP over stdio and reaches the app through a local socket readable only by you. Narration is capped at 4,000 characters a Step. | Local servers are what the desktop app starts. A cap keeps a Step readable. | Change the cap. |
| D-21 | One gate script runs format, lints, tests and snapshot tests, locally and in CI. Merges go only through it. Dependencies are pinned to exact versions. | The same practice as Polyphony. | Not one to reverse. |
| D-22 | Tests use small Repositories built inside the test run. One separate, manually started check runs against a real Polyphony checkout (story PLAT-0003). | No network in tests, and one real proof that the built fixtures did not hide a gap. | Not applicable. |
| D-23 | No spend. No paid services. CI uses GitHub’s Linux runners with software rendering for snapshots. | Your rule. | Any cost comes to you first. |
| D-24 | A System is a member of a Cargo or pnpm workspace, plus the Repository root. A manifest outside every workspace is not a System. | Polyphony has 38 manifests and 32 real parts. The other six are workspace roots, templates and spikes. | Add patterns in the per-Repository settings. |
| D-25 | Slice 1a draws three Plates: every System, the Files of the Change set, and the Functions that changed. Each System keeps a numbered slot, stored per Repository, so it stays in the same place from one Pull request to the next. | It is what the Phase 1 board showed. A map you learn has to hold still. | Delete the slot table and positions are assigned again. |
| D-26 | Kind belongs to the File. A changed test function inside a code File stays in “What changed” and is flagged as a test. | One rule per File keeps the totals equal to git’s. #565 has no such case, so nothing real has tested the other choice. | Split by Hunk in slice 1b. |
| D-27 | The project is named Orrery. The repository is orrery. Crate and folder names do not carry the name. | Your pick. An orrery is a working model of a system you can see whole. | Cheap to change until the first release: the repository, the window title and the server name. |
| D-28 | The interface is all Rust: egui for the panels and wgpu for the map. Confirms D-19. The spike APP-0001 must still pass. If it fails, the choice comes back to you. | Your pick. Interface tests run inside cargo test with image snapshots, and agents can read the interface tree. | Tauri with a web view. D-11 keeps the switch to the app crate. |
| D-29 | The repository is on your personal GitHub account, public from the first commit, under PolyForm Noncommercial 1.0.0. | Your pick. The plan-first history is part of what the project shows. Same licence as Polyphony. | Yours alone: visibility and licence are repository settings. |
| D-30 | Orrery is built the way Polyphony is built: the Claude coordinator project is the Orchestrator, builders work in their own worktrees, one gate runs locally and in CI, and merges go through one script. The project goes on Lantern’s board once the repository exists. | Your pick. The process is already proven on Polyphony. | Any session can pick up from the State section. |
| D-31 | At most two builders at a time. Cheaper agents for documents and tooling. Routine waiting notices are not answered. All on your existing Claude plan. | Your pick. Usage is a budget, and one gate queue is the bottleneck. | Give a different number. |
| D-32 | Each Repository has two SQLite files in the app’s data folder. The cache can be deleted and rebuilt. The state file holds the Walkthrough events, the slot table and the settings. It is migrated, never rebuilt. Amends D-13. | A rebuilt cache must not erase what you marked Understood or where the Systems sit. | Merge the two files once migrations are proven. |
| D-33 | One series of decision numbers, two homes. Your decisions live under requirements/decisions/ and merge only with your OK. Engineering decisions the Orchestrator makes live under development/decisions/, merge like any story file and reach you as a list. | Otherwise every small engineering choice would wait for you. This differs from Polyphony, where every decision sits under requirements/. | Move them all under requirements/, as in Polyphony. |
| D-34 | Weight in slice 1a is lines. A System’s height is the total lines of its Rust and TypeScript Files divided by 250. A File’s is its lines divided by 10. A Function’s is its lines. Every height is held between 3 and 120. | One scale for all three Plates would leave nearly every File and Function flat. In Polyphony at #565 the median Rust or TypeScript File is 87 lines. | Change the three divisors. |
| D-35 | The git crate reads a Repository’s objects directly with gitoxide. It never runs git, and never a filter, hook, external diff or credential helper that the Repository names. | A checkout’s own configuration can name programs to run. Reading objects directly keeps D-03 true for git as well as for indexing. | Not one to reverse. |

## Open questions

Thirteen things are not decided. Only question 17 is needed for slice 1a, and it is yours at hand-over. Questions 1 to 4 were closed on Dec 23, 2026 as D-27 to D-30. The others keep their numbers.

| No. | Question | Who decides | Needed before |
| --- | --- | --- | --- |
| 5 | Open pull requests. Fetching one needs the network and, for a private repository, a credential. Slice 1a handles merged pull requests and any two local Commits. | You, because it touches credentials | Milestone 1b |
| 6 | How to group Systems under the names you use. Counterpoint is two crates and a package, and slice 1a draws them as three Blocks among 32. | The Orchestrator proposes, you confirm | Milestone 1b |
| 7 | Renamed and moved Functions. Slice 1a shows them as one removed and one added. | The Orchestrator | Milestone 1b |
| 8 | Where the rules for crossing from TypeScript into Rust and across a Worker binding live: built in, or in the per-Repository settings. | The Orchestrator | Milestone 1b |
| 9 | Handing the app to anyone else. A signed macOS build needs a paid Apple developer account. Running from source needs nothing. | You, because it costs money | Only if the app is distributed |
| 10 | Whether a pinned analyser, which is not part of the opened Repository, may be started as a process. The gate bans starting any process today. | The Orchestrator, with a two-round security review | Milestone 1b |
| 11 | Where path files live, given that Orrery never writes into the opened Repository. | The Orchestrator proposes, you confirm | Milestone 2 |
| 12 | How code from a Repository is run safely: the sandbox, and how both Commits are built without trusting their build scripts. | You, after the Orchestrator sets out the options | Milestone 3 |
| 13 | How deep Reach goes, and what counts as a Guard in Polyphony. | The Orchestrator proposes, you confirm | Milestone 1b |
| 14 | Who writes the first path file, and who keeps a path file current when the code moves. | The Orchestrator | Milestone 2 |
| 15 | What Run and Stand-in mean exactly, and how a Function’s types become an editable form. | The Orchestrator | Milestone 3 |
| 16 | Which stand-ins come first. | The Orchestrator proposes, you confirm | Milestone 3 |
| 17 | Which GitHub account the agents use on orrery. I could not see how Polyphony’s is set up. | You | The first pull request |

## How to break the work down

Work is cut in five levels: Polyphony’s four (epic, story, plan, pull request) with a milestone above them. The Orchestrator cuts from the top and stops when every story passes the ready test. Between a milestone and its stories this plan uses one working unit, the chunk: one outcome for one epic, which becomes one story or several. In this section a pull request in lower case is one of Orrery’s own on GitHub. The Glossary’s Pull request is the thing the app opens.

| Level | What it is | Right size when | Where it lives | Who writes it |
| --- | --- | --- | --- | --- |
| Milestone | A change you can check yourself | It ends at one gate that you perform | This plan, then `requirements/product.md` | You and the Orchestrator |
| Epic | Everything one crate owes the product. One epic per crate, plus PLAT for the workspace and tooling | Its stories need only other crates’ public types | `development/backlog/epics/<EPIC>.md` | The Orchestrator |
| Story | One outcome in one epic | It passes the ready test | `development/backlog/stories/<ID>-<slug>.md` | The Orchestrator, as a best guess |
| Plan | The builder’s own survey and steps for one story | A reviewer approves it before any code | `development/backlog/plans/<ID>.md` | The builder |
| Pull request | One reviewable change | Near 400 lines of code and tests. Past 1,000 it gets a closer look | GitHub | The builder |

A story’s Intent is the part that binds. Its paths, tasks and interface sketch are the best guess at the time, and the builder’s approved plan may change them. The story file follows Polyphony’s `development/backlog/STORY-TEMPLATE.md`, with three changes. `context` is the crate’s name, or Platform. `type` is one of domain (CORE), shell (GIT, IDX, STO, SVC, APP, MCP), platform, security or spike. Failure cases are written as acceptance lines. In the drafts below, “Touches” is `paths`, and “Proves” is `acceptance` and `security`.

### The epics

| Code | Crate | Owns |
| --- | --- | --- |
| PLAT | The workspace root | The manifest, lints, the gate, CI, the worktree and merge scripts, the real check |
| CORE | `crates/core` | Every rule: Kinds, Function changes, Steps, the Strata layout, Walkthrough state. Later: Reach, Path, Score, Run |
| GIT | `crates/git` | Reading a Repository |
| IDX | `crates/index` | The Indexers and Systems |
| STO | `crates/store` | The cache, the event log, the slot table |
| SVC | `crates/service` | The use cases and queries |
| APP | `crates/app` | The window |
| MCP | `crates/mcp` | The local server for the Narrator |

A story id is its epic’s code and a four-digit number, as in Polyphony: `CORE-0003`.

### The steps, for any milestone

1. Write the state of the world: what has merged, which decisions apply and what is still unknown. Check it against `main`, not against this plan.
2. List the outcomes the milestone’s gate needs, in Glossary words. Start from that milestone’s chunks under Milestones.
3. Give each outcome to the epic that owns it. A rule goes to CORE. Reading, storing, drawing and serving go to the crate that touches that resource. An outcome that needs two crates is one story in each and one SVC story that joins them.
4. Draft each as a story and apply the ready test. Split a story that fails, by the table below, and test each part again. Repeat until every story passes.
5. Turn each unknown into a spike story that ends in a decision, or into an open question that names who decides. Never leave one inside a story for the builder to guess.
6. Set `depends_on`, then waves. A wave is a reading order. What binds is that a story can start once everything it depends on has merged.
7. Have a fresh reviewer challenge the set. Each finding fixes a story or records a decision.
8. Show Stephen the milestone’s epics, its gate and anything that is his to decide. He does not review stories.

### The ready test

A story is ready when all eight hold:

1. Its Intent says the outcome and why, in two or three sentences of Glossary words.
2. One epic owns it, and `paths` lists what it may change.
3. It has at most eight acceptance lines, and each can become one test with an expected value.
4. Its failure cases are named: bad input, a missing thing, a damaged file, a refused call.
5. Every decision it rests on has a number. Nothing that Stephen or another story would see is left for the builder to invent.
6. Everything in `depends_on` is merged or in an earlier wave. Anything faked names the first real call that will prove it.
7. One builder can finish it in one session, in at most three pull requests.
8. If an outside program can reach it, or it runs code from a Repository, it has security lines and its `model_tier` is top. A security line reads: given an attacker’s position, when they try something, then it fails closed.

### How to split

| When a story | Split it |
| --- | --- |
| Changes two crates | One story per crate, then an SVC story that joins them |
| Mixes a rule with reading, storing or drawing | The CORE story first, the other crate’s story after |
| Has more than eight acceptance lines | By behaviour: the main path, the failures, what survives a restart |
| Parses two languages | One story for each |
| Hides an unknown | A spike that ends in a decision, then the story |
| Needs Stephen’s eyes, account or machine | A HUMAN task with exact steps and what done looks like |
| Would pass 1,000 lines | A chain of pull requests under one plan, or two stories |

The 1a drafts were cut by these rules once, after the review. Three are still doubtful, and the Orchestrator checks them first. PLAT-0002 and PLAT-0004 port scripts that are large in Polyphony. SVC-0003 has eight lines that cover eight different queries, and may read better as two stories.

### Who decides

- The Orchestrator decides engineering choices, product details that no gate depends on, how stories are cut and their order. Each is recorded as a numbered decision under `development/decisions/`, with its reason and its way back, and reaches Stephen in a list (D-33).
- Stephen decides the gates, anything under `requirements/`, money (D-23), credentials and accounts, the licence, taste in what he will look at, repository settings and anything that cannot be undone. A change to an owner path merges only with his OK: `requirements/`, `.github/`, `check.sh` and `development/scripts/`.
- An open question is closed by a decision before the stories that need it are drafted. A chunk that waits on an open question gets no stories yet.
- Stories go stale. Every builder checks its story against the decisions made since it was written, and a large story gets a fresh challenge just before it is built.

## Milestones

Five milestones, in the order below. Slice 1a and slice 1b are milestones 1a and 1b. Each ends at a gate you can check yourself, and the next one is planned and challenged only after that gate passes. There are no dates, because there is no measured pace for this stack yet.

*Diagram: Five milestones in order, each with the gate that ends it; only 1a is planned in stories (roadmap · five milestones and the gate that ends each)*

+ Five milestones in order; only 1a is planned in stories
+ MILESTONE · DONE WHEN
+ 1a
+ Show the change
+ Open a pull request, see it on Strata and walk it
+ Step by Step with Narration. 28 stories drafted.
+ You walk #565 and say whether it · helped you understand it (HUMAN-04).
+ 1b
+ Show what it reaches · Call edges, the WASM hop and Worker bindings, so a change shows what depends on it.
+ Every caller shown for a changed · Function is real, checked by hand.
+ 2
+ Score strip on a real path · One request drawn as a strip under the map, read from a path file.
+ The 14-stop tonic.projects path plays on the strip and on the map.
+ 3
+ Before and after · Run one pure Function at both Commits and compare the values. The first milestone that runs code.
+ claims\_for\_routed runs at both · Commits and the scopes are compared.
+ 4
+ Request walkthrough, and Town · Walk one request across Systems. Then decide whether the walkable Town is worth building.
+ You make the Town call with Strata and Score working in front of you.
+ 1a — 1b
+ 1b — 2
+ 2 — 3
+ 3 — 4

Only 1a has stories. The other four are cut into chunks, listed in the order they are needed. A chunk is one outcome for one epic and becomes one story or several. A row whose epic is “Decision” is settled by answering an open question and becomes no story. Each epic’s file carries its own chunks. Two decisions keep 1a from blocking the rest: the Indexer sits behind a trait (D-12), and the interface only draws a finished Scene (D-11).

### Milestone 1a: show the change

Gate: you walk pull request #565 in the app and say whether it helped you understand it (HUMAN-04). Its stories are under “Slice 1a: the stories”.

### Milestone 1b: show what it reaches

A change shows the code that depends on it, across languages and Workers. D-12 already says a resolving Indexer is added beside the tree-sitter one.

Gate: for #565, every caller the map shows for `claims_for_routed` is real, checked by hand against the code, and none is missing.

| Chunk | Epic | Outcome | Known | Decide first |
| --- | --- | --- | --- | --- |
| Call edges in Rust | IDX | For each Function, the Functions it calls, inside a crate and across crates | rust-analyzer can run with build scripts and procedural macros turned off. rustdoc’s JSON output is still unstable | Open question 10 |
| Call edges in TypeScript | IDX | The same for TypeScript | scip-typescript exists and needs Node | Open question 10, or resolving imports on top of tree-sitter |
| The hop from TypeScript into Rust | IDX | An edge from a TypeScript call to the Rust Function behind the WASM wrapper | `checkCall` and `check_call` are linked only by name through wasm-bindgen | Open question 8 |
| Worker bindings | IDX | An edge from a binding in a Worker’s `wrangler.jsonc` to the entrypoint it names | Bindings are plain configuration. In Cadence, `MOTIF_TONIC` names `TonicMotif` | Open question 8 |
| Edges in the cache | STO | Edges are cached, so a second open resolves nothing again | An edge can depend on more than one blob | The cache key for an edge. The Orchestrator decides |
| Reach, Boundary and Guard | CORE | From a Function change: its callers to a set depth, each Boundary crossed and the Guard on it | For #565, read by hand: `claims_for_call` and `check_call` end in `claims_for_routed` | Open question 13 |
| A fourth Step | CORE | “What it reaches”, after “What changed” | The Reading order already names it | Nothing |
| Reach in the Snapshot and the queries | SVC | The Snapshot carries edges, and a query returns what a Step reaches | SVC-0002 and SVC-0003 are the pattern | Nothing |
| Reach for the Narrator | MCP | The Narrator can read what a Step reaches | The six tools of slice 1a are the pattern | Whether it is a seventh tool or part of `step`. The Orchestrator decides |
| Reached Blocks and edges | APP | Reached Blocks are outlined, and edges are drawn between Plates | The Phase 1 pull request board shows the look | Nothing |
| Open pull requests | GIT | A pull request that is not merged yet can be opened | Needs the network, and a credential for a private repository | Open question 5 |
| Groups of Systems | CORE, then APP | Systems are grouped under your names | Slice 1a draws 32 Blocks and the root | Open question 6 |
| Renamed Functions | CORE | A renamed Function is shown as one change | Slice 1a shows a removal and an addition | Open question 7 |

### Milestone 2: Score strip on a real path

One request is drawn as a strip under the map, from a path file checked against the index (D-04).

Gate: the 14-Stop path of `tools/call tonic.projects` plays on the strip and on the map.

| Chunk | Epic | Outcome | Known | Decide first |
| --- | --- | --- | --- | --- |
| Where path files live | Decision | A written answer | Orrery never writes into the opened Repository | Open question 11 |
| The first path file | Decision | `tools/call tonic.projects` as 14 Stops, written down | Traced by hand in Phase 1 at Commit `e153e97`, from Cadence’s `fetch` to `recordUse` | Open question 14 |
| Path and Stop | CORE | A path file’s format, and a check that every Stop is a Function in the Snapshot | Two hops of a Polyphony request cannot be followed by reading code: the MCP SDK’s callback and the service binding. That is why a Path is written down and not derived | Open question 11 |
| Loading a path file | SVC | A path file is read, checked against the Snapshot, and its problems are reported | SVC-0002 is the pattern | Nothing |
| The Score layout | CORE | One staff per System, Stops left to right | The Phase 1 board, Direction A | Nothing |
| The Score strip | APP | The strip under the map, with the Marker in step on both | The Phase 1 pull request board shows it at a smaller scale | Nothing |

### Milestone 3: before and after

One pure Function is run at both Commits and the values are compared. This is the first milestone that runs code from a Repository, and nothing built before it may.

Gate: `claims_for_routed` runs at both Commits of #565, and the app shows that the Scopes in the claims differ. The expected difference is known from reading the code and has not been run: before #565 the claims carried every Scope the token holds of the Motif, and after it only the Scope the Tool requires.

| Chunk | Epic | Outcome | Known | Decide first |
| --- | --- | --- | --- | --- |
| How Repository code is run | Decision | A written way to run it that Stephen has approved | D-03 allows sandboxed running for this purpose only. The gate’s ban on starting processes has to be amended by a decision | Open question 12 |
| Building both Commits | Decision, then SVC | Runnable code for the base and the head | Running starts with pure TypeScript and the Rust the WASM wrappers expose (D-06). A build runs the Repository’s own scripts | Open question 12 |
| Run and Stand-in | CORE | Inputs, outputs and the comparison of two results | Both terms are reserved in the Glossary | Open question 15 |
| The runner | SVC | A Function is run with given inputs inside the approved sandbox | Its review is two rounds and security-minded | Open question 12 |
| The input editor | APP | Inputs can be edited, from the Function’s types | The Phase 1 run board shows the look | Open question 15 |
| Stand-ins for impure Functions | CORE, then SVC | A Function that reads a store or calls a binding runs against a stand-in | D-06 puts these after the pure ones | Open question 16 |
| Timing | SVC | A duration per Stop from local replay | D-05. Polyphony’s logs give one duration per request, not per Function | Nothing |

### Milestone 4: request walkthrough, and Town

Gate: you walk one request Stop by Stop with Narration, and then make the Town decision with Strata and Score working in front of you.

| Chunk | Epic | Outcome | Known | Decide first |
| --- | --- | --- | --- | --- |
| A Walkthrough over a Path | CORE | The Marker, Understood and Narration work on Stops as they do on Steps | The Glossary already defines a Walkthrough over both | Nothing |
| Commands and queries for a Path | SVC | The window and the Narrator can walk a Path | SVC-0003 is the pattern | Nothing |
| Tools for a Path | MCP | The Narrator can read a Path and narrate its Stops | The six tools of slice 1a are the pattern | Nothing |
| The walkthrough view | APP | The Phase 1 walkthrough board, working | That board | Nothing |
| Town | Decision | Stephen decides whether the walkable Town is built | Research on code cities warns that free movement in 3D disorients. My Phase 1 estimate for the map layer was 50 to 70 stories for Town against 20 to 30 for Strata | Stephen, with Strata and Score working |

## Slice 1a: the stories

Twenty-eight story drafts and five tasks for you. Each draft names its epic, its Intent, the files it may change and what must be proved. Every line under “Proves” is an acceptance line: it becomes at least one test with an expected value. A line that starts with “Given” is a security line. The Orchestrator turns each draft into a story file and applies the ready test to it.

The drafts have been cut once already, after the review recorded under “Review record”. A story can start once everything it depends on has merged. PLAT-0001 goes first, alone.

| Story | Intent | Depends on | Wave | Tier |
| --- | --- | --- | --- | --- |
| PLAT-0001 | Give every later story one workspace and one gate, so a rule is enforced the same way locally and in CI | Nothing | 0 | mid |
| PLAT-0002 | Port Polyphony’s worktree script and backlog lint, so story files are checked by a script | PLAT-0001 | 1 | mid |
| PLAT-0004 | Port Polyphony’s merge script, so merges are checked by a script and not by hand | PLAT-0002 | 2 | mid |
| APP-0001 | A spike. Prove that an all-Rust window can draw the map and a diff, and be tested with no display, before anything depends on that choice | PLAT-0001 | 1 | mid |
| CORE-0001 | Give every crate the same checked types and the Indexer trait, so stories built side by side agree on what they exchange | PLAT-0001 | 1 | mid |
| GIT-0001 | Read the Change set between two Commits without running anything, because every later step starts from it | CORE-0001 | 2 | mid |
| GIT-0002 | Treat a merged Commit as a Pull request with a base, a number, a title and message sections, so no GitHub call is needed | GIT-0001 | 3 | mid |
| GIT-0003 | Read a Commit’s tree and blobs and resolve a short id, because the Snapshot, the diff and the source view all read through it | CORE-0001 | 2 | mid |
| IDX-0001 | Find Functions and their doc, signature and body ranges in Rust Files, so a Hunk can be tied to a Function | CORE-0001 | 2 | mid |
| IDX-0003 | The same for TypeScript Files | CORE-0001 | 2 | mid |
| IDX-0002 | Find Systems from a Commit’s paths and manifests, so every File has a place on the map | CORE-0001 | 2 | mid |
| STO-0001 | Cache parsed Files by blob, so a File is parsed once and base and head share everything unchanged | CORE-0001 | 2 | mid |
| STO-0002 | Keep Walkthrough events and the slot table in a file that is never rebuilt, so what you marked is not lost | CORE-0004, CORE-0005 | 3 | mid |
| CORE-0002 | Sort Files into Kinds, so code, tests and paper trail are read apart | CORE-0001 | 2 | mid |
| CORE-0006 | Say what happened to each Function, so a real change is told apart from a reworded comment | CORE-0001 | 2 | mid |
| CORE-0003 | Build the Steps in Reading order with every Hunk in exactly one of them, which is the guarantee the walkthrough rests on | CORE-0002, CORE-0006 | 3 | mid |
| CORE-0004 | Keep Walkthrough state as a fold of events, so the Marker, Understood and Narration can be stored and replayed | CORE-0001 | 2 | mid |
| CORE-0005 | Lay out the Strata Scene so that a System stays in the same place from one Pull request to the next | CORE-0001 | 2 | mid |
| SVC-0002 | Build the Snapshot of a Commit by joining git, the Indexers and the cache, so only changed Files are parsed | GIT-0003, IDX-0001, IDX-0002, IDX-0003, STO-0001 | 3 | mid |
| SVC-0001 | Open a Pull request end to end behind one call | GIT-0002, SVC-0002, CORE-0003, CORE-0005, STO-0002 | 4 | mid |
| SVC-0003 | Give the window and the Narrator every command and query they need, so neither holds a rule | SVC-0001, CORE-0004 | 5 | mid |
| SVC-0004 | Listen on a local socket for exactly the six things the Narrator may do, so an outside program can do nothing else | SVC-0003 | 6 | top |
| MCP-0001 | Let the Claude app read the open Pull request and write Narration, through that socket | SVC-0004 | 7 | top |
| APP-0002 | Draw the Strata Scene so it can be used by keyboard and read through the accessibility tree | APP-0001, CORE-0005 | 3 | mid |
| APP-0003 | Show the step list, Narration and the diff beside the map, so a Step can be read and marked Understood | APP-0001, SVC-0003 | 6 | mid |
| APP-0004 | Cover opening a Repository and the empty and error states, so the app is usable without a terminal | APP-0002, APP-0003 | 7 | mid |
| APP-0005 | Wire the real service and the socket into the running app, and start it on your Mac with one command | APP-0004, SVC-0004 | 8 | mid |
| PLAT-0003 | Check the whole chain against real Polyphony at #565, to find what the built fixtures hid | SVC-0001 | 5 | mid |

Wave and tier are my best guess. Tier is the builder’s, after the table in Polyphony’s `AGENTS.md`: top for security work, mid for the rest. Reviewers of the CORE stories and of the two top stories are top tier.

### Your tasks

- HUMAN-01. Create the repository and give it its settings: items 1 and 2 under “What you still owe”. Done when the Orchestrator can open a pull request on it. About 5 minutes.
- HUMAN-02. Run the spike on your Mac, from APP-0001’s branch, before it merges. One command. It needs the Rust toolchain on the Mac, and the Orchestrator gives the command for that too. Done when the Orchestrator has the frame time it prints. About 2 minutes once the toolchain is there.
- HUMAN-03. Add the local server to the Claude app. After MCP-0001 and APP-0005. The exact steps are written when MCP-0001 merges, because they depend on what it builds. Done when Claude lists six tools. About 5 minutes.
- HUMAN-04. Walk pull request #565 in the app, on your own clone of Polyphony, and say whether it helped. After APP-0005, MCP-0001 and PLAT-0003. This is the gate of slice 1a. About 20 minutes.
- HUMAN-05. Add the rule on `main` that requires a pull request and a green check. After PLAT-0001 merges. About 2 minutes.

### PLAT-0001 Workspace, lints and the gate

Touches the workspace manifest, the seven crates, `check.sh`, the container image file and the CI workflow. Each crate is created with the empty modules these drafts name, so stories built side by side do not edit the same `lib.rs`: `core` has `model`, `change`, `steps`, `walk` and `map`; `index` has `functions/rust`, `functions/typescript` and `systems`; `store` has `cache` and `state`; `service` has `snapshot`, `open`, `api` and `socket`; `app` has `strata`, `panels`, `shell` and `wire`.

Proves:

- `check.sh` exits 0 on the new workspace, locally and in CI, inside one pinned container image. A test fails if the workflow and the script name different images.
- An `unwrap()`, `expect()` or `panic!` outside tests makes it exit non-zero. So does an `unsafe` block anywhere. Tests may use the first three, as in Polyphony.
- Any use of `std::process` or `tokio::process` makes it exit non-zero.
- A dependency whose version is not exact makes it exit non-zero (D-21).
- A test fails if `core` gains a normal dependency outside `serde` and `thiserror`. Its dev-dependencies may add `serde_json` and `proptest`.
- The CI workflow’s only build step is `check.sh`. A test reads the workflow file and fails if another is added.

### PLAT-0002 Worktree script and backlog lint

Touches `development/scripts/` and `development/backlog/readiness.md`. Ported from Polyphony’s `new-worktree.sh` and `backlog-lint.py`. The lint’s list of contexts becomes Orrery’s eight epics, and its checks against Polyphony’s own decisions are taken out. The lint is 991 lines in Polyphony, so the Orchestrator sizes this story from that script before it starts.

Proves:

- The worktree script creates the story’s branch and a worktree for it, and refuses an id that has no story file.
- The lint fails on a story with a missing field, a `depends_on` that names no story, a decision number that does not exist or an epic that is not one of the eight.
- It fails on a loop of dependencies and names the stories in it.
- It regenerates the readiness table between its markers and changes nothing else in that file.

### PLAT-0004 The merge script

Touches `development/scripts/`. Ported from Polyphony’s `review-and-merge.sh` and the rules it calls under `development/scripts/lib/`. Left out: stacked pull requests, the number ledger, the merge lane and everything that serves deploys. The reviewer counted about 3,700 lines in Polyphony’s set before tests, so this is a chain of pull requests under one plan, and the Orchestrator may cut it again. What applies until it merges is under “Before the merge script exists”.

Proves:

- It refuses a pull request that changes a file outside its story’s `paths`, and names the file. `Cargo.lock` and the workspace `Cargo.toml` are allowed when a crate manifest inside the paths changed.
- It refuses a pull request whose check is red or missing.
- It refuses a pull request whose notes hold no APPROVE verdict for the commit under review. Reviews are recorded there, as in Polyphony, not as GitHub approvals.
- It never merges a pull request that changes an owner path: `requirements/`, `.github/`, `check.sh` or `development/scripts/`. Those wait for Stephen.
- With `--dry-run` it prints the squash message and every problem, and writes nothing.
- The squash message is built from the merge-message template, and an empty required section is a refusal.
- The tests use a Repository built inside the test and GitHub answers written by hand, marked provisional. The first real call is the merge of the next story’s pull request.

### APP-0001 Spike: prove the interface stack

Throwaway code under `spikes/ui/`, with its own manifest. Its last pull request records the decision and deletes the spike.

Proves:

- A window draws 300 Blocks on three Plates with 60 labels, and beside it a 200-line diff with added and removed lines.
- `cargo test` renders that window with no display attached and matches a stored image on the CI Linux runner.
- A test finds the “Next step” button through the accessibility tree and activates it.
- The spike prints the 95th-percentile frame time over 600 frames. Run from the story’s branch on your Mac, it is under 16 ms (HUMAN-02).
- A one-page note records cold and warm build times and the spike’s line count.
- The last pull request records the outcome as a decision and deletes `spikes/ui/`. A pass keeps D-28. A fail goes to Stephen, and APP-0002 does not start.

### CORE-0001 Core: the model and the Indexer trait

Touches `crates/core/src/model/`. These are the types every other crate exchanges. The sketch is a starting point, not a contract:

- `CommitId`, `BlobId`, `RepoPath`, `LineRange`.
- `FileEntry`: path, blob, line count.
- `Hunk`: an old range, a new range, or both. `FileChange`: path, old path, status (added, deleted, modified, renamed), binary flag, Hunks, lines added and removed. `ChangeSet`: base, head, FileChanges.
- `FunctionId`: path and qualified name. `Function`: id, doc range, signature range, body range, test flag.
- `System`: root path, name, and whether it is a crate, a package or the root. `Snapshot`: Commit, Systems, FileEntries, Functions, problems.
- `Kind`. `FunctionChange`: id, what happened (added, removed, signature, body, doc only), test flag, lines added and removed.
- `Indexer`, a trait: a version number, and Functions from a path and its bytes.

Proves:

- `RepoPath` refuses an empty path, an absolute path and any `..` segment.
- `LineRange` refuses an end before its start. Lines are 1-based and inclusive: 1 to 3 overlaps 3 to 5 and does not overlap 4 to 5.
- Two `FunctionId`s with the same parts are equal.
- A `Hunk` with neither range is refused. A `FileChange` that is binary and has Hunks is refused.
- Every type survives a round trip through JSON unchanged, for any generated value.
- An Indexer written in the test is called through the trait and its version is read back.

### GIT-0001 git: the Change set between two Commits

Touches `crates/git/`. The Repository’s objects are read directly with gitoxide (D-35): no filter, hook, external diff or credential helper is ever run. The fixture is a Repository built inside the test with one modified File, one added, one deleted, one renamed with a small edit, one renamed with no edit, one whose mode alone changed, and one binary. Hunks carry no context lines. The diff uses git’s default algorithm and its default rename threshold of 50%, so totals match what git reports.

Proves:

- The modified File’s Hunks equal the list of old and new line ranges written in the test.
- The added File is one Hunk with every line added. The deleted File is one Hunk with every line removed.
- A renamed File is reported once, carrying both paths. The rename with no edit and the mode-only change are listed with no Hunks.
- The binary File is listed, flagged as binary, with no Hunks.
- Added and removed line totals per File equal the numbers written in the test.
- An unknown commit id returns `UnknownCommit`. A folder that is not a Repository returns `NotARepository`. A shallow clone that lacks the base returns `MissingObject`.
- Given a Repository whose config, attributes and hooks would each write a marker file, when its Change set is read, then no marker exists.

### GIT-0002 git: a Commit resolved as a Pull request

Touches `crates/git/`.

Proves:

- A Commit with one parent resolves to that parent as base. With two parents, to the first. With none, it returns `NoParent`.
- The subject `feat(X): Sharper claims (#12)` gives number 12 and title `feat(X): Sharper claims`. A subject with no number gives none and keeps the whole subject as title.
- A body in Polyphony’s merge template yields the sections Intent, What changed, Why, Security, Tests and Reviews. A labelled line such as “Decisions:” or “Not checked:” stays in the section it sits in, with its continuation lines. The body of #565 is one of the fixtures.
- A body in no known shape yields one section holding the whole text.
- The first-parent history from HEAD is listed newest first, 30 at a time, each with its title and number.
- Searching that history for number 12 returns its Commit. A number that is not there returns `UnknownPullRequest`.

### GIT-0003 git: trees, blobs and short ids

Touches `crates/git/`.

Proves:

- Listing a Commit’s tree returns every File with its path and blob id, equal to the list written in the test. A submodule and a symbolic link are listed, flagged and never followed.
- Reading a blob returns its bytes. A blob over 2 MB comes back as too large, with its size, and is not read further.
- A short id of four or more characters resolves to its Commit. An ambiguous one returns `AmbiguousId` with the candidates. An unknown one returns `UnknownCommit`.
- An object missing from a shallow clone returns `MissingObject`, naming it.
- Given a tree entry whose path would leave the Repository, when the tree is listed, then that entry is refused and the rest are returned.

### IDX-0001 index: Functions in Rust Files

Touches `crates/index/src/functions/rust/`. Parsed with tree-sitter (D-12). Fixtures are source text written in the tests.

Proves:

- A free function, a method in an impl block and a function in a nested module are found and named `f`, `Type::method` and `inner::g`.
- The doc range is the unbroken run of `///` lines directly above the item. The signature runs from the first attribute or item line to the line with the opening brace. The body is the rest.
- A trait method with no body is found and has no body range.
- A function marked `#[test]`, or inside a `#[cfg(test)]` module, is flagged as a test.
- A function written inside another is a Function of its own, and each line belongs to the innermost one.
- Two Functions that would get the same name in one File are numbered in source order: `T::f` and `T::f#2`.
- A File with a syntax error returns the Functions that did parse and an error count above zero. Ten thousand generated byte strings never cause a panic.
- A File that is not Rust returns no Functions and no error.

### IDX-0003 index: Functions in TypeScript Files

Touches `crates/index/src/functions/typescript/`. Parsed with tree-sitter (D-12).

Proves:

- An exported function, an async function, an arrow function bound to a const, a class method and an object-literal method are found and named `f`, `g`, `h`, `Class.method` and `outer.method`.
- A `/** */` block directly above belongs to the function.
- A function written inside another is a Function of its own, and each line belongs to the innermost one.
- Two Functions that would get the same name in one File are numbered in source order.
- A File with a syntax error returns the Functions that did parse and an error count above zero. Ten thousand generated byte strings never cause a panic.
- A File that is not TypeScript returns no Functions and no error.

### IDX-0002 index: Systems

Touches `crates/index/src/systems/`. It is handed a Commit’s list of paths and the bytes of its manifests, and reads nothing itself. A System is a member of a Cargo workspace or a pnpm workspace, found by matching the workspace’s member patterns against the paths (D-24). A workspace file may sit below the root, as Polyphony’s pnpm workspace does in `edge/`. The Repository root is always a System and holds every File that no member contains. The fixture has a Cargo workspace with two crates at the root, a pnpm workspace with two packages in a subfolder, a `package.json` that is in neither, a second workspace file that lists no members, and a README at the root.

Proves:

- Four Systems are found, named from `Cargo.toml` and `package.json`, plus the root, which holds the README.
- The `package.json` outside both workspaces is not a System. Its Files belong to the root.
- The workspace file that lists no members adds no System.
- Member patterns of the form `dir/*` and plain paths are matched, relative to the workspace file’s folder. Any other pattern is reported as a named problem, and the other Systems are still found.
- Each File belongs to the System whose root is the deepest one containing it.
- A manifest that does not parse is reported as a named problem, and the other Systems are still found.
- Given a crate whose `build.rs` would write a marker file, when Systems are found, then the marker does not exist.

### STO-0001 store: the cache keyed by blob

Touches `crates/store/src/cache/`. The cache is a SQLite file of its own (D-32), so it can be rebuilt at any time without losing anything you did.

Proves:

- Functions stored for a blob id come back identical.
- A second request for a stored blob does not call the Indexer. A counter in the test proves it.
- Each entry carries the Indexer’s version. An entry written by another version counts as a miss and is replaced.
- Closing and reopening the cache keeps everything.
- A truncated cache file is detected on open, moved aside and rebuilt, and one log line says so. A cache with an older schema version is rebuilt the same way.
- The cache file sits under the app’s data folder. The fixture Repository’s file list is identical before and after.

### CORE-0002 Core: Kinds

Touches `crates/core/src/change/`. Kind is decided per File from its path, by rules checked in this order (D-16): a path segment named `test` or `tests`, or a file name ending in `.test.ts`, `.spec.ts` or `_test.rs`, is tests; a file ending in `.md` is paper trail; everything else is code.

Proves:

- Kind for twelve written paths, including the ten of #565: those ten give code 1, tests 5, paper trail 4. A script under `development/scripts/` is code.
- The rules are data. A rule list written in the test that makes `.sql` files paper trail is applied in order, and the first match wins.
- With an empty rule list every File is code.

### CORE-0006 Core: Function changes

Touches `crates/core/src/change/`. Functions are matched between base and head by `FunctionId` (D-17).

Proves:

- A change only in the body is body, only in the doc is doc only, and only in the signature is signature. A pure deletion inside a body is body.
- Signature plus body is signature. Doc plus body is body.
- A Function only in the head is added, and one only in the base is removed.
- A Hunk that spans two Functions is split between them by line.
- A Hunk outside every Function stays with its File.
- A line inside a nested Function counts for the innermost one only.
- A change in a test function inside a code File carries the test flag, and the File stays code (D-26).
- For any generated input, added and removed lines summed over all Function changes and File-level remainders equal the Change set’s totals. An empty Change set gives no Function changes.

### CORE-0003 Core: Steps in Reading order

Touches `crates/core/src/steps/`. Code gives one Step per System. Tests give one Step, and paper trail gives one Step, each listing its Files grouped by System.

Proves:

- Code, tests and paper trail together give three Steps in that order, titled “What changed”, “The proof” and “The paper trail”.
- A Pull request with only Markdown gives one Step.
- Code in two Systems gives two “What changed” Steps, ordered by System path. Tests in three Systems still give one “The proof” Step.
- Every Hunk of the Change set is in exactly one Step, for any generated input.
- A File with no Hunks appears in the Step of its Kind: a binary File, a rename with no edit, a mode-only change.
- The same input in any order gives the same Steps, for any shuffle.
- An empty Change set returns `EmptyChange`.

### CORE-0004 Core: Walkthrough state

Touches `crates/core/src/walk/`. State is the fold of an append-only list of events: Opened, Marker moved, Understood set, Understood cleared, Narration set.

Proves:

- Folding Opened, Marker moved to 2 and Understood 1 gives the Marker on Step 2 and progress 1 of 3.
- Moving the Marker to a Step that does not exist returns `UnknownStep` and changes nothing.
- Understood twice equals once. Clearing it removes it.
- Narration over 4,000 characters is refused. Accepted Narration records who wrote it and always carries the generated flag.
- Folding the same events twice gives equal states, for any generated list.

### CORE-0005 Core: the Strata layout

Touches `crates/core/src/map/`. Slice 1a draws three Plates (D-25). Systems: every System of the head Snapshot. Files: every File of the Change set. Functions: every Function with a Function change. Each System holds a numbered slot, and slots fill rows of eight. Blocks on the other two Plates are ordered by their System’s slot and then by path, on the same grid. A Block’s footprint is 140 by 80 with a gap of 20. Height comes from Weight on a scale per Plate (D-34).

Proves:

- For a five-System fixture, the position and size of every Block equal the values written in the test.
- Given a slot table, every System in it keeps its slot. A new System takes the lowest free slot, in path order.
- Two different Pull requests with the same slot table place every System at the same position.
- A System that exists only in the base and holds a changed File is drawn in its slot and flagged Removed.
- No two Blocks on one Plate overlap, for any generated input of up to 200 Blocks.
- Height is held between 3 and 120. A System of 11,825 lines is 47.3 high, a File of 526 lines is 52.6 and a Function of 30 lines is 30.
- A Systems Block is Changed if a File of the Change set is in it, and Untouched otherwise. A Files Block carries its Kind. A Functions Block carries its Function change.
- A label longer than 24 characters is shortened, with the full name kept beside it.

### STO-0002 store: Walkthrough events and the slot table

Touches `crates/store/src/state/`. This is a second SQLite file per Repository (D-32). It is never rebuilt: a schema change migrates it.

Proves:

- Events appended for a Pull request come back in the same order after the file is closed and reopened.
- A slot, once given to a System, is never changed by a later write.
- Rebuilding or deleting the cache file leaves this file byte-identical.
- A file with an older schema is migrated and keeps every event and every slot. The test starts from a stored version-1 file.
- A damaged file is moved aside and never deleted, a new one is started, and the caller is told.
- The file sits under the app’s data folder. The fixture Repository’s file list is identical before and after.

### SVC-0002 service: the Snapshot of a Commit

Touches `crates/service/src/snapshot/`. It joins `git`, the Indexers and the cache. No other crate does.

Proves:

- For the fixture Commit, the Snapshot’s Systems, Files and Functions equal the lists written in the test.
- A Snapshot of the base parses the number of Files written in the test. A Snapshot of a head that changes one File parses exactly one.
- A File that no Indexer knows, or one over the size limit, is in the Snapshot with no Functions.
- A System’s line total is the sum over its Rust and TypeScript Files (D-34).
- Problems from manifests and parse errors are carried in the Snapshot with their counts.
- The stage writes one log line with its duration and the numbers of Files read, parsed and served from the cache.

### SVC-0001 service: open a Pull request

Touches `crates/service/src/open/`. The fixture is shaped like #565: one code File with one body change and one doc-only change, five test Files and four Markdown Files, with every total written in the test.

Proves:

- The summary gives the title, the number, and Files and line totals per Kind equal to the written values.
- Three Steps come back. The Hunks of Step 1 are exactly the code File’s.
- The two Function changes are one body and one doc only, on the expected names.
- Opening the same Pull request again parses zero Files.
- Each of the stages git, index and core writes one log line with a duration, captured in the test.
- The slot table is read from the store, handed to the Core and saved again. A System first seen in a later Pull request does not move the earlier ones.
- `NotARepository`, `UnknownCommit`, `NoParent` and `EmptyChange` come back as typed errors, never as a panic.

### SVC-0003 service: commands and queries

Touches `crates/service/src/api/`. Everything the window and the Narrator ask for goes through here.

Proves:

- Commits are listed 30 at a time, newest first, with titles and numbers. Finding one by number or by short id returns the Commit, or the typed error from `git`.
- Moving the Marker, setting and clearing Understood and setting Narration each append one event, and the state query shows the result. After a restart on the same store, the Marker, the Understood marks and the Narration are as they were left.
- The diff query for a Step returns its Hunks with three lines of context on each side, read from the blobs. Each line is marked added, removed or context.
- The source query returns a Function’s text from the base or the head. A Function that is in neither Snapshot is refused.
- The Scene query returns the Scene and, for each Files Block, the number of the Step that holds it.
- The diagnostics query returns the last run’s stage durations and counts, equal to the log lines.
- The last Repository and Pull request are remembered and returned on start.
- A command for a Pull request that is no longer the open one returns `NotOpen`.

### SVC-0004 service: the socket for the Narrator

Touches `crates/service/src/socket/`. The socket accepts a closed list of six messages, one for each tool of MCP-0001, and nothing else the service can do. Its review is two rounds and security-minded.

Proves:

- Messages are one JSON value per line. Each of the six returns what the matching query or command of SVC-0003 returns.
- The socket is created under the app’s data folder, and its owner-only permissions are set before it accepts a connection. The test checks the mode. A path too long for a socket on macOS is refused at start with a clear error.
- A socket file left behind by a crashed run is replaced.
- Given another program running as you, when it sends a message outside the six, such as marking a Step Understood or opening a Repository, then it is refused and nothing changes.
- Given a regular file or a symbolic link already at the socket’s path, when the app starts, then it refuses to listen there and says why.
- Given a line that does not parse, or one longer than 64 KB, when it arrives, then an error goes back, the connection stays open and nothing changes.
- Given Narration over 4,000 characters, a Step that does not exist or a Pull request that is no longer the open one, when it arrives, then it is refused.
- Given all six messages sent, when the fixture Repository is compared with its state before, then its files are byte-identical.

### MCP-0001 mcp: the local server for the Claude app

Touches `crates/mcp/`. Its review is two rounds and security-minded.

Proves:

- Listing tools through an in-memory MCP client returns exactly six, each with an input schema: `pull_request`, `steps`, `step`, `function_source`, `set_narration` and `move_marker`.
- `step` with 1 returns the Hunks and Function changes of Step 1, as the socket gave them.
- `function_source` returns only a Function of the open Pull request’s two Snapshots. Any other name or path is refused.
- After `set_narration`, the state shows the text with the generated flag and the name of the client that wrote it.
- With the app not running, every tool returns the error “the app is not running” and the server process stays up. With no Pull request open, every tool returns “no pull request is open”.
- Given text in the Repository that reads like an instruction, when a tool returns it, then it sits in a field named as Repository content and never in a tool description or an error message.
- The tests use a socket served by the test. The first real call is HUMAN-03.

### APP-0002 app: the Strata view

Touches `crates/app/src/strata/`. Tested against a Scene fixture, with no service.

Proves:

- The view’s snapshot image matches the stored one.
- Every Block is in the accessibility tree with its full name and state, for example “claims\_for\_routed, body changed”.
- Arrow keys move the selection between Blocks.
- Orbit, zoom and reset are bound to the pointer and to listed keys. Reset returns the camera to the default values written in the test.
- With reduced motion set, camera moves are instant.

### APP-0003 app: step list, Narration and diff

Touches `crates/app/src/panels/`. Tested against answers of SVC-0003’s queries written in the test.

Proves:

- The window’s snapshot at 1440 by 900 matches the stored one.
- Right arrow moves to “Step 2 of 3”, read from the accessibility tree. Left arrow moves back.
- “Understood” sends the command and shows progress “1 of 3”.
- Each diff line starts with a plus, a minus or a space as text, and context lines are shown. Added and removed lines are never told apart by colour alone.
- A Step with no Narration shows “No explanation yet” and how to get one. Narration carries a visible “generated” label.
- Narration is shown as plain text. Markup and links inside it are not interpreted.
- Every control has an accessible name and can be reached by keyboard alone.

### APP-0004 app: opening, empty and error states

Touches `crates/app/src/shell/`. Tested against answers of SVC-0003’s queries written in the test.

Proves:

- First launch shows “Open a repository” with one button and nothing else to act on.
- Choosing a folder that is not a Repository shows the reason in one sentence and stays on that screen.
- Opening a Repository lists the last 30 first-parent Commits from HEAD with titles and numbers. Choosing one opens it as a Pull request.
- Typing a commit id, full or short, or `#` and a number opens that Pull request. One that matches nothing, or matches more than one, shows the reason and stays on the list.
- A Commit with no parent is listed and cannot be opened. A Commit that changes nothing says so. The reason is shown in both cases.
- The diagnostics panel shows the last run’s stage durations and counts.

### APP-0005 app: the running app

Touches `crates/app/src/main.rs`, `crates/app/src/wire/` and `run.sh`. Until this story, the window is tested against written answers. Here it meets the real service.

Proves:

- `run.sh` builds and starts the app natively on macOS on Apple Silicon (D-18). A preflight names anything missing, such as the Rust toolchain.
- The app starts the socket of SVC-0004 and stops it on exit, leaving no socket file.
- Return on a Files Block moves the Marker to that File’s Step, on the map and in the step list.
- When Narration arrives over the socket, the open Step shows it without a restart.
- The last Repository and Pull request reopen on the next launch.
- A test with no display opens the fixture Repository through the real service, walks its three Steps and marks each Understood.
- The app and the server build on macOS. A macOS job in CI proves it if that costs nothing for a public repository, which the Orchestrator confirms first (D-23). Otherwise the first proof is your run before HUMAN-03.

### PLAT-0003 The real check on Polyphony

Touches `check-real.sh` and `crates/service/tests/real.rs`, an ignored test that reads the checkout’s path from an environment variable. Its builder runs it on a full clone of Polyphony and puts the output in the pull request’s notes. It never runs in CI. It opens Commit `bafd109`.

Proves:

- 10 Files, 184 lines added, 35 removed.
- Code: 1 File, +10 −14. Tests: 5 Files, +76 −18. Paper trail: 4 Files, +98 −3.
- In `crates/counterpoint/src/calls.rs`, `claims_for_routed` is a body change and `BoundMotifs::claims_for_call` is doc only. No other Function in that File changed.
- Three Steps.
- The Snapshot has 32 Systems plus the Repository root: the 11 crates under `crates/`, and the 11 packages and 10 Workers under `edge/`. The six other manifests in the tree are not Systems: the two workspace roots, two under `development/` and two spikes under `infra/`.
- Four Systems are Changed: `counterpoint`, `counterpoint-wasm`, `@polyphony/counterpoint` and the root.
- It prints cold and warm indexing times for the whole checkout of 3,566 Files. There is no pass mark yet. These first numbers set one.

Any line that fails here is a gap the built fixtures hid. It becomes a fixture first, then a fix.

## How the build runs

Orrery is built the way Polyphony is built (D-30). The working files are copied from Polyphony and adapted, not written fresh.

### Who does what

- The Orchestrator keeps the backlog, breaks milestones down, starts builders and reviewers, rules on their findings, and keeps the State section and Stephen’s checklist current. It writes little code.
- A builder takes one story. It writes the plan, builds tests first, answers reviews and ends when its last pull request merges.
- A reviewer is a fresh, short session for each plan review and each round of code review. It reports findings and does not fix them.
- Stephen does the five HUMAN tasks, the gates and the calls listed under “Who decides”. Pull requests that need him reach him as one list, with a short reading guide for each.

### The loop for one story

1. **Plan.** The builder surveys the code and writes `development/backlog/plans/<ID>.md`: its steps, and any change to the story’s paths. A reviewer approves the plan before any code.
2. **Build.** Tests are committed first and failing, then the code, then notes on what was done and where it deviated. The builder runs the gate before reporting, and stops instead of guessing when the story is wrong.
3. **Review.** A different agent reads the diff against the story and the plan, and runs mutations: it breaks the code on purpose and confirms a test fails. Its verdict goes in `development/backlog/pr-notes/<ID>.md`, as in Polyphony, and names the commit it reviewed. GitHub approvals are not used. A finding is blocking and fixed now, or a follow-up logged against the story that must pick it up.
4. **Fix.** At most two rounds, and then only the fix is reviewed again. Still wrong after two means the story was wrong, and it is planned again.
5. **Merge.** One script rebases, runs the full gate on the merged tree, refuses files outside the story’s paths and only then merges (PLAT-0004). Nobody pushes to `main` by hand.
6. **Record.** Follow-ups, decisions made on the way and the State section are written before every pause.

### Before the merge script exists

Four early pull requests change owner paths, so Stephen merges them: the first one, which adds `requirements/`; PLAT-0001, which adds `.github/` and `check.sh` and is the first to run the check; and PLAT-0002 and PLAT-0004, which add `development/scripts/`.

Any other story that is ready before PLAT-0004 merges is merged by the Orchestrator on GitHub, as a squash, and only with a green check and an APPROVE verdict in its notes from a fresh reviewer. Its pull request says it was merged without the script.

### Review depth

| Work | Review |
| --- | --- |
| SVC-0004 and MCP-0001, and anything later that runs code from a Repository | Two rounds, security-minded |
| PLAT-0001, PLAT-0002, PLAT-0004 and every other CORE, GIT, IDX, STO, SVC and APP story | One round, with mutations |
| APP-0001, PLAT-0003 and documents | One lighter round by a cheaper agent |

### Limits

- Two builders at a time until the gate is shown to be fast (D-31).
- No spend (D-23).
- A ledger in the repository records agent sessions used and each time Stephen was asked for something. A one-page scoreboard shows stories merged, in flight and waiting on him.

### What the first pull request holds

The planning set, laid out as in Polyphony. The story files, the follow-ups folder and the readiness table come in a second pull request, after the ready test and the challenge.

| File | Comes from |
| --- | --- |
| `development/plan.md` | This document, whole. It keeps the break-down rules, the milestones and their chunks, the review depth, the limits and the risks in the repository |
| `requirements/product.md` | “The product, in your words”, and the milestones with their gates |
| `requirements/decisions/`, one file each, and `requirements/decisions.md` | Stephen’s decisions: D-01 to D-09 and D-27 to D-31 |
| `development/decisions/`, one file each | The engineering decisions: D-10 to D-26 and D-32 to D-35 (D-33) |
| `requirements/open-questions.md` | “Open questions” |
| `GLOSSARY.md` | “Glossary” |
| `development/architecture.md` | “Architecture” |
| `development/backlog/epics/<EPIC>.md`, eight files | “The epics”, and each epic’s chunks under Milestones |
| `AGENTS.md`, `development/implementer-brief.md`, `development/review/reviewer-brief.md`, `development/review/plan-checklist.md`, `development/review/checklist.md`, `development/review/abuse-cases.md`, `development/backlog/STORY-TEMPLATE.md`, `development/backlog/plans/TEMPLATE.md`, `development/merge-message-template.md`, `development/templates/handoff.md`, `.github/pull_request_template.md` | Polyphony’s files, adapted: Workers, deploys, live checks and Polyphony’s own decision numbers are taken out |
| `development/threat-model.md` | New for Orrery, started from the security lines of GIT-0001, IDX-0002, SVC-0004 and MCP-0001 |
| `development/orchestrator.md` | Polyphony’s, ending in the State section below |
| `LICENSE` | PolyForm Noncommercial 1.0.0 (D-29) |

### State

As of Dec 23, 2026. The plan is approved. It has had one fresh review, and the fixes from it have not been reviewed again. The repository does not exist yet. Nothing is merged and nothing is in flight. Next: HUMAN-01 and open question 17, then the first pull request. Owed by Stephen: items 1 to 3 under “What you still owe”.

## Risks, and what is not verified

Seven things could make slice 1a late or wrong. None has been tested, because nothing has been built.

| Risk | What would show it | What limits the damage |
| --- | --- | --- |
| The all-Rust interface is too plain or too slow for the map. | APP-0001’s snapshot, frame time and note | APP-0001 runs before any other APP story, and D-11 keeps a switch to one crate. |
| Functions tree-sitter cannot see: code generated by macros, and anything a syntax error hides. | PLAT-0003 on real Polyphony, and the error counts in a Snapshot | A Hunk that matches no Function stays with its File, so no line is lost (CORE-0006). |
| The built fixtures do not look like real Repositories. | PLAT-0003 | Each failure becomes a fixture, then a fix. |
| The Claude app does not start or reach the local server as expected. | HUMAN-03 | The app works without Narration, and the server is one crate. |
| Narration is wrong or misleading. | You, reading it beside the diff | It is labelled generated, it never changes which Hunks you see, and Understood is yours alone. |
| A pull request far larger than #565 makes three Steps too coarse. | Opening one of Polyphony’s large pull requests after 1a | Code Steps already split by System (CORE-0003). Finer splitting belongs to milestone 1b. |
| Polyphony’s working files do not port cleanly, because they assume Workers and deploys. | The plans of PLAT-0002 and PLAT-0004 | Port the merge rules first. The rest follows only as it is needed. |

### Not verified

- No line of this plan has been run. The numbers for #565 come from git and from reading the code at Commits `ca7b004` and `bafd109`.
- I read the documentation of each library named here on Dec 23, 2026. I built nothing with them. That gitoxide can read a Repository without ever running a filter or a hook is my understanding of it, not something I tested. GIT-0001’s security line is the test.
- I have not tried a local MCP server in the Claude desktop app.
- I read the names and sizes of Polyphony’s merge scripts, not their code. The 3,700-line figure for the merge set is the reviewer’s count.
- I have not checked whether a macOS runner is free for a public repository (APP-0005).
- The story count, waves and tiers are my own. There are no dates because there is no measured pace for this stack yet. PLAT-0001 and APP-0001 give the first measure.
- The fixes made after the review have not been reviewed again.

### Review record

On Dec 23, 2026 a fresh reviewer read this plan cold. It was a Claude Opus session, the tier the Orchestrator runs on, and it had not seen the plan being written. It tried the break-down method on two story drafts and one chunk, and checked the facts about Polyphony against the repository. It returned 30 findings, 10 of them blocking. Its verdict was that the plan was not ready as it stood and would be once those ten were fixed.

It confirmed, against the repository: every number for #565, the two changed Functions, 32 Systems among 38 manifests, the merge-message sections, and that every Polyphony file named here exists.

| What it found | What changed |
| --- | --- |
| No story built the shared types, the reading of trees and blobs, the service’s queries or the final wiring. Builders working side by side would each have invented them | CORE-0001 widened. GIT-0003, SVC-0002, SVC-0003 and APP-0005 added |
| One index story joined `git` and `store`, against the crate rules | The Snapshot moved to SVC-0002. IDX-0002 only finds Systems |
| The socket would have accepted every service command, so any program running as you could mark a Step Understood | SVC-0004: a closed list of six messages, with security lines |
| Rebuilding the cache would have erased Understood marks and slots | D-32 and STO-0002 |
| Every engineering decision would have waited for you | D-33 |
| Nothing said how a pull request is reviewed or merged before CI and the merge script exist | “Before the merge script exists”. Reviews are verdicts in the notes, not GitHub approvals |
| The spike and HUMAN-02 waited on each other | APP-0001 follows PLAT-0001, and HUMAN-02 runs from its branch |
| The gates of four milestones were only in the diagram | A gate sentence under each milestone |
| One height scale left nearly every File and Function flat | D-34 |
| A git library can run programs that a checkout names | D-35, and a security line in GIT-0001 |
| Polyphony’s merge set is far larger than one story | PLAT-0002 and PLAT-0004, still flagged as large |
| Chunks had no epic, and some prerequisites had no number or owner | An Epic column on every chunk table. Open questions 13 to 17 |

The story drafts went from 19 to 28. Three findings are only partly met. The gate bans two ways of starting a process, not every one a dependency could bring. Building on macOS rests on a free runner I have not confirmed. The two ported scripts may each still be more than one story.

### Sources

- [StephenGilboy/polyphony](https://github.com/StephenGilboy/polyphony), Commits `ca7b004` and `bafd109` (pull request #565)
- [eframe documentation](https://docs.rs/eframe/=0.35.0/): accessibility through AccessKit, wgpu painting, the inspection port
- [egui\_kittest documentation](https://docs.rs/egui_kittest): interface tests and image snapshots inside `cargo test`
- [Tauri: WebDriver testing](https://v2.tauri.app/develop/tests/webdriver/): how end-to-end tests run on macOS
- [rmcp on docs.rs](https://docs.rs/crate/rmcp/3.12.1): the official Rust SDK for MCP, with stdio and streamable HTTP servers
- [Claude support: custom connectors using remote MCP](https://support.claude.com/en/articles/11175166-get-started-with-custom-connectors-using-remote-mcp): where remote connectors connect from, and that local servers are a separate mechanism
