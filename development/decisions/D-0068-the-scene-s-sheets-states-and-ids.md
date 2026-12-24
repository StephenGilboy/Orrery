### D-68 The Scene's sheets, states and ids [ENGINEERING 2026-12-24]

**Sheets.** Every sheet starts at x = -10, y = -10, so that the gap of 20 between Blocks is split evenly around the edge, and is 1,280 wide, for eight columns. It is 100 deep for each row up to the last one with a Block, and at least as deep as the Packages sheet. Every length of the Scene is an `f64` in its one unit, with no type of its own.

**What only the base has.** A Package that only the base has is drawn if a File the Diff deletes, renames or modifies was in it. Its state is Removed, not Changed, and it takes and keeps a slot like any other. Which Package a File is in stays as D-46 says. A Files Block says whether its File is deleted.

**Test code.** A Functions Block is test code if its Function is flagged as a test or its File's Kind is tests.

**Ids.** The text of an id is `package:` and the Package's path, `file:` and the File's path, or `function:`, the File's path, `//` and the qualified name. The root Package's is `package:` alone. A path never holds `//` or ends in `/`, so the first `//` ends it, whatever is in the name. The path in a Function's id is the one its File's Block has, also when the Function was removed from a File that is now renamed. The ids are made and read back only in `core::map`.

Adds to D-51 and D-61.

*Why:* The window computes no layout (D-11), so a sheet needs a size. The Packages sheet does not depend on how many Files changed, so it holds still, and in the usual case all three edges line up. When a Package's folder is renamed, every File in it is a rename, and without this rule its old slot would be empty with nothing to say why. A Function in a TypeScript test File is never flagged as a test, and the window should not have to look at the parent to find out. The text of a Package's id goes into the state file, which is never rebuilt (D-32), so it is fixed before the first one is written. Every height is one division of whole numbers, and there is only one unit, so a type for lengths would guard nothing.

*Way back:* Change the sheets and states here; positions are not stored. A new text form of the ids needs a migration of the state file.
