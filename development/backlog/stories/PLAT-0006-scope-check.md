---
id: PLAT-0006
context: Platform
epic: PLAT
title: The scope check
type: platform
wave: 3
branch: story/PLAT-0006-scope-check
model_tier: mid
paths:
  - development/scripts/changed-scope.py
  - "development/scripts/tests/scope/**"
  - development/scripts/scoreboard.py
  - development/scripts/test_scoreboard.py
depends_on: [PLAT-0002]
decisions: [D-33, D-39, D-40, D-41, D-60, D-63, D-69]
blocked_by_oq: []
acceptance:
  - "Given a story and a list of changed files, it exits 1 and names each file outside the story's paths; a renamed file counts at both its paths"
  - "The files of D-39 and D-60 pass: the story's own file, plan and notes, any follow-up, lesson and engineering decision file, GLOSSARY.md and development/threat-model.md"
  - "Cargo.lock and the workspace Cargo.toml pass when a crate's Cargo.toml inside the paths changed, and are refused otherwise"
  - "readiness.md passes when the story's file changed and only the text between its markers differs, and is refused otherwise"
  - "It lists separately every changed owner path: requirements/, .github/, check.sh, development/scripts/, development/gate/, clippy.toml, rust-toolchain.toml and a changed lint table of the workspace Cargo.toml (D-63, D-69), also when the story's paths name it"
security:
  - "Given a changed path that holds a glob character or differs from an allowed one only in case, when it is checked, then it is refused"
  - "Given a branch that widens its own paths after the commit that applies the approved plan, when it is checked, then the paths as they stood at that commit are used and the added files are refused"
tasks:
  - "Port changed-scope.py without the merge lane"
  - "The D-39 list and the owner paths"
---

## Intent
A pull request changes only what its story said it would. A builder that strays, or an agent that was steered, is stopped by a script and not by a tired reader.

## Interface
`changed-scope.py --story FILE --story-id ID`, changed paths on standard input separated by zero bytes. It is given the frozen story by its caller, PLAT-0004.

## Notes
- The workspace `Cargo.toml` is an owner path only when a `[workspace.lints]` table differs between the two sides, since any story may add a dependency there (D-39, D-63). The caller hands in both versions of the file.
- Build only the refusals above. Polyphony's `changed-scope.py`, 226 lines with 168 of tests, is where the reasons are. This one reads front matter through PLAT-0002's reader. One pull request.
- The commit that applies the approved plan is `backlog(<ID>): story updated from approved plan`. With no such commit, the story as it is on `main` counts.
- The scoreboard has a list of the owner paths of its own, `OWNER_PATHS`, which lacks `rust-toolchain.toml` (D-69). Add it there, with a test.
- It changes `development/scripts/`, so Stephen merges it.

## Out of scope
Reading GitHub, and merging (PLAT-0004).
