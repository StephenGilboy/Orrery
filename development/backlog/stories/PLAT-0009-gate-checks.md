---
id: PLAT-0009
context: Platform
epic: PLAT
title: The gate's checks on dependencies, secrets and scripts
status: done
type: platform
wave: 1
branch: story/PLAT-0009-gate-checks
model_tier: mid
paths:
  - check.sh
  - "development/gate/**"
  - "development/scripts/tests/gate/**"
  - .github/workflows/check.yml
  - AGENTS.md
  - development/orchestrator.md
  - development/backlog/stories/PLAT-0004-merge-script.md
  - development/backlog/stories/PLAT-0006-scope-check.md
  - development/scripts/scoreboard.py
  - development/scripts/test_scoreboard.py
depends_on: [PLAT-0001]
decisions: [D-10, D-21, D-23, D-40, D-57, D-59, D-60, D-63, D-64]
blocked_by_oq: []
acceptance:
  - "check.sh exits non-zero and names the dependency when a version is not exact"
  - "check.sh exits non-zero and names the dependency when core gains a normal dependency other than serde and thiserror, or a dev-dependency other than those, serde_json and proptest"
  - "check.sh prints each step's name, time and result; a step that did not run shows as not checked, never as passed; the last line is OK, or FAILED with the step and the command that runs it alone; a run of one step says OK for that step only"
  - "check.sh runs development/scripts/test_scoreboard.py, every suite under development/scripts/tests/ and the tests of every manifest under spikes/; a failing one fails the gate by name, and a folder that does not exist yet is not a failure"
  - "check.sh runs the tests in doc comments, examples and benches, and fails on a manifest that switches a crate's tests off, on #[ignore], on a Python test file that no step runs and on an attribute that lifts a lint"
security:
  - "Given a commit on the branch that adds a fake private key or token, planted by the test, when check.sh runs, then the secret scan of every commit that HEAD reaches fails and names the file without printing the secret"
  - "Given a secret that one commit adds and a later one on the same branch removes, when check.sh runs, then the scan still fails"
  - "Given a secret that a merge commit adds, or in a binary file, or excused by a comment or a file in the checkout, when check.sh runs, then it still fails"
  - "Given a checkout without its full history, or a scan in which git fails, also silently or halfway, when check.sh runs, then it fails instead of finding nothing"
tasks:
  - "The dependency checks"
  - "The report"
  - "The runner for suites and spikes"
  - "The secret scan, as Polyphony's secrets step does it"
---

## Intent
The gate also stops a loose version, a rule crate that reaches outside, a secret and a broken script. It says plainly what it did not check.

## Interface
`check.sh` runs every step; `check.sh <step>` runs one.

## Notes
- Split from PLAT-0001, which held all of this and would have kept every other story waiting (D-40).
- Polyphony's secret scan is gitleaks. Here it comes from the project's own image, pinned by digest (D-64).
- The planted fakes are made when the test runs, in a repository the test builds, so that no string that looks like a secret is ever committed here. GitHub's own scanning would stop the push.
- The scan needs the branch's commits, so CI fetches enough history to reach `main`. PLAT-0001 left the checkout shallow, so its step in the workflow gets one more input.
- The CI token can only read, so no step may count on writing a comment or a label.
- It changes `check.sh`, so Stephen merges it.

## Out of scope
An advisory check of dependencies (FU-0001).
