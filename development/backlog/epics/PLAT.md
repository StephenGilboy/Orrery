# PLAT: The workspace root

Owns: the manifest, lints, the gate, CI, the worktree and merge scripts, the real check.

## Slice 1a

The drafts are in `development/plan.md`, under “Slice 1a: the stories”. Each becomes a story file under `development/backlog/stories/` once it passes the ready test, and from then on the story file is what counts.

| Story | Intent | Depends on |
| --- | --- | --- |
| PLAT-0001 | Give every later story one workspace and one gate, so a rule is enforced the same way locally and in CI | Nothing |
| PLAT-0002 | Port Polyphony’s worktree script and backlog lint, so story files are checked by a script | PLAT-0001 |
| PLAT-0004 | Port Polyphony’s merge script, so merges are checked by a script and not by hand | PLAT-0002 |
| PLAT-0003 | Check the whole chain against real Polyphony at #565, to find what the built fixtures hid | SVC-0001 |

## Later chunks

None yet.
