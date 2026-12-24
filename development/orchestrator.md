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

Story pull requests merge through one script, once PLAT-0004 has merged. It refuses a file outside the story's `paths`, a red or missing check, and notes with no APPROVE for the commit under review. It never merges a pull request that changes an owner path: `requirements/`, `.github/`, `check.sh` or `development/scripts/`. Those wait for Stephen.

### Before the merge script exists

Stephen merges every pull request that changes an owner path. In slice 1a those are PLAT-0001, which adds `.github/` workflows and `check.sh` and is the first to run the check; PLAT-0009, which changes `check.sh`; PLAT-0002, PLAT-0005, PLAT-0006, PLAT-0007 and PLAT-0004, which add `development/scripts/`; and PLAT-0008, which adds a workflow. Bring them to him together where the order allows it.

Any other story that is ready before PLAT-0004 merges is merged by the Orchestrator on GitHub, as a squash, and only with a green check and an APPROVE verdict in its notes from a fresh reviewer. Its pull request says it was merged without the script.

Until PLAT-0001 has merged there is no check to be green, so Stephen also merges any pull request opened before then, the one with the story files included.

## Limits

- Two builders at a time until the gate is shown to be fast (D-31).
- No spend (D-23).
- Agent sessions used and each time Stephen was asked for something are on the scoreboard, with stories merged, in flight and waiting on him (D-60, `development/learning/README.md`).

## State

As of Dec 23, 2026, with the planning set, the way of learning and measuring, and the story files in.

- **Merged:** #1, the planning set; #2, the fixes from its review; #3, lessons, measures and retrospectives. All by Stephen.
- **Waiting on Stephen:** the pull request that holds the slice 1a story files, this text included. If you read this on `main`, it has merged. It also proposes one sentence of `requirements/product.md`.
- **The story files:** the 28 drafts became 37 stories (D-40). A fresh reviewer challenged them and found 12 things that blocked and 10 that did not. All 12 are fixed, and so are the rest, but for one follow-up (FU-0006). A second fresh reviewer checked only those fixes and found two more that blocked and six that did not. Those are fixed too, and nobody has read that last round.
- **In flight:** no builder. There is no code, no gate and no CI yet.
- **Next:**
  1. PLAT-0001, alone, once the story files have merged. Nothing else blocks it.
  2. Then PLAT-0009 and CORE-0001, side by side: one finishes the gate, and most stories wait for the other.
  3. Then APP-0001 and MCP-0002 early, since each tests something the rest stands on. APP-0001's image of the map with real names goes to Stephen.
- **Owed by Stephen:**
  - Merge the story files.
  - Open question 17, the account the agents use. What happens today: agents reach GitHub through Stephen's own connected account, so pull requests appear as opened by `StephenGilboy`, and commits are authored as Claude. GitHub does not let an author approve their own pull request, so the rule on `main` (HUMAN-05) must not require an approval.
  - Later, each brought to him with exact steps: HUMAN-05 after PLAT-0001; HUMAN-06, about 5 minutes, the Claude app calls a stub tool (MCP-0002); HUMAN-07, only if the Rust toolchain is missing on the Mac mini (APP-0001); HUMAN-03 after MCP-0003; HUMAN-04 after that and PLAT-0003. HUMAN-02 is retired (D-43).
- **Repository settings:** squash merging only, with the pull request's title and description as the message, and GitHub Actions can't approve pull requests. Checked on GitHub on Dec 23, 2026.
- **The look:** the Phase 1 design board is a file in the Claude project. What slice 1a needs from it is in `development/design/pull-request-view.md`.
- **Numbers used:** decisions up to D-58, and D-60 to D-62; follow-ups up to FU-0006.
