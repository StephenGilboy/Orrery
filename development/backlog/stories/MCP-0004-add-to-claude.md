---
id: MCP-0004
context: mcp
epic: MCP
title: Add Orrery to the Claude app
status: done
type: security
wave: 9
branch: story/MCP-0004-add-to-claude
model_tier: mid
paths:
  - "crates/mcp/**"
  - development/connect-claude.md
depends_on: [MCP-0001]
decisions: [D-43, D-52, D-56, D-72, D-99, D-100]
blocked_by_oq: []
acceptance:
  - "orrery-mcp check lists every gap at once, each with what to do: no settings file, one that doesn't parse, one without mcpServers, no entry for Orrery, an entry that starts another program or one that isn't there, `mcpServers`, `orrery` or another server's name twice, and anything in the entry but this program's full path and an empty `args` or `env`; it exits 0 only if there is none"
  - "With no entry yet, and one place for it, check prints the entry to paste, with the full path of the program that is running, and says where it goes in the file that is there, with a comma if something follows it; pasted there, the next check finds no gap. If there is no one place, it says what to put right first"
  - "check says how many other servers the file has, without a name"
  - "development/connect-claude.md has HUMAN-03's exact steps: build, copy the settings file with cp -p, which keeps it closed to others, paste, check, open the app again, see six tools, ask for one full part of a large Step, quit, check once more and only then delete the copy, and how to put the copy back; an older copy is never written over or put back unseen"
  - "The message of D-56 is in development/connect-claude.md word for word"
  - "Started with an argument it doesn't know, orrery-mcp says how it is used, and an error is one plain sentence"
security:
  - "Given any settings file, when check runs, then the file is byte for byte as it was, and so are its mode and its time of change"
  - "Given a settings file whose other entries hold keys, when check runs, then nothing it prints or logs holds a value or a name from them, whether or not the file parses, nor the command of an entry for Orrery that is wrong"
  - "Given a settings file that doesn't parse, when check runs, then it is left alone, and the line and column are told without the text that stands there"
  - "Given something else than an ordinary file at the settings' path, such as a pipe, when check runs, then it says so and ends"
tasks:
  - "check"
  - "The steps for HUMAN-03"
---

## Intent
Stephen adds Orrery to the Claude app in about five minutes, and nothing that was in the app's settings is lost or shown on the way.

## Interface
`orrery-mcp check`, beside `orrery-mcp` alone, which serves. The settings file is `~/Library/Application Support/Claude/claude_desktop_config.json`, with the servers under `mcpServers`.

## Notes
- **Whether Orrery has to write that file:** no. It is one entry of five lines, once. A program that writes it safely needs a copy, a write that is whole or not at all, and every other entry kept byte for byte; in the spike that was about half of the code (c58f07b, `spikes/mcp/src/steps.rs` and `settings.rs`). By hand the danger is a comma too many. The copy that is made first undoes that, and `check` finds it before the app is opened again. If the steps turn out to need more than that, the way back is in D-100, and then these lines come with it: every other entry stays byte for byte, a file that doesn't parse is left alone, and a write that is stopped never leaves half a file.
- `check` changes nothing, so it can be run at any time.
- The copy holds the same keys as the file. The steps say to delete it once the app shows six tools.
- FU-0022 has what the spike found. The app starts its servers when it is opened, so it has to be quit first and not only closed.
- `main` returns its error, so the app's log gets it in Rust's debug form: `Error: Custom { kind: Other, error: "the client did not start as MCP does" }`. This story changes `main.rs` anyway, so it says it in plain words.
- One review round, by a top reviewer, which looks at security too.

## Out of scope
The run against the real app (MCP-0003). Connecting Claude, which is Stephen's (HUMAN-03).
