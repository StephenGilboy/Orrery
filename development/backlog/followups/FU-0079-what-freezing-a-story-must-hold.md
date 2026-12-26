---
id: FU-0079
picked_up_by: "PLAT-0004"
status: "open"
---

`changed-scope.py` (PLAT-0006) trusts the story it is handed. The merge script picks it, and these points decide whether the check is worth anything:

- **The commit.** The story counts as it stood at the *first* commit on the branch with the subject `backlog(<ID>): story updated from approved plan` that comes after the commit recording the plan review's APPROVE. A branch could write a second one later, or one before the review.
- **A chain.** The second pull request of a story usually starts from `main` and has no such commit, so the story on `main` counts. Some builders keep one branch and take `main` in, and then the first pull request's commit is found again. Both came up in the history.
- **A path added later.** Of the 82 pull requests of stories merged up to #111, ten would have been refused: a file the story gained after its plan was approved or never named, a story split while it was built, or a dependency's setting in the workspace `Cargo.toml`. They were sound, so there has to be a way in, for instance the code review's APPROVE naming the file, as Polyphony does.
- **The facts.** The list comes from `git diff -z --name-only --no-renames`; without the last option a moved file shows only its new path. Both versions of `readiness.md` and of the workspace `Cargo.toml` are handed in when they changed.
- **Whose script.** It has to run as it is on `main`, since a pull request can change it.
- **Exit 1 without a line.** A `Cargo.toml` nested thousands of brackets deep stops the script with Python's own error: exit 1, and no line, not even for an owner path. The merge script must take that as a refusal, and any other exit code than 0 and 1 too.

The code review also found two cases that the script refuses and no test holds. They wait for the next change to its tests: an entry `docs**` in a story's `paths:`, and a list of changed files that ends in an empty name.
