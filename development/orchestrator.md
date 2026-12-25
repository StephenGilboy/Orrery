# Orchestrator

How a new session, another model or Stephen picks up the work. `AGENTS.md` says what each role does, and `development/plan.md` is the approved plan; this file says how work merges, where to look and where things stand. Rewrite **State** at every pause.

## Where state lives

| What | Where | Who writes it |
| --- | --- | --- |
| The plan: milestones, chunks, story drafts, break-down rules, limits, risks | `development/plan.md` | Nobody: it is kept as approved. What changes is recorded in the files below |
| What the product is, and the gates | `requirements/product.md` | Stephen's; changes only with his OK |
| Decisions | `requirements/decisions/` (Stephen's) and `development/decisions/` (engineering), one series of numbers (D-33, D-37) | Stephen; the Orchestrator |
| Open questions | `requirements/open-questions.md` | The Orchestrator proposes, Stephen merges |
| Epics and their chunks | `development/backlog/epics/<EPIC>.md` | The Orchestrator |
| Stories | `development/backlog/stories/<ID>-<slug>.md` | The Orchestrator; the Implementer updates one from its approved plan |
| Plans and plan review verdicts | `development/backlog/plans/<ID>.md` | Implementer (plan), Plan reviewer (verdict) |
| Notes and code review verdicts | `development/backlog/pr-notes/<ID>.md` | Implementer, Reviewer |
| Follow-ups | `development/backlog/followups/`, one file each | Any role, with a number from the Orchestrator (D-37) |
| Readiness table | `development/backlog/readiness.md` | The lint: `python3 -I development/scripts/backlog-lint.py --write`, after any change to a story |
| Lessons and retrospectives | `development/learning/` | Any role writes a lesson; the Orchestrator writes the retrospective with Stephen |
| What Stephen was asked for | `development/learning/asks.md`; pull requests waiting for him are on GitHub | The Orchestrator |
| Scoreboard | Printed by `development/scripts/scoreboard.py`, never saved | Nobody; run at every pause |
| Pull requests and checks | GitHub | CI, people |
| Repository settings | GitHub; changed only by Stephen | Stephen |

## Merging

Story pull requests merge through one script, once PLAT-0004 has merged. It refuses a file outside the story's `paths`, a red or missing check, and notes with no APPROVE for the commit under review. It never merges a pull request that changes an owner path: `requirements/`, `.github/`, `check.sh`, `development/scripts/`, or what decides the gate's refusals: `development/gate/`, `clippy.toml`, `rust-toolchain.toml` and the lint tables of the workspace `Cargo.toml` (D-63, D-69). Those wait for Stephen.

### Before the merge script exists

Stephen merges every pull request that changes an owner path. In slice 1a those are PLAT-0001, which adds `.github/` workflows and `check.sh` and is the first to run the check; PLAT-0009, which changes `check.sh`; PLAT-0002, PLAT-0005, PLAT-0006, PLAT-0007 and PLAT-0004, which add `development/scripts/`; PLAT-0008, which adds a workflow; and APP-0001, which changes `development/gate/`. Bring them to him together where the order allows it.

Any other story that is ready before PLAT-0004 merges is merged by the Orchestrator on GitHub, as a squash, and only with a green check and an APPROVE verdict in its notes from a fresh reviewer. Its pull request says it was merged without the script.

## Limits

- Two builders at a time until the gate is shown to be fast (D-31).
- No spend (D-23).
- Agent sessions used and each time Stephen was asked for something are on the scoreboard, with stories merged, in flight and waiting on him (D-60, `development/learning/README.md`).

## State

As of Dec 25, 2026, with 29 stories done: PLAT-0001 and PLAT-0009, the workspace and the gate; PLAT-0002, the check of the backlog and the readiness table; PLAT-0003, the real check on Polyphony; CORE-0001, the shared model; CORE-0005 and CORE-0008, the layout of the map; CORE-0006, which Functions a change touched; CORE-0002, the Kind of a File; CORE-0003, the Steps in Reading order; CORE-0004, the state of a Walkthrough; CORE-0007 and CORE-0009, the lines of a diff, also with some changes hidden; GIT-0003, reading a Repository; GIT-0001, the Diff between two Commits; GIT-0002, a Commit as a Pull request; IDX-0001 and IDX-0003, the Functions in Rust and in TypeScript Files; IDX-0002, the Packages of Cargo and pnpm workspaces; STO-0001, the cache of parsed Files; STO-0002, the file that keeps your marks and each Package's place; SVC-0002, the Snapshot of a Commit; SVC-0001, opening a Pull request; SVC-0003, the commands and the Walkthrough; SVC-0005, all that the window and the Narrator read; APP-0002, the Strata view, which draws the map; APP-0007, turning and zooming it; and the two spikes, APP-0001, the window, and MCP-0002, a tool called from the Claude app. Both spikes passed (D-71, D-72).

- **Merged:** #1, the planning set; #2, the fixes from its review; #3, lessons, measures and retrospectives; #4, the slice 1a story files; #5, the vision in the README; #6, PLAT-0001, the workspace and the gate; #8, PLAT-0009, the rest of the gate's checks; #20, the spike of the window; #41, the map as one continuous zoom (D-80); #78, PLAT-0002, the backlog lint and the readiness table (D-93, FU-0061). All by Stephen or with his OK. By the Orchestrator without the script: #7, the Scene is a tree (D-61) and the buildable piece gets its own word (D-62); #10, the accepted terms (D-65); #11, the rules on `main`; #9, #12 and #13, CORE-0001, the shared model; #14, #16 and #17, CORE-0005, the Strata layout (D-68); #15 and #19, GIT-0003, opening a Repository and reading its trees, blobs and short ids (D-67, FU-0014, FU-0015); #18, #21 and #34, follow-ups, lessons and this section (D-69); #22 and #23, MCP-0002, the spike in the Claude app and what it showed (D-72); #24, what the spike of the window showed (D-71); #26, the wider grid for the map (D-70); #28, one change at a time and its stories (D-73); #27 and #29, CORE-0006, Function changes (D-75, FU-0026); #30 and #31, CORE-0008, the wider grid built (D-76, FU-0028); #25 and #33, GIT-0001, the Diff between two Commits (D-74, FU-0024); #32 and #36, IDX-0001, Functions in Rust Files (D-77, FU-0029, FU-0030); #35 and #37, GIT-0002, a Commit as a Pull request, with history and search (D-78, FU-0031, FU-0032); #38 and #39, STO-0001, the cache keyed by blob (D-79, FU-0033, FU-0034); #40, CORE-0002, Kinds; #42 and #45, CORE-0003, the check that Steps leave nothing out and the Steps themselves (D-81, FU-0035 to FU-0037); #44, this section, two test cases in FU-0032 and #538 as test data; #46, #47 and #49, CORE-0004, Walkthrough state (D-82, FU-0040, FU-0041); #43, #48 and #53, IDX-0003, Functions in TypeScript Files (D-83, FU-0038); #50, #51 and #52, STO-0002, Walkthrough events and the slot table (D-84, FU-0042, FU-0043); #54, this section, with FU-0044; #55, the state file's tests on macOS; #56, CORE-0007, the lines of a diff (FU-0045); #57, CORE-0009, the same with some changes hidden; #58, this section, and two promises in the documents of IDX-0001 corrected; #61, this section, with FU-0046; #59 and #62, IDX-0002, Packages (D-87, FU-0047, FU-0048); #60, #63 and #65, APP-0002, the Strata view (D-85, FU-0049, FU-0050); #64, #66 and #68, SVC-0002, the Snapshot of a Commit (D-88, FU-0051, FU-0052); #69, this section; #70 and #71, SVC-0001, opening a Pull request (D-89, FU-0054 to FU-0056); #67, #72 and #76, APP-0007, turning and zooming the map (D-86, FU-0053); #73, PLAT-0003, the real check on Polyphony (D-90); #75, this section, with FU-0057 and FU-0060; #74, #77 and #80, SVC-0003, the data folder, opening and the commands of the Walkthrough (D-91, D-92, FU-0058, FU-0059); #79, this section, and what a faster check would take (FU-0019); #81, #82 and #83, SVC-0005, the history, the state, the map, the source of a Function and the diff of a Step (D-94, FU-0063, FU-0064); #84, this section.
- **Terms:** Stephen asked on Dec 24, 2026 for generally accepted ones. Part is now Package and Change set is Diff (D-65).
- **The story files:** the 28 drafts became 37 stories (D-40), challenged twice by fresh reviewers. Every finding is fixed but for one follow-up (FU-0006), and nobody has read the fixes from the second round. Four more came on Dec 24, 2026: CORE-0008, the grid of D-70, which is done; CORE-0009 and APP-0006, with which Stephen reads one change at a time (D-73); and APP-0007, turning and zooming the map, split from APP-0002, which is done.
- **In flight:** APP-0003, the Step list, the Narration and the diff, whose first part is #85. On `main` there is code in every crate but `crates/mcp`, which is still an empty program. In `crates/service` it is the Snapshot, the opening of a Pull request, the data folder, and the commands and queries behind `Service`, which the window and the Narrator will both use, and in `crates/app` the map only.
- **The backlog is checked:** `check.sh` runs `development/scripts/backlog-lint.py` as its step `backlog`. It found no fault in the 41 stories. Pull requests opened before #78 must take `main` in, and write the table with the script if their story changed.
- **The real check:** `./check-real.sh` with the path to a full clone of Polyphony opens #565, #538 and #64 and compares them with what PLAT-0003 has written down. All is as written, in a cloud container and, at 349059e, on the Mac mini. A first opening of #565 takes 2.0 s in the container and 3.3 s on the Mac mini, which nobody can explain yet (FU-0060), and a second one under 0.2 s on both. The numbers of problems are not compared (FU-0057).
- **On macOS:** all 664 tests of the workspace passed on the Mac mini at 86f4e2f, with `--all-features`, without which the tests of `crates/git` would not have run. The stored image of the map isn't compared there. Until PLAT-0008 has merged, CI runs on Linux only (FU-0021).
- **Next:**
  1. SVC-0004, the socket for the Narrator, can start as soon as a builder is free. APP-0003 reads FU-0063, and SVC-0004 reads FU-0059 and FU-0064.
  2. PLAT-0005, PLAT-0006, PLAT-0007 and PLAT-0008 can start too. PLAT-0006 takes FU-0061. Stephen merges all four: PLAT-0008 adds a workflow, and the others add to `development/scripts/`. PLAT-0008 also takes FU-0019, which makes the check faster.
  3. What else opens up is in `development/backlog/readiness.md`.
- **The continuous zoom:** settled by Stephen (D-80, #41): five levels, 3D flowchart symbols, no Town. It is two milestones, Zoom 1 after 1a and Zoom 2 after 1b, with their gates in `requirements/product.md` and their chunks in the epic files. Slice 1a goes on as it was; its three Plates are replaced once Zoom 1 passes. His merge of #41 on Dec 25, 2026, also answered how #565 is judged at the gates of 1a and 1b.
- **Owed by Stephen:**
  - Open question 17, the account the agents use. What happens today: agents reach GitHub through Stephen's own connected account, so pull requests appear as opened by `StephenGilboy`, and commits are authored as Claude. GitHub does not let an author approve their own pull request, so the rules on `main` ask for no approval.
  - Open question 6 before Zoom 1 is broken down, and 11 and 18 before Zoom 2. The Orchestrator brings a proposal for each.
  - Later, each brought to him with exact steps: HUMAN-03 after MCP-0003; HUMAN-04 after that (PLAT-0003, which it also waited for, is done). HUMAN-05 and HUMAN-06 are done. HUMAN-02 is retired (D-43), and HUMAN-07 was not needed.
- **Repository settings:** squash merging only, with the pull request's title and description as the message, and GitHub Actions can't approve pull requests. Checked on GitHub on Dec 23, 2026.
- **Rules on `main`:** HUMAN-05 is done. Every change needs a pull request and a green `check`, squash only, and nobody can push directly, force-push or delete the branch. Nobody is on the bypass list, and changing the rules is Stephen's. GitHub asks only that something named `check` is green: it doesn't pin who reports it, and a pull request can change the gate it is judged by, so owner paths still wait for Stephen. GitHub does not ask that a branch holds the newest `main`, so whoever merges checks that. The file is `development/github/main-ruleset.json`; the live rules matched it on Dec 24, 2026, but for two defaults GitHub adds that have no effect here.
- **The look:** the Phase 1 design board is a file in the Claude project. What slice 1a needs from it is in `development/design/pull-request-view.md`.
- **Numbers used:** decisions up to D-94. Follow-ups up to FU-0064, but for FU-0017, FU-0018, FU-0023, FU-0025, FU-0027, FU-0039 and FU-0062, which are free. The next free ones are D-95 and FU-0065.
