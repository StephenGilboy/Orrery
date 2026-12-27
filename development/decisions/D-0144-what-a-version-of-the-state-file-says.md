### D-144 A version of the state file says what may stand in it [ENGINEERING 2026-12-27]

**Version 3** has the tables of version 2. Its slots can also have a group under the System (D-140), and its events can be a Tour (D-142). Whatever an older Orrery can't read is a new version, also when no table changes: a new sort of id in a slot, a new kind of event, a changed JSON, and a limit of a Tour, a View or a Narration that is raised.

**A file gets the version when it is opened**, also one that holds neither a group nor a Tour. A file of any older version goes to the newest in one transaction, so there is none in between.

**Going back to an older Orrery** has a price. It finds the file newer and leaves it as it is, and says so. It shows and keeps no marks, and lays the map out as if it had never seen it, until the newer one is back. An older Orrery that already has the file open when a newer one migrates it isn't stopped: it goes on reading and writing, and what it can't read it counts or refuses. It sets nothing aside.

Adds to D-84, and to what D-142 says of raising a limit.

*Why:* A slot that can't be read makes the whole file a damaged one (D-84). An Orrery that knows no groups would set your marks aside for the first of them, and count a Tour as an event that can't be read. If the version came only with the first group or Tour, whoever writes would need a rule for what is new, and the new map writes groups at its first opening anyway.

*Way back:* One more version, whose migration takes the groups and the Tours out. It ends the storing and doesn't let an older Orrery open the file again, because its number is higher still.
