---
id: MCP-0003
context: mcp
epic: MCP
title: The local server against the running app
status: done
type: shell
wave: 12
branch: story/MCP-0003-real-rehearsal
model_tier: mid
paths:
  - "development/rehearsal/**"
  - development/connect-claude.md
depends_on: [MCP-0004, APP-0005]
decisions: [D-07, D-20, D-43, D-52, D-53, D-56]
blocked_by_oq: []
acceptance:
  - "On the Mac mini, with the app open at #565, rehearse.py starts the built server, lists its six tools and calls each one; it exits 0 only if every answer holds the values written in it, such as 10 Files, three Steps and the source of claims_for_routed"
  - "It writes a Narration for each of the three Steps and moves the Marker to Step 2, and the state file and the answers of the server have both within a second. The notes say that the window itself was not seen there"
  - "On Linux, on a test screen in a container with the real program at the same commit and #565 open, the same rehearse.py exits 0, and the window shows both within a second with no key pressed; a screenshot of the Orrery window alone is in the notes"
  - "With the app stopped every tool says The app is not running, and once it is started again the same server answers and the Narration is still there: on the Mac mini after a kill, and on Linux after the window is closed too"
  - "With #538 open, the script reads each of its Steps to the last part, and the lines are those of git diff; two calls at once and two servers at once are answered"
  - "The run uses a data folder of its own, and the one Stephen will use is as it was before"
  - "The message in development/connect-claude.md and the one the window shows are D-56's, word for word"
  - "An agent has followed development/connect-claude.md up to the step in the Claude app, and the command it puts in the app's settings starts the server"
tasks:
  - "rehearse.py"
  - "The run on the Mac mini"
  - "The run on a Linux test screen"
  - "Corrections to connect-claude.md"
---

## Intent
The real server meets the real app before Stephen does. What an agent can find, Stephen should not have to.

## Interface
`python3 -I development/rehearsal/rehearse.py --server <path> --data-folder <path> [--pull-request 565|538] [--restart]`, with the app already started on the same data folder. With `--restart` it asks for the app to be stopped and started again, and goes on with the same server.

## Notes
- Until here the server was tested against a socket made by its own test, and the app against messages from its own. This story is the first time the two meet.
- It is a Python script with no dependency, speaking MCP's JSON over the server's standard input and output. The process ban does not cover it, and it runs by hand, not in the gate.
- The other data folder is named by the variable `ORRERY_DATA_FOLDER` (D-52), so the rehearsal's Narration never shows up in Stephen's walk.
- The agent on the Mac mini may start and stop the app, but may neither see its window nor drive it, and doesn't ask for that right. So the window is looked at on Linux, with Xvfb, a window manager and a software Vulkan driver, where the test of a9adaaa was made. That Stephen sees it on the Mac is left to HUMAN-03, and FU-0080 lists what nobody has tried there.
- Neither run can use the folder chooser. Both write the checkout and #565's two commits into `recent.json` of their own data folder, and the program opens them at the start (D-106).
- A regular quit on the Mac, Cmd-Q or the red button, takes the socket's file away; a kill leaves it, and the next start replaces it (D-106). Only the kill can be tried there; the other two are left to HUMAN-03 as well.
- Any line that fails is a gap in a fixture. It becomes a fixture first, then a fix, in the story file of the crate at fault.
- HUMAN-03 comes after this has merged, and HUMAN-04 after that and PLAT-0003.

## Out of scope
The Claude app itself (HUMAN-03).
