### D-46 The edges of a System [ENGINEERING 2026-12-23]

The root System is named `(root)`. A workspace file's own folder is not a System, unless it is the Repository root, even if it also holds a package. A member pattern is a plain path or `dir/*`; any other pattern, and Cargo's `exclude`, is a named problem. A File belongs to the deepest System that contains it, by one function of the Core. That System is read from the head Snapshot, and from the base Snapshot for a File that only the base has.

*Why:* Two stories need the System of a File, so the rule has to be one function (D-10). A deleted File has no place in the head. In Polyphony these rules give the 32 Systems and the root that PLAT-0003 checks.

*Way back:* Add patterns as real Repositories need them.
