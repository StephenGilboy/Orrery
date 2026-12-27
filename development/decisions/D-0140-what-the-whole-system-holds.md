### D-140 What the World holds, where D-137 leaves it open [ENGINEERING 2026-12-27]

**Ids.** The System is `system:`. A group is `group:named:` and its short name, `group:alone:` and the Package's folder, `group:shared` or `group:root`. Whether it is an Application or a Library isn't in it (D-124). Files and Functions keep the ids of D-68.

**The highest slot**, which decides how large the System's floor is, is that of the groups that are drawn. A group that is gone keeps its slot and doesn't make the floor larger.

**Areas.** Every Package of a group has one, also without a drawn File. What the Application has in all is the sum of the numbers that its areas are shared by: the drawn Files plus one, for each Package. The limit of a fifth of the side holds for the 0.3 around an area too. With one Package the Files have 1 on all sides of its share, so the rectangle from (2, 2), 96 by 56.

**The lines of a group** are the Rust and TypeScript lines of its Packages in the head, tests included, as on Strata (D-34), or in the base if only that has the group.

**What is counted.** A File of tests that isn't drawn is counted as one of tests, also if it has no Function. So is a File of another Kind whose Functions are all tests. Any other without Functions is counted as that. Each is counted once.

**What changed.** The code of a Function changed if its File is of the Kind code, it isn't a test, and more than its doc comment changed; one that was added or removed counts. The code of a File changed if the File is of the Kind code and that holds for one of its Functions, or one of its changed lines is in no Function. A rename alone, a change of mode and a File that isn't text are something else. A group and the System have what the most in them has.

**Which Commit has it.** A File that one Commit lacks says so, also if the Diff doesn't have it. The app makes no such File, since one that is left out with a Problem is in neither the Snapshot nor the Diff. If one came, the World would go by the Diff, which says nothing of it: it counts as one that didn't change. A Function in a File of the Diff says which of the two Snapshots has it. In a File that both Commits have and the Diff doesn't, every Function is in both, whichever Snapshot has it: one that lacks them couldn't read them (D-75). If a File became too large or stopped being text, the head's Snapshot has no Functions, and the World can say no more than that. Those Functions are only in the base, and nothing is said to have changed in them.

**Refused** is a Diff that contradicts the Snapshots, so that one File would have to be two things.

Adds to D-137. It is what D-138 needs for its outlines.

*Why:* The text of the ids goes into the state file, which is never rebuilt (D-32), so it is written down before anything stores it. A floor that grew with groups that are gone would make everything smaller for no reason you can see. Very thin areas would otherwise have a size below nothing. The two counts would add up to more than there is if one File were in both. Orange should mean the same as on Strata, where a doc comment, a test and the paper trail don't have it.

*Way back:* All but the ids is one module in the Core, and nothing of it is stored. A new text for the ids needs a migration of the state file.
