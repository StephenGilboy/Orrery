### D-38 Engineering standards live in the implementer brief [ENGINEERING 2026-12-23]

The standards every builder follows (Rust, tests, logging, git) are a section of `development/implementer-brief.md`. Polyphony keeps them in `requirements/development.md`.

*Why:* Polyphony's working files point at that file, and the list for the first pull request has no counterpart. The standards are engineering choices, so by D-33 they should not sit in an owner path where each small change waits for Stephen.

*Way back:* Move the section to `requirements/development.md` and point `AGENTS.md` and the brief at it.
