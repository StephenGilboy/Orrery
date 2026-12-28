---
id: SVC-0011
context: service
epic: SVC
title: Views, Tours and where you are
type: security
wave: 21
branch: story/SVC-0011-views-tours-and-where-you-are
model_tier: top
paths:
  - "crates/service/**"
  - "crates/mcp/src/**"
  - "development/threat-model.md"
  - "development/review/abuse-cases.md"
depends_on: [CORE-0015, STO-0003, SVC-0009, SVC-0010, SVC-0004]
decisions: [D-20, D-50, D-53, D-82, D-92, D-95, D-96, D-139, D-161]
blocked_by_oq: []
acceptance:
  - "The three messages map, show_on_map and set_tour answer over the socket as D-139 says, each with the id of the Pull request"
  - "map gives where the window last said the user is, what is selected, before or after and the View that is shown; with a place it lists what stands there, and for a Function its steps with number, symbol, name and what happened to each"
  - "A View goes to the window as the newest one, and an older one that wasn't shown yet is gone; a Tour is kept, and is there after a restart"
  - "With no window that has said where the user is, map says so in place of a guess"
  - "A place that isn't on the map of the open Pull request, a step that its Function doesn't have, and a thing lit up that isn't on the floor of its place are refused, each with a reason of its own, and so is a message that is too long; nothing changes"
  - "A Tour that is kept but whose places can't all be found is shown without those Views, and says how many are missing"
security:
  - "Given a program that sends show_on_map or set_tour with the id of another Pull request, or with none, when it is answered, then it is refused and nothing changes"
  - "Given a program that sends Views without end, when the window is in use, then only the newest is held, memory doesn't grow and the other messages still answer"
  - "Given a place with a path that is in the checkout but not on the map, when it is asked for, then it is refused and no File is read"
  - "Given any of the three messages, when the log is read, then it holds neither the words nor the place"
tasks:
  - "Where you are"
  - "Views and Tours over the socket"
  - "What is kept"
---

## Intent
The Narrator can ask what you are looking at and put a View or a Tour in the window, and can do nothing else.

## Interface
Three messages in `service::socket`, and in the service a command for the window to say where the user is.

## Notes
**Not to be started yet.** By D-181 the review window is to have only the map of one Function, and Tours have places outside it. Stephen is asked whether Tours become a milestone of their own, with the map of the System as their place. If so, they are planned anew there.

At trust boundaries B4 and B5. Its review is two rounds and security-minded. Where you are is held in memory only. `mcp` lists all messages in one `match`, so it has to know the new ones to compile; its tools are MCP-0005's. Listing a Function's steps comes with SVC-0016.

## Out of scope
The tools (MCP-0005). Moving the camera (APP-0024).
