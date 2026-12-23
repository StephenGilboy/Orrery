### D-48 Kind rules are built in for slice 1a [ENGINEERING 2026-12-23]

In slice 1a the Kind rules are the Core's default list, handed in as data. No settings are stored, because nothing in slice 1a can edit them. The first story that lets you change a rule adds the settings to the state file. Amends D-16 and D-32.

*Why:* D-16 says that the rules sit in a per-Repository settings file, and no story reads or writes one. The default list is right for all ten Files of #565.

*Way back:* Add the settings table with a migration, which STO-0002 already proves.
