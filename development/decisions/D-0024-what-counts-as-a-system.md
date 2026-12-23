### D-24 What counts as a System [ENGINEERING 2026-12-23]

A System is a member of a Cargo or pnpm workspace, plus the Repository root. A manifest outside every workspace is not a System.

*Why:* Polyphony has 38 manifests and 32 real parts. The other six are workspace roots, templates and spikes.

*Way back:* Add patterns in the per-Repository settings.
