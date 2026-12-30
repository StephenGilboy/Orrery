### D-208 What the merge script takes for reviewed [ENGINEERING 2026-12-30]

**Which story counts.** Two versions: the one on `main`, and the one in the first commit of the branch with the subject `backlog(<ID>): story updated from approved plan` in which the plan's last review is an APPROVE. A changed file passes if either names it. Nobody has reviewed that second version itself, only the plan it follows, so the script prints each file that it alone names, or that `main` has no story at all, and the code reviewer holds it against the plan.

**A file that nobody foresaw** passes if the last code review of the pull request, an APPROVE, names it under `#### Accepted outside the paths`, as ``- `path/of/file`: reason``. An item is one whole file. An owner path waits for Stephen all the same.

**What may follow an APPROVE.** On the head's way of first parents, only two kinds of commits:
- One that changes records alone: follow-ups, lessons, `development/learning/asks.md`, the State section of `orchestrator.md`, and in the story's notes "How it's tested", "Follow-ups", "What slowed me down", "Looking back", "Handoff" and "Code review". A review that is there stays word for word, with its lists. Only a whole new round may follow it. Whatever stands outside those sections is compared as it is written, with comments and headings, and the file is still there as a plain one: no link, no submodule, no program.
  In those sections and in each new round, every line has a form that can't be a heading of level 1 or 2 for a reader, wherever it stands: an empty line, a heading of level 3 or deeper, or text behind at most one list mark. Any other line is refused, though it may be harmless: a quotation with `>`, a line of `---`, a `# comment` in a code block. What the script takes for quoted gets no leave.
- A merge of a commit of `main` whose files are what git makes of the two by itself. Only the table in `readiness.md` may differ, since the gate refuses one that doesn't fit the stories.

This changes the sentence of D-42 on what may follow an APPROVE.

**What it can't see.** The script believes who a verdict says it is from. A pull request that was moved to `main` from another base can carry a check of the merge with that base. The script refuses to merge when it differs from the one on `main`, which catches a stale copy. A copy that was changed to skip this says what it likes, so it is started from a checkout of `main`.

*Why:* Tried on the pull requests up to #298. Of 210 that built something, 29 changed a file that no version of their story named. All were reviewed and sound. Of 202 with a review, about 40 had a commit after it that only wrote down the gate's result, which can't be known before. A file that is only mentioned somewhere in a review doesn't pass, since a finding names files too.

The rule on the form of a line replaced a list of forms to refuse, by the Orchestrator's ruling: three reviews in a row had found one more way to write a heading that `lib/verdicts.py` takes for text, and such a heading could stand for a section that was reviewed. Of some 18,600 lines in the open sections of all our notes, 18 have another form, three of them quoted here as examples of it.

*Way back:* Let nothing follow an APPROVE but the commit that records it and merges of `main`, and name every file in the story's `paths:`.
