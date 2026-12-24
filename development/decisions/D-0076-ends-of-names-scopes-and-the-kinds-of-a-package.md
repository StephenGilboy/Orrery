### D-76 Ends of names, scopes and the Kinds of a Package [ENGINEERING 2026-12-24]

Four cases that D-70 does not mention.

**A name that ends in a joint.** On a second line that is cut, what stands before the first joint is dropped only if something other than joints comes after it. So `…_a_long_name_` keeps its end, and the line is never an ellipsis alone.

**A scope with nothing after it.** `@a/` is a name like any other. It has no scope, so nothing is left off.

**A folder that was renamed.** Its npm Package is drawn twice, as Removed and as it is now, under one full name. The two do not make each other keep their scope. They do count as two Packages that have it, so the scope is left off both, also when no other Package has it.

**The Kinds of a Package.** A File counts in its Package with the Kind its own Block has: by its path in the head, or in the base if it is deleted. That also holds in a Removed Package it was renamed out of. A test File that became code by the rename counts there as code.

Adds to D-70 and changes none of its examples.

*Why:* Every name on the map is there to be read, and an empty line or a lone ellipsis says nothing. A scope is kept to tell two Packages apart, and it can't do that for two with one full name. A File has one Kind (D-26), so the Package and the File below it never disagree.

*Way back:* Change it here. Nothing of it is stored.
