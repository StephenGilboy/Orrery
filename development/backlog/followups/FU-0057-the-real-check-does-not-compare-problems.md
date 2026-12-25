---
id: FU-0057
picked_up_by: ""
status: "open"
---

`check-real.sh` prints the number of problems of each Pull request and doesn't compare it: 5 for #565, 5 for #538 and 1 for #64 on Dec 25, 2026. A File of Polyphony that newly fails to parse would go unnoticed there.

Settled when the numbers are written into PLAT-0003 and added to `crates/service/examples/real/written.rs` under a name of their own. From the code review of #73, finding 5.
