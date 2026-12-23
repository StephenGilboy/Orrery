### D-32 Two SQLite files per Repository [ENGINEERING 2026-12-23]

Each Repository has two SQLite files in the app’s data folder. The cache can be deleted and rebuilt. The state file holds the Walkthrough events, the slot table and the settings. It is migrated, never rebuilt. Amends D-13.

*Why:* A rebuilt cache must not erase what you marked Understood or where the Systems sit.

*Way back:* Merge the two files once migrations are proven.
