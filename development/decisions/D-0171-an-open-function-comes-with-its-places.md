### D-171 An open Function comes with its places [ENGINEERING 2026-12-28]

**The answer.** Wherever a Function's steps are given, their places are beside them: the list that the Core matched from two Commits, and what `place_inside` makes of that list. So also if one Commit can't be taken apart, since the steps of the other are drawn. A refusal has neither. Both are made once, when the Function is read, and kept together.

**Room that isn't used.** The list of what goes in and the lines on the floor are made without their length being known, and can have room for twice what is in them. The answer gives that back. The other lists, such as those of the left-out calls, the ways and the steps, keep what they have: the numbers below cover it.

**The estimate of D-165** counts the places too, and more for Functions that differ between the two Commits. It is now, for both Commits together:
- 100 bytes for each byte on the lines of the Function,
- 2,000 bytes for each step,
- 36 bytes for each line of what is used, which is its size in the list and on the floor.

Of all the crafted Functions that were measured, in Rust and in TypeScript, none asked for more than 0.98 of that. The heaviest for a byte are 65,600 inputs of one letter that all differ, with 97. The heaviest for a step are conditions within conditions, with 2,300 to 2,600 for each step of six to eight bytes. What an allocator adds by rounding up isn't counted: with it, one shape came to 1.002. The 128 MB and the 64 answers stay.

Amends D-165 in its three numbers. Adds to D-161 and D-164.

*Why:* The window has nothing left to work out, and can't show a list with the places of another. With the old numbers a Function made for it took twice its estimate, so the 128 MB could be 250 MB (FU-0152).

*Way back:* One struct and three numbers in the service. Nothing is stored.

**Amended by D-180** (2026-12-28): a step says in each Commit what only its closures name. That is a list more in each, so a step counts 2,050 bytes, and two entries more for a line of what is used, so a line counts 52.

**Amended by D-198** (2026-12-29): a step can name the Function that it calls, with up to 1,000 bytes in each Commit, so a step counts 3,100 bytes.

**Amended by D-213** (2026-12-30): each call can name the Function that it calls, so a call counts 1,024 bytes in each Commit, 24 for the answer and up to 1,000 for the name, also one that belongs to no step. 50,000 calls in one step of a crafted Function whose name has 951 bytes in the File keep 54.8 MB and count as 71.3 MB.
