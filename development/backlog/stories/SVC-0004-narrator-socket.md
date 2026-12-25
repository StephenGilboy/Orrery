---
id: SVC-0004
context: service
epic: SVC
title: The socket for the Narrator
status: done
type: security
wave: 7
branch: story/SVC-0004-narrator-socket
model_tier: top
paths:
  - crates/service/Cargo.toml
  - "crates/service/src/socket/**"
  - crates/service/tests/socket.rs
  - "crates/service/src/folder/**"
  - crates/service/tests/folder.rs
  - crates/service/src/api/queries/diff.rs
depends_on: [SVC-0005, MCP-0002]
decisions: [D-07, D-20, D-50, D-52, D-53, D-73, D-82, D-91, D-92, D-94, D-96]
blocked_by_oq: []
acceptance:
  - "Messages are one JSON value a line, and each of the six returns what the matching query or command of SVC-0005 or SVC-0003 returns; step gives the Step's Narration and Marker as well, and at most 20 MB of lines, with too_much for each File past that; the two that write return the Step alone"
  - "With no Pull request open each of the six is refused with nothing_open"
  - "A File without lines comes with its reason as the query gives it"
  - "The socket is bound only once its folder is seen to have mode 0700 and to belong to this user, and is itself made owner-only; a path too long for a socket on macOS is refused at start with an error that gives the path and the limit"
  - "Of two Orrerys started together exactly one listens, held by a lock on narrator.lock; the other says why and leaves the first undisturbed, on its exit as well. A socket file left by a crash is replaced, and one that something else has replaced is left alone at the end"
security:
  - "Given another program running as you, when it sends a message outside the six, such as marking a Step Understood or opening a Repository, or adds an unknown field to one of the six, then it is refused and nothing changes"
  - "Given a regular file or a symbolic link already at the socket's path, when the app starts, then it refuses to listen there, says why and leaves the file as it was"
  - "Given a line that does not parse or one longer than 64 KB, when it arrives, then an error goes back, the connection stays open and nothing changes; given a fifth connection while four are open, then it is told busy and closed, and a place that is let go can be taken again"
  - "Given Narration over 4,000 characters, a Step that does not exist or a Pull request that is not the open one, when it arrives, then it is refused and nothing changes"
  - "Given all six messages sent, and a thousand Narrations for one Step, when the fixture Repository is compared with its state before, then its files are byte-identical and the state file is under 1 MB"
  - "Given a data folder or a folder in it that belongs to somebody else, whatever its mode, when it is opened, then it is refused and not changed"
  - "Given a line that ends without a newline because its sender is gone, when it is a whole message, then nothing changes"
  - "Given Narration, a title and source text in messages and answers, when the log is read, then none of it is there"
tasks:
  - "Research"
  - "The message types"
  - "Listening, permissions and leftovers"
  - "Serving, with limits"
---

## Intent
The Narrator can do exactly six things, and any other program running as you can do no more. Your Understood marks are worth something only because nothing but the window can set them.

## Interface
The closed list: `pull_request`, `steps`, `step`, `function_source`, `set_narration` and `move_marker`. `step` asks the diff query with nothing hidden and three lines of context, and has no field to ask otherwise (D-73). The message types are public, because `mcp` uses them; the client is MCP-0001's.

## Notes
- Its review is two rounds and security-minded. `## Research` in the plan is required.
- Binding a Unix socket already lets others connect, before its own permissions can be set. That is why the folder is checked first. The lock is held for as long as the app listens, and only its holder removes a socket file.
- A macOS socket path holds at most 103 bytes. The path of D-52 is about 65 for a usual account name.
- 4,000 characters escaped as JSON come to at most 48,000 bytes, so the 64 KB limit never refuses Narration that the Core would accept.
- What stays open: any program running as you can do the six things. That is in the threat model's known gaps, and permissions can't close it.
- At trust boundary B3. Update `development/threat-model.md` from “must prove” to what was built.

## Out of scope
The tools Claude sees (MCP-0001). Starting and stopping with the app (APP-0005).
