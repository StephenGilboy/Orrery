### D-145 The World is made while a Pull request opens [ENGINEERING 2026-12-27]

The stage core makes the World right after the Scene, with the slot table that the Scene gives back. The table after both is stored once, so the slots of the Packages and those of the groups are kept together or not at all. If another Orrery gives a slot in between, both are made again. A warning about the state file holds for both.

A World that is refused fails the opening, as a refused Scene does, and gives no slot. No Commit is known that brings it.

The query hands out the World that is there, shared and not copied. It makes nothing and asks no disk.

Adds to D-89 and D-94.

*Why:* The other choice was to make it when it is first asked for. That saves an opening about 10 ms. In return a query would write to the state file and wait for the turn of a command, which no query does (D-92), and that the places can't be kept would come out after the warnings were shown. Two that ask at once would need a lock of their own.

*Way back:* `service::open` and one query. The groups' slots that are stored by then stay in the state file, which is never rebuilt (D-32), and nothing reads them.
