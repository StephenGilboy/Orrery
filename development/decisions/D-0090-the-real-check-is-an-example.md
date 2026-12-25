### D-90 The real check is an example, not an ignored test [ENGINEERING 2026-12-25]

The check on a real clone of Polyphony is an example of the crate `service`, a small program. The gate compiles and lints it and runs its tests, which use fixtures. Only `check-real.sh` runs the program itself, by hand. The script calls Cargo from Orrery's own root and never from the clone.

Adds to D-22.

*Why:* The gate refuses `#[ignore]` (D-64). It builds and runs everything with all features, so a feature would not keep a test out of it, and Polyphony is not there. A test that does nothing without an environment variable would be green without having checked anything. Cargo reads settings from the folder it is called in, and one of them can name a program to run, so calling it from inside the clone would let the opened Repository run code (D-03).

*Way back:* Move the program into a test, once the gate has a way to tell one that was not run.
