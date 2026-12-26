---
title: Test a change of state in one window that goes through the states, not in a new one for each
happened: 2026-12-26
basis: measured
themes: [testing]
applies_when: something on the screen follows a state that moves on, and the tests start afresh in each state
evidence: ["https://github.com/StephenGilboy/Orrery/pull/131", "https://github.com/StephenGilboy/Orrery/pull/134", "development/backlog/pr-notes/APP-0010.md"]
---

## What happened
The map shows which Blocks belong to the current Step. The tests asked for that by name in all three Steps of Polyphony's #565, each in a new window. The reviewer let the move to another Step keep the number of the one before: every Block of Step 2 then had a 1, and no test failed. In the next pull request the same gap came back for the fill of a Block, though the notes of the first review had just named it.

## What we learned
A new window for each state tests how a state is made, not how one follows another. What is kept from before the move is only seen in a window that has moved, best in one that also goes back. More states tested one by one didn't help.

## What changed because of it
Both tests now lead one window from Step to Step. No rule is changed, since both reviews found it with a mutation as they should.
