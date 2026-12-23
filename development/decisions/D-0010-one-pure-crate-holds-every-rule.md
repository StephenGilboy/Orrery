### D-10 One pure crate holds every rule [ENGINEERING 2026-12-23]

One pure crate, the Core, holds every rule. Shells only sequence calls and move data.

*Why:* The compiler and pure tests then guard the rules against careless agent code.

*Way back:* Not one to reverse.
