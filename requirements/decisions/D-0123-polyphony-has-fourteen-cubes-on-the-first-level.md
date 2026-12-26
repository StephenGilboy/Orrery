### D-123 Polyphony has fourteen cubes on the first level [DECIDED 2026-12-26]

On the first level of the zoom, Polyphony's Packages stand in these cubes:

| Cube | What goes in it |
| --- | --- |
| Cadence, Fermata, Overture, Echo | Their one Worker each |
| Tonic | Its Worker and `tonic` |
| Arpeggio | `arpeggio-core` and `arpeggio-wasm`; there is no Worker yet |
| Antiphon, Fugue, Repertoire | Each its `-core` and `-wasm` crates, its npm package and its Worker |
| Counterpoint | `counterpoint`, `counterpoint-wasm` and the npm package |
| Backup | Its Worker and `backup` |
| Mail capture | Its Worker |
| Shared packages | `access-gate`, `logging`, `motif`, `site-shell`, `subject-id`, `testkit`, `a11y-testkit` and `wasm-runtime` |
| Root | Everything in no Package |

The first twelve have a name of their own. Ten of the twelve are names in Polyphony's Glossary. Backup and Mail capture aren't, and have a cube because each has a Worker that runs by itself. This closes open question 6.

*Why:* Your pick, from two proposals. The other left Backup and Mail capture among the shared packages, where two things that run on their own would not have been seen on the first level.

*Way back:* A Package goes to another cube by a change to the rule of D-124. The cubes it leaves and enters keep their places.
