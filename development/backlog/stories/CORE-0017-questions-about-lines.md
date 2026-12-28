---
id: CORE-0017
context: core
epic: CORE
title: Questions about lines
type: domain
wave: 32
branch: story/CORE-0017-questions-about-lines
model_tier: mid
paths:
  - "crates/core/src/walk/**"
  - "crates/core/tests/**"
  - "crates/service/**"
  - "GLOSSARY.md"
depends_on: [CORE-0016, IDX-0007, PLAT-0010, APP-0022, APP-0028, MCP-0008, MCP-0009]
decisions: [D-20, D-32, D-66, D-82, D-135, D-153, D-155]
blocked_by_oq: []
acceptance:
  - "A Question has a number, the Lines it is about, which are 1 to 200, and 1 to 2,000 characters of text, counted and refused as in D-82; it has an answer or none, of 1 to 4,000 characters with its writer's name and the flag that it was generated, which can't be false"
  - "A Question keeps a copy of the Annotations of its Step that share a line with it in the same File and on the same side, at most 8, as they stood when it was asked, with their writer's name and the flag that they were generated; the command to ask names the Step, and the Core takes them from its Narration, none if it has none, so whoever asks can't hand them in; a reply keeps those of the Question it replies to, not those of now"
  - "A Question can be a reply: its command has only the number of the Question before it and the text, it gets the same Lines, and is refused if that one has no answer, has a reply already or isn't there"
  - "Asking gives the next number of this Pull request, from 1, and a number is never given twice, also after its Question was removed"
  - "A Pull request has at most 100 Questions; asking one more is refused, and works again after one was removed"
  - "A second answer replaces the first, and is refused once there is a reply to it; a Question with a reply can't be removed before the reply is, so one command stays one event; an answer to a number that isn't there or was removed is refused and changes nothing"
  - "Questions stay when the Marker moves, when a Narration changes and when the Pull request opens with other Steps"
  - "Each event about a Question has the text of its subject, question and the number, so a later one replaces an earlier one; what the events add up to is the same whether the replaced ones are there or not"
  - "Everything is written as JSON and read back equal through the same checks, and no refusal holds a text that was handed in"
tasks:
  - "The Question and its answer"
  - "The events and the fold"
---

## Intent
What you ask about lines, and what Claude answers, has one set of rules in the Core. Stephen chose that the questions are built after all of Zoom 1 (D-155). So this story waits for the last ones of Zoom 1, though it uses nothing of them, and the other stories of the questions wait for this one.

## Interface
`Question` and the commands to ask, to answer and to remove, in `core_rules::walk`.

## Notes
- By D-82 an event replaces those before it with the same subject. So the event of an answer has the question in it, and the event of a removal has only the number and stays, which is how a number is never given twice.
- `service` has one `match` over the commands and refuses these until SVC-0013.
- Which command only the window may give is for the service to hold. The Core has no notion of who asks.

## Out of scope
Who may ask (SVC-0013). Notes for the backlog, the second part of D-135.
