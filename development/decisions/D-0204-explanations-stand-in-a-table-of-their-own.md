### D-204 Explanations of Functions stand in a table of their own [ENGINEERING 2026-12-30]

**Version 5** of the state file adds the table `explanations`. It has a row for each explanation: the two Commit ids of its Pull request, the path and the name of the Function, and the JSON of D-201, which holds the side and the writer. An older file gets the table when it is opened, in the one transaction that gives it the number (D-144).

**A Function is found by its path and its name**, and not by the side. A path that both Commits have is one File, and a name in it is one Function (D-47), so two explanations of one Pull request never differ only in the side. If a later Orrery explains the other side of a Function, it finds the old explanation, and `fits` says that it doesn't fit (D-201). A new one takes its place.

**At most 200** of a Pull request are kept (D-185). They are counted in the transaction that adds one, so two Orreries can't come to 201 together. One for a Function that has one is always taken. A row that can't be read counts too.

**One that can't be read** is neither missing nor an error. Whoever asks is told that it is there and can't be read, and a new one takes its place. The same goes for one whose JSON names another Function than its row: a wrong letter must not put a line at another Function's steps. The log says that it happened and nothing of the text.

Adds to D-84, D-144 and D-185.

*Why:* As an event it would be part of the Walkthrough, which every opening folds, and it says nothing about where you are in it. A window that took an unreadable one for none would ask you to have it written as if there had never been one.

*Way back:* One more version, whose migration drops the table. The events and slots don't know of it.
