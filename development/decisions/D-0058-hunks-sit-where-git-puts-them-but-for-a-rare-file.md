### D-58 Hunks sit where git puts them, but for a rare File [ENGINEERING 2026-12-23]

The Change set uses gitoxide's Myers diff with its slider heuristics, git's own way of placing a Hunk that could sit in more than one place. A rare File may still differ from `git diff`, and that is accepted. A File where the lines themselves would be wrong, that is, where base plus Hunks does not give head, is not.

*Why:* Placement decides which Function a line belongs to. Compared with git over 400 Commits of Polyphony on Dec 23, 2026, 6,784 File diffs: the plain diff placed 844 elsewhere, one of them in #565, and this one 11. Two Files differ in their totals, by one line each way: `render-markdown.ts` at `b6c1bb6d` and `orchestrator.md` at `ec70ece1`. Git itself can't be started to settle it (D-35).

*Way back:* Another diff library behind the same story, if a File that matters is placed wrongly.
