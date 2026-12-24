---
title: A scanner that finds nothing may not have looked, so make it fail when it could not look
happened: 2026-12-24
basis: measured
themes: [testing, security, tooling]
applies_when: a gate relies on an outside tool whose good answer is "nothing found"
evidence: ["https://github.com/StephenGilboy/Orrery/pull/8", "development/decisions/D-0064-how-the-gate-checks-dependencies-secrets-and-lifted-lints.md"]
---

## What happened
The secret scan was to be one line that calls gitleaks. Tried first in a scratch folder, it said "no leaks found" and exited 0 when git refused the range, when there was no repository, for a key in a merge commit, and for one in a file git calls binary. The plan was then to fail on any error it printed. The plan's reviewer killed git silently, and gitleaks printed nothing and exited 0 again.

## What we learned
"Nothing found" and "nothing read" look the same from outside. Before trusting such a tool, break what it reads from, both loudly and silently, and plant one thing in each place it might skip.

## What changed because of it
The scan runs git through a two-line wrapper that reports any bad end, and any error output fails the step. `development/scripts/tests/gate/test_secrets.py` breaks git in four ways and plants a secret in each place that gitleaks skipped.
