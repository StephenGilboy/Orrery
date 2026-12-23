### D-NEXT Lessons, measures and a retrospective at each milestone [ENGINEERING 2026-12-23]

Stephen asked for lessons learned, measurement and retrospectives. They live in `development/learning/`, and its README says how they work. Lessons are one file each with no number. Agent sessions are counted from the review verdicts already in plans and notes, and pull requests from GitHub, so only the asks that aren't pull requests are written down by hand, in `asks.md`. `development/scripts/scoreboard.py` puts it on one page. A story's notes gain one heading, `## Looking back`. After a milestone's gate there is a retrospective, and the next milestone is planned after it. A story may always add a lesson file, which extends the list in D-39.

*Why:* The plan calls for a ledger and a scoreboard and gives them no file. A ledger that each session fills in would be forgotten, and a list everyone appends to makes pull requests conflict. A builder's session has ended by the time of the retrospective, so what it thought has to be in its notes.

*Way back:* Delete `development/learning/`, the script and its test, and the lines in `AGENTS.md` and `development/orchestrator.md` that name them.
