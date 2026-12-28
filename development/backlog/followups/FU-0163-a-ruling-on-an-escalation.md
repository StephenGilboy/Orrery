---
id: FU-0163
picked_up_by: "PLAT-0004"
status: "open"
---

`development/scripts/build-merge-message.py` takes a plan only if the last verdict under `## Plan review` is an APPROVE by a reviewer's tier. When a plan review ends in ESCALATE and the Orchestrator rules on it without another review, no form says so: `### Amendment, round <n>: ...` is a reviewer's verdict too, and the message would call it `APPROVE in round 3 of the amendment, by mid tier`, which isn't what happened. APP-0013 is the first such plan. Its ruling stands there as text, and the script refuses the plan.

What settles it: a form of its own for a ruling, with the round that it answers, the date and the commit of the plan that it approves, and a message that says `ESCALATE in round 3, by mid tier; the Orchestrator ruled`. A ruling counts only right after an ESCALATE. The form goes into `development/review/reviewer-brief.md`, and the reading and its tests into `development/scripts/`, so Stephen merges it. Until then such a story is merged by hand.
