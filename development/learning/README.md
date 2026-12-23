# How Orrery learns

We write down what we learn, measure what we do, and stop at every milestone to look back. Most of it costs a builder nothing extra: the numbers come from git, GitHub and the notes a story already has.

| Part | Where | Who writes it, and when |
| --- | --- | --- |
| Lessons | `lessons/`, one file each | Anyone, in the pull request where they learned it |
| Looking back | `## Looking back` in a story's notes | The builder, one to three lines, before the session ends |
| Asks | `asks.md` | The Orchestrator, each time Stephen is asked for something that isn't a pull request |
| Scoreboard | Printed by `development/scripts/scoreboard.py`, never saved, so it is never stale | The Orchestrator runs it at every pause and pastes it into each retrospective |
| Retrospective | `retros/<milestone>.md` | The Orchestrator with Stephen, after a milestone's gate and before the next milestone is planned |

## Lessons

Write one when something surprised you and the next person would want to know. Copy `lessons/TEMPLATE.md` to a short name that says the lesson, like `keep-a-pull-request-in-draft-until-its-review-is-done.md`. There is no number to ask for, and two people never edit the same file.

A reviewer commits only its verdict, so it puts a lesson under the verdict and the builder adds the file.

A lesson says what happened, what we learned and **what changed because of it**: a rule, a test, a story, or "nothing yet" with the reason. A lesson that changes nothing is only a diary entry.

The rules agents follow stay in `AGENTS.md`, the briefs and the checklists. A lesson is the reason behind a rule, not a second place to look for one. When a lesson turns out to be wrong, write a new one that names it, and add one line to the old one that points there.

**From other projects.** Stephen keeps lessons from his projects in the Repertoire on his MCP server. Search it when planning a milestone or a story in new territory. Before adopting one, look for the problem here first: a rule whose problem we don't have is only extra work.

**To other projects.** Lessons use the Repertoire's fields, so one can be shared by copying it. Nothing is sent there until Stephen says so for that lesson.

## Measures

`python3 development/scripts/scoreboard.py` prints one page. The first section is now: what is merged, in flight and waiting on Stephen. The second can be limited to a milestone with `--since` and `--until`. The last, slowdowns, follow-ups and lessons, always counts from the start. It covers:

- how long finished work waits, how big pull requests are, and how often CI fails, from GitHub;
- how often a plan or the code is approved the first time, and the agent sessions stories used, from the verdict lines in plans and notes. Every review round is one session and every reviewed plan is one builder. It is a minimum: handoffs, the Orchestrator and work that isn't a story are not in it;
- how often Stephen was asked for something, from `asks.md`;
- how many stories had something slow them down, from their notes.

Anything it could not read says "not checked". A number is there to start a question at the retrospective, never to grade an agent, so none has a target. A measure that nobody has used after two retrospectives is removed.

## Retrospectives

1. When the milestone's gate has been tried, the Orchestrator copies `retros/TEMPLATE.md` to `retros/<milestone>.md`, runs the scoreboard for that period and pastes it in.
2. It fills in the agents' side from the notes: `What slowed me down`, counted, and `Looking back`, quoted. An agent's session has ended by then, which is why the builder writes those lines while it still knows.
3. It asks Stephen the three questions in the template, together in one message. He can answer in one line or skip any of them.
4. Together they pick **at most three changes**. Each becomes a follow-up, a story or an edit to a rule, with the number or sign that will show whether it worked.
5. The next retrospective starts by checking those changes.

A gate that did not pass gets a retrospective too.

## This repository is public

No secrets, email addresses or private details, and nothing from another project that isn't already public. Stephen's answers go in only after he has seen the exact text.
