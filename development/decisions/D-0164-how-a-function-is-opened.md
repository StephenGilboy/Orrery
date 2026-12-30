### D-164 How a Function is opened [ENGINEERING 2026-12-28]

**Which Functions an id means.** The id of a Function has the path that its File has in the head, or in the base if only that has it. The Core looks it up in both Commits:
- If the Diff has a change of a File at that path, the change says the path on each side, and the Function is on a side if its Snapshot has it there.
- If not, a side has the Function if its Snapshot has the File. In a File that both have, it is in both, also if its Functions could only be read in one of them (D-140).
- A path that a File was renamed from leads nowhere, unless another File has come to it: then the id means that one.

So a Function that the map doesn't draw, such as a test that didn't change, opens too.

**One side that can't be taken apart.** If both Commits have the Function and only one of the two gives steps, the answer has those and says which side is missing and why. It is an answer of its own kind, because in the list all steps are then only in one Commit, as if the Function had come or gone. If neither gives steps, there is a reason for each.

**Reading.** The blob of each side is read from the Repository, never the checkout, and handed to the Opener of the language whose Indexer knows the path. What is the same blob at the same path is read and parsed once. No lock is held.

**Errors.** No Pull request, a Function that neither Commit has, a Repository that can't be read and no thread to parse on are errors, and all of the answer goes with them, also if one side could be read.

Adds to D-94, D-120 and D-140.

*Why:* The window knows Functions by the ids of the map. How the two sides of a File go together is a rule, so it is in the Core (D-10). A Function whose head can't be understood would otherwise look as if all of it had been removed.

*Way back:* One function in the Core and one module in the service. Nothing is stored.

**Amended by D-183** (2026-12-28): the id of a new Function that comes from another one means that one in the base.

**Amended by D-206** (2026-12-30): a new Function that comes from another one is never opened in part.
