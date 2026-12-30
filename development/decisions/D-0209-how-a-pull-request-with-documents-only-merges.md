### D-209 How a pull request with documents only merges [ENGINEERING 2026-12-30]

**Which way it goes.** `<type>(<ID>): …` is judged as a part of its story. So is `docs(<ID>): …` when that story's notes hold a code review that `main` lacks. `docs: …`, and any other `docs(<ID>): …`, is judged as documents. Any other title is refused, and Stephen merges it.

**Documents** are `.md` files in the root, under `development/` or under `requirements/`, and `.png` files under `development/`. One other file, and the pull request is refused. An owner path waits for Stephen, with the message printed for him.

**Records alone need no review**: follow-ups, lessons, `development/learning/asks.md` and the State section of `orchestrator.md`. Anything else, such as a story, a decision, `AGENTS.md` or a line in a story's notes, needs the one lighter round of `AGENTS.md`. Its verdict stands in the pull request's description, as a `###` heading in the form of `development/review/reviewer-brief.md`, and covers the head by the rule of D-208.

**The message** is the title and the description, without the lines that our tools put around it. It has to have `What changed` and `Reviews`.

*Why:* The message of a story's part is built from its notes, and a State pull request has none (FU-0083). Most State pull requests change records alone, and by habit nobody reviewed them, though `AGENTS.md` asked for a round for each. A record decides nothing. A story does: its `paths:` on `main` are what the scope of the next pull request is judged by.

*Way back:* Ask for a verdict in every description, or let Stephen merge documents.
