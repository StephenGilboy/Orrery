# MCP: `crates/mcp`

Owns: the local server for the Narrator.

## Slice 1a

The story files are what counts. They were cut from the drafts in `development/plan.md` (D-40), and MCP-0004 was split from MCP-0001 later (D-100).

| Story | Outcome | Depends on |
| --- | --- | --- |
| [MCP-0002](../stories/MCP-0002-claude-app-spike.md) | Spike: one tool called from the Claude app | PLAT-0009 |
| [MCP-0001](../stories/MCP-0001-local-server.md) | The local server for the Claude app | SVC-0004, MCP-0002 |
| [MCP-0004](../stories/MCP-0004-add-to-claude.md) | Add Orrery to the Claude app | MCP-0001 |
| [MCP-0003](../stories/MCP-0003-real-rehearsal.md) | The local server against the running app | MCP-0004, APP-0005 |

## Later chunks

A chunk is one outcome for one epic. It becomes one story or several when its milestone is broken down, after the gate before it has passed. Open questions are in `requirements/open-questions.md`.

### Zoom 1: into a function

| Story | Outcome | Depends on |
| --- | --- | --- |
| [MCP-0006](../stories/MCP-0006-claude-writes-annotations.md) | Claude writes Annotations with an explanation | SVC-0012, MCP-0003 |
| [MCP-0007](../stories/MCP-0007-claude-listens-and-answers.md) | Claude listens and answers | MCP-0006, SVC-0013 |
| [MCP-0008](../stories/MCP-0008-what-claude-is-told.md) | Claude has the same names for the Steps as you, and hears the same about what is missing (D-156) | CORE-0018, MCP-0006, APP-0016 |
| [MCP-0009](../stories/MCP-0009-claude-explains-a-function.md) | Claude explains the steps of a Function (D-185) | SVC-0016, SVC-0018, MCP-0006 |

### Milestone 1b: show what it reaches

| Chunk | Epic | Outcome | Known | Decide first |
| --- | --- | --- | --- | --- |
| Reach for the Narrator | MCP | The Narrator can read what a Step reaches | The six tools of slice 1a are the pattern | Whether it is a seventh tool or part of `step`. The Orchestrator decides |

### Tours: Claude shows you around

| Story | Outcome | Depends on |
| --- | --- | --- |
| [MCP-0005](../stories/MCP-0005-claude-moves-the-map.md) | Three tools: read the map, show a View, leave a Tour | APP-0024, MCP-0003 |

### Milestone 4: request walkthrough

| Chunk | Epic | Outcome | Known | Decide first |
| --- | --- | --- | --- | --- |
| Tools for a Path | MCP | The Narrator can read a Path and narrate its Stops | The six tools of slice 1a are the pattern | Nothing |
