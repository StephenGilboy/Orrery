### D-202 Where a Step opens and what its notes' buttons say, at the edges [ENGINEERING 2026-12-29]

What D-182 leaves open about notes that start at the first. Each is the plainest choice, for you to change once you have used it.

1. **When it is settled.** Where a Step opens is settled when its diff is first drawn and nothing is being read for it any more. So notes count that came while its lines were read, or while About this pull request or the code of a followed value stood in front of the diff. If you scroll, fold, move the focus to an arrow or a button in the diff or go somewhere before that, you stay there, also if nothing had to scroll for it. A Step that you left before it was settled is still one that you haven't been to.
2. **Notes that came while you were away.** If you were in a Step while it had no notes, it opens where you left it when you come back, also if it has notes by then.
3. **The note you were at.** You come back to it only if the note with its number has the same lines. Having been at a note of a Step stays so with another explanation.
4. **A single note** says `Start here` whenever you aren't at it. When you are, it has `Back` alone, which is dim.
5. **`Back to 1`** is plain and not orange. It has the focus when `Next` leads to the last note.
6. **A map or a followed value** changes none of this. A map that is open stays when the Marker moves (D-199). If a program moves the Marker while you follow a value, the diff of the new Step is first drawn when following ends.

Adds to D-182, D-167 and D-199.

*Why:* Claude often writes its notes while you read the description or wait for the lines, and nothing that you have seen moves if they count. In a Step that you have seen, your place is worth more than the start, and `Start at 1 of 7` on each note shows the way. Orange is for what leads on, and after the last note that is the explanation, not the first note again.

*Way back:* All of it is in `app::panels`. Nothing is stored.
