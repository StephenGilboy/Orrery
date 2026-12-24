### D-61 The Scene is a tree [ENGINEERING 2026-12-24]

Every Block in the Scene has an id and names its parent. A System's id is its path. A File's is its path in the head, or in the base if only the base has it. A Function's is its File's id and its qualified name. The kind of thing is part of each, and nothing in an id depends on the Pull request's other changes. A Functions Block's parent is its File's Block, a Files Block's is its System's, and a Systems Block has none. The Scene lists its Plates, and the window draws the ones it is given. The slot table is keyed by parent and child, not by System path alone; in slice 1a the parent is always none. Positions, sheets and what is drawn stay as D-25 and D-51 say. Amends both.

*Why:* The Scene said what to draw and not what belongs to what, though the Core knows it. The window needs an id to keep its selection, and the threads of FU-0004 need the parent. Slots are in the state file, which is migrated and never rebuilt (D-32), so a wider key is cheaper now than after the first real file. It costs one more field in each place and changes nothing you see.

*Way back:* Leave the parent out of the Scene. The slot key can stay, since a parent of none adds nothing.
