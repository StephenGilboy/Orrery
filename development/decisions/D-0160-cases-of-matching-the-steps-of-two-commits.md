### D-160 Cases of matching the steps of two Commits [ENGINEERING 2026-12-28]

D-121 says how the steps of a Function in two Commits are matched. This settles what it leaves open or what can be read in two ways.

1. **Rule 3 looks between any two matches next to each other**, by rule 1 or by rule 2. So a reworded condition is found on either side of a changed call. No match crosses another on the same level.
2. **A diamond and a loop that are both alone**, and stand the other way round in the head, can't both be matched. The one that comes first in the base is, as in D-121's rule for ties.
3. **A loop has its first word beside its own text**, which is only its header. `while (x)` and `do … while (x)` have one header and are not the same; if they stand alone, rule 3 matches them, and the loop has changed.
4. **Two steps with one own text and other names are the same.** The name of a condition has the steps before it written out, as in `!xs.iter().any(f)`, where its own text has a `…`. What changed is in one of those steps, and is said there. The list has both names.
5. **Two forms of one decision are the same diamond** if they decide by the same, such as `if x` and `match x`, or `if (a) f()` and `a && f()`. Their ways say what differs.
6. **Ways are matched by their answers wherever they stand**, and those with one answer in their order. What goes in is matched by name in the same way. Both have the order of the head, so for ways and sheets that changed places the base's order is lost.
7. **Calls that were left out** are matched by their text in the same way, whether or not others changed places with them. A text of more than 4,000 bytes is compared by its length and by the 2,000 bytes at each end.
8. **“Something else changed”** is also said if only the order of what goes in did.

*Why:* A wrong match does more harm than a missing one (D-121), and these keep to that: each pair has the same symbol, and either the same text or name or no other partner. The finer reading of rule 3 was tried on the 1,775 Functions that commits of this repository changed in Rust and on 54 of a TypeScript library, and the pairs that were read were rewordings.

Arms and parameters are found by what they are called, so an arm that moved isn't one that went and one that came. The left-out calls of a crafted File can be 400,000, each with the text of all before it, some hundred gigabytes together. Compared in order and whole they would hold up whoever opens the Function; as above it takes 0.2 s. A left-out call in real code has a text far shorter than 4,000 bytes, and a change in the middle of a longer one is still in the diff.

*Way back:* One module in the Core. Nothing is stored.
