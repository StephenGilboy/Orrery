---
id: PLAT-0006
context: Platform
epic: PLAT
title: The scope check
status: done
type: platform
wave: 3
branch: story/PLAT-0006-scope-check
model_tier: mid
paths:
  - development/scripts/changed-scope.py
  - "development/scripts/tests/scope/**"
  - development/scripts/scoreboard.py
  - development/scripts/test_scoreboard.py
  - development/scripts/lib/repo_paths.py
  - development/scripts/lib/readiness.py
  - development/scripts/backlog-lint.py
  - "development/scripts/tests/backlog-lint/**"
  - development/backlog/STORY-TEMPLATE.md
  - AGENTS.md
depends_on: [PLAT-0002]
decisions: [D-33, D-39, D-40, D-41, D-60, D-63, D-69, D-93, D-107]
blocked_by_oq: []
acceptance:
  - "Given a story and a list of changed files, it exits 1 and names each file outside the story's paths; a renamed file counts at both its paths"
  - "The files of D-39 and D-60 pass: the story's own file, plan and notes, any follow-up, lesson and engineering decision file, GLOSSARY.md and development/threat-model.md"
  - "Cargo.lock and the workspace Cargo.toml pass when a crate's Cargo.toml inside the paths changed, and are refused otherwise, unless the story's paths name them"
  - "readiness.md passes when the story's file changed and only the text between its markers differs, and is refused otherwise, unless the story's paths name it"
  - "It lists separately every changed owner path: requirements/, .github/, check.sh, development/scripts/, development/gate/, clippy.toml, rust-toolchain.toml and a changed lint table of the workspace Cargo.toml (D-63, D-69), also when the story's paths name it"
  - "An entry of a story's paths is a file or a folder, folder/**; the lint and this script refuse any other"
  - "The scoreboard and this script read one list of owner paths, and the scoreboard counts a story as done by its status field"
  - "The lint refuses a title that holds a marker of the readiness table, and an id that stands twice in depends_on"
security:
  - "Given a changed path that holds a glob character or differs from an allowed one only in case, when it is checked, then it is refused"
  - "Given a branch that widens its own paths after the commit that applies the approved plan, when it is checked, then the paths as they stood at that commit, which the caller hands in, are used and the added files are refused"
  - "Given no changed path, or a list that was cut off, when it is checked, then it exits 2 and never passes"
tasks:
  - "Port changed-scope.py without the merge lane"
  - "The D-39 list and the owner paths"
  - "The three points of FU-0061 and the form of paths in the lint"
---

## Intent
A pull request changes only what its story said it would. A builder that strays, or an agent that was steered, is stopped by a script and not by a tired reader.

## Interface
`changed-scope.py --story FILE --story-id ID [--readiness BEFORE AFTER] [--manifest BEFORE AFTER]`, changed paths on standard input, each ended by a zero byte, as `git diff -z --name-only --no-renames` prints them. It is given the frozen story by its caller, PLAT-0004, and both versions of `readiness.md` and of the workspace `Cargo.toml` when they changed.

It prints one line for each finding: `story: why`, `outside: PATH: why` and `owner: PATH`. Exit 1 with any `story` or `outside` line, 0 with none, also when there are `owner` lines, and 2 on bad usage.

## Notes
- The workspace `Cargo.toml` is an owner path only when a `[workspace.lints]` table differs between the two sides, since any story may add a dependency there (D-39, D-63). Without both versions it counts as one.
- Build only the refusals above. Polyphony's `changed-scope.py`, 226 lines with 168 of tests, is where the reasons are. No story uses a glob but `folder/**`, so its matcher was not ported. This one reads front matter through PLAT-0002's reader. One pull request.
- The commit that applies the approved plan is `backlog(<ID>): story updated from approved plan`. With no such commit, the story as it is on `main` counts.
- The scoreboard has a list of the owner paths of its own, `OWNER_PATHS`, which lacks `rust-toolchain.toml` (D-69). Both now read the list in `lib/repo_paths.py`.
- It takes FU-0061. What PLAT-0004 must do when it freezes a story is in FU-0079.
- It changes `development/scripts/`, so Stephen merges it.

## Out of scope
Reading GitHub, and merging (PLAT-0004).
