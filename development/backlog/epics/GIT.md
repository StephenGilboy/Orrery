# GIT: `crates/git`

Owns: reading a Repository.

## Slice 1a

The story files are what counts. They were cut from the drafts in `development/plan.md` (D-40).

| Story | Outcome | Depends on |
| --- | --- | --- |
| [GIT-0003](../stories/GIT-0003-trees-and-blobs.md) | Opening a Repository, trees, blobs and short ids | CORE-0001 |
| [GIT-0001](../stories/GIT-0001-change-set.md) | The Change set between two Commits | GIT-0003 |
| [GIT-0002](../stories/GIT-0002-commit-as-pull-request.md) | A Commit resolved as a Pull request | GIT-0003 |

## Later chunks

A chunk is one outcome for one epic. It becomes one story or several when its milestone is broken down, after the gate before it has passed. Open questions are in `requirements/open-questions.md`.

### Milestone 1b: show what it reaches

| Chunk | Epic | Outcome | Known | Decide first |
| --- | --- | --- | --- | --- |
| Open pull requests | GIT | A pull request that is not merged yet can be opened | Needs the network, and a credential for a private repository | Open question 5 |
