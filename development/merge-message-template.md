# Squash commit message

Every pull request becomes one commit on `main`. This is what its title and description must hold; `.github/pull_request_template.md` starts every one with it. `development/scripts/build-merge-message.py` builds the message from the story's files (D-110), and once PLAT-0004 has merged, the merge script uses it. Until then the author fills in the description, and GitHub makes it the squash message: the repository allows squash merging only, and its default message is the pull request's title and description. Wrap the body at 72 characters. Leave out a section only where it says so; never leave one empty.

```text
<type>(<ID>): <story title> (#<PR>)

Intent
<the story's intent in one to three sentences>

What changed
- <each meaningful change, in Glossary words>

Why
<the reasoning a future reader needs; alternatives rejected>

Decisions: <D-nn, ...; new entries marked "new">
Deviations from the story: <what changed from the story text and why, or "none">

Security
- <each security: scenario covered, or "not at a trust boundary">
Research: <sources that shaped this, with dates, or "not a security story">

Tests
<the behaviours now pinned down; property tests; anything not tested and why>

Reviews
Plan review: <APPROVE in round n, by tier, at commit>
Code review: <APPROVE in round n, by tier, at commit>
Not checked: <what the code reviewer could not verify, or "nothing">

Follow-ups: <FU-nnnn, ...> or none
Surprises: <one line each, or none>

Story: development/backlog/stories/<ID>-<slug>.md
Plan: development/backlog/plans/<ID>.md
Notes: development/backlog/pr-notes/<ID>.md
PR: #<PR>

<trailers: Co-Authored-By, Claude-Session>
```

Where each part comes from:

| Part | Source |
| --- | --- |
| Intent | the story's `## Intent` |
| What changed, Why, Deviations, Tests, Surprises | the notes' `## What was built`, `## Why`, `## Deviations from the approved plan`, `## How it's tested`, `## Surprises` |
| Decisions | the story's `decisions:` plus each decision file the pull request adds, marked "new" |
| Security | the story's `security:` lines |
| Research | the plan's `## Research` |
| Reviews | the last verdict line in the plan's `## Plan review` and in the notes' `## Code review`; Not checked from the `#### Not checked` list under that last code review round |
| Follow-ups | the numbers in the notes' `## Follow-ups` |
| Subject | the title's `<type>`, the story's id and title, the pull request's number |
| Trailers | the `Co-Authored-By` and `Claude-Session` lines of the branch's commits, as they are |

Rules:
- Subject at most 72 characters. Shorten the title, never the id. `type` is the story's main kind of change: feat, fix, refactor, docs, chore, test.
- A pull request that isn't a story: subject `<type>: <what> (#<PR>)`; leave out Intent, Deviations, the plan review line and the Story, Plan and Notes links; keep the rest.
- A story in several pull requests has one notes file that grows. Each message leaves out the paragraphs and list items that the notes on `main` have word for word under the same heading, so in a later part each item has to make sense without the ones before it. A line that ends in a colon stays when an item below it is new. Below the Intent it says that it is a part, which one by the pull request's title, and whether the story is done, and Security is headed "for the whole story". With nothing new, What changed is refused, Why and Tests stand whole, and Deviations and Surprises say "none new".
- One merged before PLAT-0004 says under Reviews that it was merged without the script.
- `## Looking back` and `## Handoff` in the notes are never copied into the message.
- Nothing private: no secrets, email addresses or personal details (D-29). The script refuses an email address or a session link anywhere in the story, plan or notes. The trailers are the one place for them.
