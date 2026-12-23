# GIT: `crates/git`

Owns: reading a Repository.

## Slice 1a

The drafts are in `development/plan.md`, under “Slice 1a: the stories”. Each becomes a story file under `development/backlog/stories/` once it passes the ready test, and from then on the story file is what counts.

| Story | Intent | Depends on |
| --- | --- | --- |
| GIT-0001 | Read the Change set between two Commits without running anything, because every later step starts from it | CORE-0001 |
| GIT-0002 | Treat a merged Commit as a Pull request with a base, a number, a title and message sections, so no GitHub call is needed | GIT-0001 |
| GIT-0003 | Read a Commit’s tree and blobs and resolve a short id, because the Snapshot, the diff and the source view all read through it | CORE-0001 |

## Later chunks

A chunk is one outcome for one epic. It becomes one story or several when its milestone is broken down, after the gate before it has passed. Open questions are in `requirements/open-questions.md`.

### Milestone 1b: show what it reaches

| Chunk | Epic | Outcome | Known | Decide first |
| --- | --- | --- | --- | --- |
| Open pull requests | GIT | A pull request that is not merged yet can be opened | Needs the network, and a credential for a private repository | Open question 5 |
