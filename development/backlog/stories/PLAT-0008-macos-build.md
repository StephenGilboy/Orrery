---
id: PLAT-0008
context: Platform
epic: PLAT
title: The macOS build in CI
status: done
type: platform
wave: 3
branch: story/PLAT-0008-macos-build
model_tier: mid
paths:
  - ".github/workflows/macos.yml"
  - ".github/workflows/check.yml"
  - "Cargo.toml"
  - "development/scripts/tests/gate/**"
depends_on: [APP-0001]
decisions: [D-18, D-21, D-23, D-40, D-57, D-63, D-105]
blocked_by_oq: []
acceptance:
  - "On a pull request, a job on a standard GitHub macOS runner on Apple Silicon builds the whole workspace, the app and the server for the Narrator included, lints it with the gate's rules and runs its tests"
  - "A change that builds on Linux and not on macOS turns the job red; the notes link the run that showed it"
  - "A test reads the workflow and fails if it names a runner that is not a standard one, or has a permission beyond reading the contents"
  - "The test of PLAT-0001 that allows no build step besides check.sh allows these commands, by their exact text, in this one workflow, and still fails on any other"
  - "On a pull request that changes no dependency, the check reuses the compiled dependencies of main; the notes give the time before and after"
security:
  - "Given a pull request, when its check ends, then it has saved no compiled code that main or another pull request uses"
  - "Given a workflow that saves on a pull request, keeps other folders, uses a cache action at another commit or falls back to another key, when the gate runs, then it fails and names the step"
  - "Given the macOS workflow with another runner, another command, no time limit, a wider token or an action besides the checkout, when the gate runs, then it fails and names it"
tasks:
  - "The workflow"
  - "The change to PLAT-0001's test"
  - "The compiled dependencies kept between checks, and optimised"
---

## Intent
The app runs on macOS and the gate runs on Linux. Building on macOS in CI finds a break when it is made, not weeks later on Stephen's machine. The gate's own check gets faster in the same pull request (FU-0019), so that Stephen reads this area once.

## Notes
- Standard runners, macOS on Apple Silicon included, are “free and unlimited on public repositories” ([GitHub's runner reference](https://docs.github.com/en/actions/reference/runners/github-hosted-runners), read Dec 23, 2026). Larger runners are billed, so none may be named (D-23).
- For the second line, push the break to the branch, keep the link to the red run, then take it out.
- It changes `.github/`, so Stephen merges it. Whether the rule on `main` also requires this job is his, with HUMAN-05.

## Out of scope
Comparing stored images on macOS: that is done in the pinned container only. A cache for the macOS job.
