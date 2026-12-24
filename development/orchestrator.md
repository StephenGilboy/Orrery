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
| Readiness table | `development/backlog/readiness.md` | By hand until PLAT-0002, then the lint |
| Lessons and retrospectives | `development/learning/` | Any role writes a lesson; the Orchestrator writes the retrospective with Stephen |
| What Stephen was asked for | `development/learning/asks.md`; pull requests waiting for him are on GitHub | The Orchestrator |
| Scoreboard | Printed by `development/scripts/scoreboard.py`, never saved | Nobody; run at every pause |
| Pull requests and checks | GitHub | CI, people |
| Repository settings | GitHub; changed only by Stephen | Stephen |

## Merging

Story pull requests merge through one script, once PLAT-0004 has merged. It refuses a file outside the story's `paths`, a red or missing check, and notes with no APPROVE for the commit under review. It never merges a pull request that changes an owner path: `requirements/`, `.github/`, `check.sh`, `development/scripts/`, or what decides the gate's refusals: `development/gate/`, `clippy.toml` and the lint tables of the workspace `Cargo.toml` (D-63). Those wait for Stephen.

### Before the merge script exists

Stephen merges every pull request that changes an owner path. In slice 1a those are PLAT-0001, which adds `.github/` workflows and `check.sh` and is the first to run the check; PLAT-0009, which changes `check.sh`; PLAT-0002, PLAT-0005, PLAT-0006, PLAT-0007 and PLAT-0004, which add `development/scripts/`; PLAT-0008, which adds a workflow; and APP-0001, which changes `development/gate/`. Bring them to him together where the order allows it.

Any other story that is ready before PLAT-0004 merges is merged by the Orchestrator on GitHub, as a squash, and only with a green check and an APPROVE verdict in its notes from a fresh reviewer. Its pull request says it was merged without the script.

Until PLAT-0001 has merged there is no check to be green, so Stephen also merges any pull request opened before then, the one with the story files included.

## Limits

- Two builders at a time until the gate is shown to be fast (D-31).
- No spend (D-23).
- Agent sessions used and each time Stephen was asked for something are on the scoreboard, with stories merged, in flight and waiting on him (D-60, `development/learning/README.md`).

## State

As of Dec 24, 2026, with the workspace, the gate and CI in, the generally accepted terms of D-65, and rules on `main`.

- **Merged:** #1, the planning set; #2, the fixes from its review; #3, lessons, measures and retrospectives; #4, the slice 1a story files; #5, the vision in the README; #6, PLAT-0001, the workspace and the gate. All by Stephen. #7, the Scene is a tree (D-61) and the buildable piece gets its own word (D-62), and #10, the accepted terms (D-65), by the Orchestrator without the script.
- **Terms:** Stephen asked on Dec 24, 2026 for generally accepted ones. Part is now Package and Change set is Diff (D-65).
- **The story files:** the 28 drafts became 37 stories (D-40), challenged twice by fresh reviewers. Every finding is fixed but for one follow-up (FU-0006), and nobody has read the fixes from the second round.
- **In flight:** PLAT-0009 (#8) and CORE-0001 (#9), both drafts. The code on `main` is empty modules, and the gate runs on every pull request.
- **Next:**
  1. Stephen merges PLAT-0009, since it changes `check.sh`. CORE-0001 uses the names of D-65.
  2. Then APP-0001 and MCP-0002 early, since each tests something the rest stands on. APP-0001's image of the map with real names goes to Stephen.
- **The continuous zoom:** Stephen agreed on Dec 24, 2026 to make it a milestone of its own soon after slice 1a, without Town. How it looks and where it goes in the order is a proposal that waits for Stephen's view. It changes `requirements/`, so it gets its own pull request, for Stephen to merge. Slice 1a does not wait for it.
- **Owed by Stephen:**
  - Two answers on that proposal: which way of drawing the zoom, and whether what #565 touches is judged in milestone 1b, since slice 1a can't draw it.
  - Open question 17, the account the agents use. What happens today: agents reach GitHub through Stephen's own connected account, so pull requests appear as opened by `StephenGilboy`, and commits are authored as Claude. GitHub does not let an author approve their own pull request, so the rules on `main` ask for no approval.
  - Later, each brought to him with exact steps: HUMAN-06, about 5 minutes, the Claude app calls a stub tool (MCP-0002); HUMAN-07, only if the Rust toolchain is missing on the Mac mini (APP-0001); HUMAN-03 after MCP-0003; HUMAN-04 after that and PLAT-0003. HUMAN-02 is retired (D-43).
- **Repository settings:** squash merging only, with the pull request's title and description as the message, and GitHub Actions can't approve pull requests. Checked on GitHub on Dec 23, 2026.
- **Rules on `main`:** HUMAN-05 is done. Every change needs a pull request and a green `check`, squash only, and nobody can push directly, force-push or delete the branch. Nobody is on the bypass list, and changing the rules is Stephen's. GitHub asks only that something named `check` is green: it doesn't pin who reports it, and a pull request can change the gate it is judged by, so owner paths still wait for Stephen. GitHub does not ask that a branch holds the newest `main`, so whoever merges checks that. The file is `development/github/main-ruleset.json`; the live rules matched it on Dec 24, 2026, but for two defaults GitHub adds that have no effect here.
- **The look:** the Phase 1 design board is a file in the Claude project. What slice 1a needs from it is in `development/design/pull-request-view.md`.
- **Numbers used:** decisions up to D-65, with D-63 and D-64 held for PLAT-0009; follow-ups up to FU-0009.
