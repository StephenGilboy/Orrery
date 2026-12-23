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
| Pull requests and checks | GitHub | CI, people |
| Repository settings | GitHub; changed only by Stephen | Stephen |

## Merging

Story pull requests merge through one script, once PLAT-0004 has merged. It refuses a file outside the story's `paths`, a red or missing check, and notes with no APPROVE for the commit under review. It never merges a pull request that changes an owner path: `requirements/`, `.github/`, `check.sh` or `development/scripts/`. Those wait for Stephen.

### Before the merge script exists

Stephen merges every pull request that changes an owner path. In slice 1a those are PLAT-0001, which adds `.github/` workflows and `check.sh` and is the first to run the check; PLAT-0002, PLAT-0005, PLAT-0006, PLAT-0007 and PLAT-0004, which add `development/scripts/`; and PLAT-0008, which adds a workflow. Bring them to him together where the order allows it.

Any other story that is ready before PLAT-0004 merges is merged by the Orchestrator on GitHub, as a squash, and only with a green check and an APPROVE verdict in its notes from a fresh reviewer. Its pull request says it was merged without the script.

Until PLAT-0001 has merged there is no check to be green, so Stephen also merges any pull request opened before then, the one with the story files included.

## Limits

- Two builders at a time until the gate is shown to be fast (D-31).
- No spend (D-23).
- A ledger in the repository records agent sessions used and each time Stephen was asked for something. A one-page scoreboard shows stories merged, in flight and waiting on him.

## State

As of Dec 23, 2026, with the planning set merged and the story files written.

- **Merged:** #1, the planning set, and #2, the fixes from its review, both by Stephen.
- **Waiting on Stephen:** nothing from this branch yet. The story files go to him after the challenge.
- **In flight:** the slice 1a story files, on the branch `claude/project-thread-qxv64c`. The 28 drafts became 35 stories (D-40). Each was put to the ready test by the session that wrote it. No fresh reviewer has challenged them. There is no builder, no code, no gate and no CI yet.
- **Next:**
  1. A fresh reviewer challenges the story files. Fix what it finds, then open their pull request.
  2. PLAT-0001, alone, once its story file has merged.
  3. Then APP-0001 and MCP-0002 early, since each tests something the rest stands on, and CORE-0001, which most stories wait for.
- **Owed by Stephen:**
  - Merge the story files, when their pull request is open.
  - Open question 17, the account the agents use. What happens today: agents reach GitHub through Stephen's own connected account, so pull requests appear as opened by `StephenGilboy`, and commits are authored as Claude. GitHub does not let an author approve their own pull request, so the rule on `main` (HUMAN-05) must not require an approval.
  - Later, each brought to him with exact steps: HUMAN-05 after PLAT-0001, HUMAN-06 (the Claude app calls a stub tool, in MCP-0002), HUMAN-03 and HUMAN-04. HUMAN-02 is retired (D-43).
- **Repository settings:** squash merging only, with the pull request's title and description as the message, and GitHub Actions can't approve pull requests. Checked on GitHub on Dec 23, 2026.
- **The look:** the Phase 1 design board is a file in the Claude project. What slice 1a needs from it is in `development/design/pull-request-view.md`.
- **Not set up yet:** the ledger and the scoreboard under Limits.
- **Numbers used:** decisions up to D-55, and D-60 in another open pull request; follow-ups up to FU-0005.
