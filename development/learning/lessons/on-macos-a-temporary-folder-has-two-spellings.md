---
title: On macOS a temporary folder has two spellings, so compare real paths and test through a link
happened: 2026-12-24
basis: measured
themes: [testing]
applies_when: comparing paths, or testing with a temporary folder, in code that also runs on macOS
evidence: ["https://github.com/StephenGilboy/Orrery/pull/22", "spikes/mcp/tests/steps.rs"]
---

## What happened
The spike of MCP-0002 passed its tests, the gate and two code reviews on Linux. On its first run on a Mac one test failed. The program had listed the same folder twice, as `/var/folders/...` and as `/private/var/folders/...`. On macOS `/var` is a link, and only one of the two paths had been resolved.

## What we learned
CI runs only on Linux, where a temporary folder is its own real path, so a comparison of a resolved path with an unresolved one passes there. Resolve both sides before comparing. A test can show the fault on Linux by reaching its folder through a link that it makes itself.

## What changed because of it
The spike compares real paths, and a test with such a link failed before the fix. For the code that stays, FU-0021 asks PLAT-0008 to run the tests in its macOS job too: as written, it only builds, which would not have caught this.
