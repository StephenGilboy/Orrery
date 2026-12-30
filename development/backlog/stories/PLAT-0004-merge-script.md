---
id: PLAT-0004
context: Platform
epic: PLAT
title: The merge script
type: platform
wave: 4
branch: story/PLAT-0004-merge-script
model_tier: mid
paths:
  - development/scripts/review-and-merge.py
  - development/scripts/build-merge-message.py
  - development/scripts/new-worktree.sh
  - development/scripts/lib/merge_rules.py
  - development/scripts/lib/verdicts.py
  - "development/scripts/tests/merge/**"
  - "development/scripts/tests/message/**"
  - "development/scripts/tests/worktree/**"
  - development/review/reviewer-brief.md
  - development/merge-message-template.md
  - development/orchestrator.md
  - development/threat-model.md
  - AGENTS.md
depends_on: [PLAT-0006, PLAT-0007]
decisions: [D-21, D-30, D-33, D-39, D-40, D-42, D-63, D-69, D-107, D-109, D-110, D-208, D-209]
blocked_by_oq: []
acceptance:
  - "It lists every problem that PLAT-0006 and PLAT-0007 find, together with its own, and with any problem it writes nothing to GitHub"
  - "It refuses a pull request whose check is red, still running or missing, or comes from another app than GitHub Actions"
  - "It refuses notes with no Code review APPROVE for the head: a commit after the one the verdict names passes only if it changes records alone, with every earlier review word for word as it was, or is a merge of main that adds nothing but the readiness table"
  - "It refuses a branch that does not contain the newest commit of main, and says to merge main in, so the check that counts ran on the merged tree; main moving while the script runs is a refusal too"
  - "It never merges a pull request that changes an owner path or what decides the gate's refusals (D-63, D-69); it says that Stephen merges it and prints the message for him"
  - "With --dry-run it prints the squash message and every problem, and writes nothing"
  - "With no problem it squash-merges with the built message and the head's commit id, so GitHub refuses if the head moved meanwhile"
  - "A file that neither version of the story names passes only if the last code review, an APPROVE, names it in its list of accepted files"
  - "A pull request with documents only merges with an APPROVE in its description that covers the head, and one with records only without a review"
  - "It merges only when it is itself as it is on main, and a dry run says when it is not"
  - "Of two calls of new-worktree.sh at once, only one runs git worktree at a time"
security:
  - "Given a pull request title or note that holds shell syntax, when the script runs, then it is only ever data and nothing in it is run"
  - "Given a pull request from another repository whose notes say APPROVE, when the script runs, then it is refused"
  - "Given an answer that fails, is cut or has another form, from git, GitHub or one of the two scripts, when the script runs, then it is refused and nothing is written"
tasks:
  - "The judgement of a story's pull request, with --dry-run only"
  - "The merge, documents, the lock of new-worktree.sh, and the Merging section of development/orchestrator.md"
---

## Intent
Merges happen one way, through a script that checks scope, review and the gate, so no agent merges by hand. This closes the time in which the Orchestrator checks those by eye.

## Interface
`python3 -I development/scripts/review-and-merge.py [--dry-run] <PR number>`, started from a checkout of `main`. Exit 0 merged or clean, 1 refused, 2 on bad usage.

## Notes
- Build only the refusals above. Polyphony's `review-and-merge.sh` (466 lines) and `lib/merge_rules.py` (822) are where the reasons are. Left out: stacked pull requests, the number ledger, the merge lane, follow-up fix pull requests and everything that serves deploys. It comes in two pull requests: the judgement of a story's pull request with `--dry-run` only, then the merge, documents and the lock of `new-worktree.sh`.
- Two changes that each pass can break each other. The second and fourth lines together are the full gate on the merged tree: the head must hold the newest `main`, and the check must be green on that head (D-42). The script reads `main` again just before it merges.
- The tests use a repository built inside the test and GitHub answers written by hand, marked provisional. The first real call is the merge of the next story's pull request.
- Only `gh api` over REST works for agents here, not `gh pr`.
- It changes `development/scripts/`, so Stephen merges it. Until then, “Before the merge script exists” applies.

## Out of scope
Checking that the plan was approved before the first code commit, which the reviewer does by checklist (FU-0003).
