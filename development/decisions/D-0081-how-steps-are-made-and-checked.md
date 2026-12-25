### D-81 How Steps are made and checked [ENGINEERING 2026-12-24]

**The Function changes** of a Step are worked out where the Steps are made, and not handed in. The map takes them from the Steps.

**The order of Files** in a Step is by the folder of their Package, the root first, and then by path. So the Files of one Package stand together in the proof and the paper trail too.

**One Package for one folder.** A File is in the Package it has in its own Commit, the base for a deleted one (D-46). If the head has a Package at that folder, that is the one a Step and each of its Files name. Only if the head has none there do they name the base's.

**The check** (D-15) knows nothing of how the Steps were made. It compares what they hold with the Diff. Each Hunk is in exactly one Step, and so is each File that has no Hunks. A path, an old path or a Hunk that the Diff doesn't have is refused, and so is a File listed with no Hunk when it has some. Two Steps may share a File if each has other Hunks of it.

Adds to D-15, D-46 and D-49.

*Why:* Function changes that are handed in could be of another Diff. A Package renamed in place would otherwise be two groups for one folder, though it has one key and one Block on the map. A binary File or a rename has no Hunk, and could be left out without the check on Hunks seeing it. A later slice may split a File between Steps, so the check allows that now.

*Way back:* Change it in `core::steps` alone. Only keys and `StepContents` are stored, and they are as D-49 has them.
