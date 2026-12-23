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
| Scoreboard | `development/learning/scoreboard.md` | `development/scripts/scoreboard.py --write`, at every pause |
| Pull requests and checks | GitHub | CI, people |
| Repository settings | GitHub; changed only by Stephen | Stephen |

## Merging

Story pull requests merge through one script, once PLAT-0004 has merged. It refuses a file outside the story's `paths`, a red or missing check, and notes with no APPROVE for the commit under review. It never merges a pull request that changes an owner path: `requirements/`, `.github/`, `check.sh` or `development/scripts/`. Those wait for Stephen.

### Before the merge script exists

Four early pull requests change owner paths, so Stephen merges them: the first one, which adds `requirements/`; PLAT-0001, which adds `.github/` workflows and `check.sh` and is the first to run the check; and PLAT-0002 and PLAT-0004, which add `development/scripts/`.

Any other story that is ready before PLAT-0004 merges is merged by the Orchestrator on GitHub, as a squash, and only with a green check and an APPROVE verdict in its notes from a fresh reviewer. Its pull request says it was merged without the script.

Until PLAT-0001 has merged there is no check to be green, so Stephen also merges any pull request opened before then, the one with the story files included.

## Limits

- Two builders at a time until the gate is shown to be fast (D-31).
- No spend (D-23).
- Agent sessions used and each time Stephen was asked for something are on the scoreboard, with stories merged, in flight and waiting on him (D-NEXT, `development/learning/README.md`).

## State

As of Dec 23, 2026, with the planning set merged and its review fixes open.

- **Merged:** #1, the planning set, by Stephen. Before it, `main` held one commit, a short `README.md`, pushed directly with Stephen's OK because the repository was empty and a pull request needs a base.
- **Waiting on Stephen:** the fixes from the review of #1, in a pull request of their own because #1 merged before they were pushed. It changes `requirements/decisions.md`, so he merges it. A fresh reviewer found what it fixes; the fixes have not been reviewed again.
- **In flight:** no builder. There is no code, no gate and no CI yet.
- **Next:**
  1. The story files: the 28 slice 1a stories as story files, each put to the ready test, then challenged by a fresh reviewer, with the follow-ups folder and the readiness table. Check PLAT-0002, PLAT-0004 and SVC-0003 first for splitting. The review of #1 found four things for the story files to carry:
     - PLAT-0001: the gate runs a secret scanner over the diff, as Polyphony's does. The draft has none.
     - PLAT-0004: the merge script allows the files in D-39. The draft allows only `Cargo.lock` and the workspace `Cargo.toml`, so it would refuse every story.
     - CORE-0004 or APP-0003: Narration never changes which Hunks are shown.
     - SVC-0004 or STO-0002: what bounds a flood of Narration and Marker moves.
  2. PLAT-0001, alone, once its story file has merged and passed the challenge.
- **Owed by Stephen:**
  - Merge the review fixes, then the story files.
  - The repository settings, item 2 of "What you still owe" in the plan. Seen on Dec 23, 2026: merge commits and rebase merges are still allowed (#1 went in as a merge commit), and the default squash message is not the pull request's title and description. Whether GitHub Actions may approve pull requests could not be read from here.
  - Open question 17, the account the agents use. What happens today: agents reach GitHub through Stephen's own connected account, so pull requests appear as opened by `StephenGilboy`, and commits are authored as Claude. GitHub does not let an author approve their own pull request, so the rule on `main` (HUMAN-05) must not require an approval.
  - Later: HUMAN-02 to HUMAN-05, each brought to him with exact steps.
- **Not set up yet:** the Phase 1 design board, which the plan and several epics refer to for the look, is not in the repository; it is a file in the Claude project. The APP stories need it.
- **Numbers used:** decisions up to D-39, follow-ups none.
