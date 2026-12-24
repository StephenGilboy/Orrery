---
title: A lint sees only the code it compiles, so try a ban on the cases it could miss
happened: 2026-12-24
basis: measured
themes: [testing, security, supply-chain]
applies_when: relying on a compiler lint to forbid something everywhere
evidence: ["https://github.com/StephenGilboy/Orrery/pull/6", "development/decisions/D-0059-how-the-gate-bans-processes-and-runs-its-container.md"]
---

## What happened
The plan was to ban `std::process` with clippy alone. Trying it before planning showed two gaps. Code under `cfg(target_os = "macos")` is not compiled on Linux, so clippy passes it, and Orrery is a macOS app. And `ExitCode` can't be banned at all, because the code Rust generates to run tests names it, so every crate with tests fails. The first plan review found a third: code behind a feature is skipped unless clippy is told to turn all features on.

## What we learned
A ban that holds for the obvious case looks finished. Ask which code the tool never reads (other systems, features, generated code) and plant one line in each.

## What changed because of it
The ban got a second half that reads the source text (D-59), the lint step turns on all features, and `development/scripts/tests/gate/test_lints.py` plants a line in each place. FU-0007 covers what is left on macOS.
