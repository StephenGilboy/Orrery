# Handoff note

A session hands off when its job is done, or before it gets too big to run cheaply: past about 150,000 tokens of context, or 3 days old, whichever comes first (`AGENTS.md`, Sessions). It writes this note, asks for a fresh session to carry on, and ends. The next session starts from the repository and this note, not from memory.

**Where it goes.** A builder writes it under `## Handoff` at the end of the story's notes (`development/backlog/pr-notes/<ID>.md`), or of the plan if the build hasn't started; the merge message ignores that heading. The Orchestrator writes it in `development/orchestrator.md` State. Replace an older handoff rather than stacking them.

**What never goes in it.** The repository is public: no secret, token, email address, machine detail or private detail about a person.

Copy from here:

```markdown
## Handoff

Written <YYYY-MM-DD HH:MM UTC> by the <role> session for <ID or role>.

**Job.** <the one job this session had, in one sentence>

**Where it stands.**
- Branch and pull requests: <branch>, <#n (state), ...>
- Plan and reviews: <plan round and verdict; code review round and verdict per pull request>
- Last gate: <the result of `check.sh`, and the commit it ran on>
- Session size: <context tokens at the last reading, and the session's age in days>

**In flight.** <runs started, waits scheduled, asks of Stephen or another session, with where each answer will show up; or "nothing">

**Next steps.** <numbered, in order, each one a thing the next session can do without asking>

**Surprises and gotchas.** <what cost time and will again; or "none">
```
