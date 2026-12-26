# PLAT: The workspace root

Owns: the manifest, lints, the gate, CI, the worktree and merge scripts, the real check.

## Slice 1a

The story files are what counts. They were cut from the drafts in `development/plan.md` (D-40).

| Story | Outcome | Depends on |
| --- | --- | --- |
| [PLAT-0001](../stories/PLAT-0001-workspace-and-gate.md) | Workspace, lints and the gate | Nothing |
| [PLAT-0009](../stories/PLAT-0009-gate-checks.md) | The gate's checks on dependencies, secrets and scripts | PLAT-0001 |
| [PLAT-0002](../stories/PLAT-0002-backlog-lint.md) | Backlog lint and the readiness table | PLAT-0009 |
| [PLAT-0005](../stories/PLAT-0005-worktree-script.md) | The worktree script | PLAT-0009 |
| [PLAT-0006](../stories/PLAT-0006-scope-check.md) | The scope check | PLAT-0002 |
| [PLAT-0007](../stories/PLAT-0007-squash-message.md) | Review verdicts and the squash message | PLAT-0002 |
| [PLAT-0008](../stories/PLAT-0008-macos-build.md) | The macOS build in CI | APP-0001 |
| [PLAT-0004](../stories/PLAT-0004-merge-script.md) | The merge script | PLAT-0006, PLAT-0007 |
| [PLAT-0003](../stories/PLAT-0003-real-check.md) | The real check on Polyphony | SVC-0001 |

## Zoom 1: into a function

| Story | Outcome | Depends on |
| --- | --- | --- |
| [PLAT-0010](../stories/PLAT-0010-the-inside-of-565-on-polyphony.md) | The inside of real Functions on Polyphony, to check by hand | PLAT-0003, SVC-0008 |

## Later chunks

None yet.
