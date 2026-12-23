---
id: PLAT-0008
context: Platform
epic: PLAT
title: The macOS build in CI
type: platform
wave: 3
branch: story/PLAT-0008-macos-build
model_tier: mid
paths:
  - ".github/workflows/macos.yml"
  - "development/scripts/tests/gate/**"
depends_on: [APP-0001]
decisions: [D-18, D-23, D-40]
blocked_by_oq: []
acceptance:
  - "On a pull request, a job on a standard GitHub macOS runner on Apple Silicon builds the whole workspace, the app and the server for the Narrator included"
  - "A change that builds on Linux and not on macOS turns the job red; the notes link the run that showed it"
  - "A test reads the workflow and fails if it names a runner that is not a standard one, or has a permission beyond reading the contents"
  - "The test of PLAT-0001 that allows no build step besides check.sh allows this one build in this one workflow, and still fails on any other"
tasks:
  - "The workflow"
  - "The change to PLAT-0001's test"
---

## Intent
The app runs on macOS and the gate runs on Linux. Building on macOS in CI finds a break when it is made, not weeks later on Stephen's machine.

## Notes
- Standard runners, macOS on Apple Silicon included, are “free and unlimited on public repositories” ([GitHub's runner reference](https://docs.github.com/en/actions/reference/runners/github-hosted-runners), read Dec 23, 2026). Larger runners are billed, so none may be named (D-23).
- For the second line, push the break to the branch, keep the link to the red run, then take it out.
- It changes `.github/`, so Stephen merges it. Whether the rule on `main` also requires this job is his, with HUMAN-05.

## Out of scope
Running tests on macOS: stored images are compared in the pinned container only.
