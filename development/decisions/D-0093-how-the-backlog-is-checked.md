### D-93 How the backlog is checked [ENGINEERING 2026-12-25]

`check.sh` runs `development/scripts/backlog-lint.py` as its second step. It refuses a story file with a wrong field, a dependency on no story, a decision without a file, a number used twice, a loop of dependencies, and a readiness table that says something else than the stories. `--write` makes the table from the stories, so nobody edits it by hand.

A story's front matter holds only `key: text`, `key: "text"`, `key: [a, b]`, and `key:` with `  - item` lines below it. The reader, `development/scripts/lib/front_matter.py`, refuses everything else with its line, also what YAML allows, such as a comment. Every value is text or a list of texts. The scripts that read stories later use the same reader.

`blocked_by_oq` stays `[]`, because a chunk that waits for an open question gets no stories yet (`requirements/open-questions.md`).

*Why:* The backlog grew to 41 stories by hand, and a builder starts from what a story says. A strict reader can't read a file in another way than its author meant. A YAML library accepts far more, says nothing of a key written twice, and is not part of Python.

*Way back:* A YAML library in the gate's image, once stories need more than this. Take the step out of `check.sh` to stop checking.
