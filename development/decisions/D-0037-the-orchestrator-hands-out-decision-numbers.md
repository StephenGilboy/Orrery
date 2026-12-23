### D-37 The Orchestrator hands out decision and follow-up numbers [ENGINEERING 2026-12-23]

The next number is one above the highest used on `main` and in every open pull request. The Orchestrator takes it when a decision or follow-up is written, and gives a builder its numbers when the builder asks. Decisions are `D-<nnnn>-<slug>.md` in one series across both homes (D-33). Follow-ups are `FU-<nnnn>-<slug>.md` under `development/backlog/followups/`. If two pull requests still take the same number, the one that has not merged yet renumbers before it does. A merged number never changes. Decisions Stephen makes are tagged `[DECIDED <date>]`, and engineering decisions `[ENGINEERING <date>]`.

*Why:* Polyphony claims numbers through a script and an issue used as a ledger, because many sessions write at once. PLAT-0004 leaves that ledger out, and Orrery has at most two builders at a time (D-31).

*Way back:* Port Polyphony's `numbers.sh` and its ledger issue. The file names already fit it.
