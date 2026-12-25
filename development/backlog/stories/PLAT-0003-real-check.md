---
id: PLAT-0003
context: Platform
epic: PLAT
title: The real check on Polyphony
status: done
type: platform
wave: 5
branch: story/PLAT-0003-real-check
model_tier: mid
paths:
  - check-real.sh
  - crates/service/examples/real/
depends_on: [SVC-0001]
decisions: [D-08, D-22, D-24, D-46, D-47, D-65, D-90]
blocked_by_oq: []
acceptance:
  - "Opening Commit bafd109 gives 10 Files, 184 lines added and 35 removed, in three Steps"
  - "Code has 1 File, +10 and -14; tests have 5 Files, +76 and -18; paper trail has 4 Files, +98 and -3"
  - "In crates/counterpoint/src/calls.rs, claims_for_routed is a body change and BoundMotifs::claims_for_call is doc only; with one body change in entry_points.rs, and three Functions added and two removed in calls_behaviour.rs, that makes eight Function changes and eight marked Blocks"
  - "The Snapshot has 32 Packages and the root: the 11 crates under crates/, and the 11 npm packages and 10 Workers under edge/"
  - "Four Packages are Changed: counterpoint, counterpoint-wasm, @polyphony/counterpoint and the root"
  - "It prints cold and warm indexing times for the checkout of 3,566 Files, and each stage's time"
  - "Opening Commit ca4d0d5b, pull request #64, gives 104 Files, 9,771 lines added and 273 removed (code 64, tests 34, paper trail 6), and prints each stage's time"
  - "Opening Commit 58111b8b, pull request #538, gives 64 Files, 1,528 lines added and 341 removed (code 39, tests 18, paper trail 7), and prints each stage's time"
  - "Without the path to a checkout, on a bare clone, or on a clone that lacks a Commit, it stops and says what is missing"
tasks:
  - "The program that opens the three Pull requests and compares"
  - "check-real.sh with its checks up front"
---

## Intent
The built fixtures show that the code does what we think Polyphony looks like. This run on the real checkout finds what they hid, before Stephen does.

## Interface
`check-real.sh <path to a full clone of Polyphony>`. It runs an example of the crate `service`, which gets the path as its argument (D-90).

## Notes
- The builder runs it on a full clone and puts the output in the notes. It never runs in CI.
- The six manifests that are not Packages: the workspace root `edge/package.json`, the `package.json` under `development/scripts/lib/bootstrap/` and under `development/templates/motif/worker/`, the two spikes under `infra/`, and the virtual workspace in the root `Cargo.toml`.
- The six in the tests: `given_bound_motifs_when_routing_and_issuing_claims_then_counterpoints_call_rules_apply` has a new body; two tests were renamed, so each counts as one removed and one added (D-47); and one is new, `given_a_token_with_a_read_and_a_write_scope_when_claims_are_built_for_a_read_tool_then_a_write_tool_refuses_them`. A test inside `proptest!` changed as well: code inside a macro is not seen, and its lines stay with the File. So do the changes in the three TypeScript test Files, whose tests are calls and not Functions.
- There is no pass mark for the times yet. These first numbers set one.
- #64 is one of Polyphony's largest pull requests. Its totals come from `git diff --numstat` and D-16's rules. It is there to show what a big one costs, and how many Steps and Blocks it makes: put both numbers in the notes.
- #538 was suggested by Stephen, and lies between #565 and #64 in size. Its Files are of many sorts, such as TypeScript, `.mjs`, shell, Terraform and JSON; only 19 of its 39 code Files are TypeScript. Its totals come from the same two sources as those of #64. A first run of the code in `crates/git` gave the same Files and line counts as git.
- Compare Hunks with plain `git diff`, not with `git diff -U0`. Without context git leaves the equal end of two texts out of its search, and then 35 of 16,860 Files of Polyphony have a Hunk elsewhere (GIT-0001's notes).
- Any line that fails is a gap in the fixtures. It becomes a fixture first, then a fix, in the story file of the crate at fault.

## Out of scope
Fixing what it finds in another crate.
