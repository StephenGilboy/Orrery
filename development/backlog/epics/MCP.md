# MCP: `crates/mcp`

Owns: the local server for the Narrator.

## Slice 1a

The drafts are in `development/plan.md`, under “Slice 1a: the stories”. Each becomes a story file under `development/backlog/stories/` once it passes the ready test, and from then on the story file is what counts.

| Story | Intent | Depends on |
| --- | --- | --- |
| MCP-0001 | Let the Claude app read the open Pull request and write Narration, through that socket | SVC-0004 |

## Later chunks

A chunk is one outcome for one epic. It becomes one story or several when its milestone is broken down, after the gate before it has passed. Open questions are in `requirements/open-questions.md`.

### Milestone 1b: show what it reaches

| Chunk | Epic | Outcome | Known | Decide first |
| --- | --- | --- | --- | --- |
| Reach for the Narrator | MCP | The Narrator can read what a Step reaches | The six tools of slice 1a are the pattern | Whether it is a seventh tool or part of `step`. The Orchestrator decides |

### Milestone 4: request walkthrough, and Town

| Chunk | Epic | Outcome | Known | Decide first |
| --- | --- | --- | --- | --- |
| Tools for a Path | MCP | The Narrator can read a Path and narrate its Stops | The six tools of slice 1a are the pattern | Nothing |
