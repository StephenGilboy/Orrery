### D-121 How the steps of two Commits are matched [ENGINEERING 2026-12-26]

A Function that is in both Commits is one list of steps, not two. Each step in it is the same, changed, only in the base or only in the head.

**Matching** goes level by level, from the outside in. On each level, and for each way of a diamond:
1. Steps with the same symbol, own text (D-119), bound name and `?` are matched, in order, so that as many as possible are. They are the same.
2. Between two such matches, steps with the same symbol and name are matched in the same way. They have changed.
3. So are two diamonds, or two loops, if each is the only one left between the two matches: a condition was reworded.
4. Any other step is only in the base or only in the head.

Where several answers match as many, the one that takes the earliest step of the base wins, and then the earliest of the head.

Then the ways and the insides of two matched steps are matched the same way. The ways of an `if` go by yes and no, those of a `match` by their pattern. A step whose own text is the same, with a change somewhere inside, says so and isn't itself changed.

A way is changed if it now leaves or no longer does. Putting a call where a name was adds one step and changes another: in #565 `ScopeClaims::new` has changed, because it is now given `once(required.clone())` where `scopes` stood. The diff shows that line as changed too.

**Order.** The list has the order of the head. A step only in the base stands behind the step it stood behind in the base.

**What goes in and out** is matched by name, and changed if the type is another.

**The lines of what is used** are pairs of a giver and a user in the matched list, each in the base, the head or both.

**The rest.** The calls that were left out are matched in order by their text, and each is in the base, the head or both. If the bodies differ, compared as own text without gaps, and no step, way, sheet, line or left-out call does, the answer says that something else changed, such as a constant or a field that is given back. So a changed body never looks unchanged.

A Function in one Commit only has all its steps in that one. A renamed Function is two (open question 7).

*Why:* Before and after have to lie at the same places, or nothing can be compared by eye: turning #565 on and off should change the funnel and the cube and leave the rest where it was. Wrong matches do more harm than missing ones, so a pair needs the same symbol and name, but for a diamond or loop that stands alone.

*Way back:* One function in the Core, which hands out one list. Nothing is stored.

**Amended by D-160** (2026-12-28): between which matches rule 3 looks, and that a loop's first word counts, in “Matching”; that ways and what goes in are matched wherever they stand, which “Order” doesn't hold for; how the calls that were left out are matched, and when something else changed, in “The rest”.

**Amended by D-183** (2026-12-28): a new Function is compared with the one that at least half of its lines come from, in “The rest”.
