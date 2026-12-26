### D-121 How the steps of two Commits are matched [ENGINEERING 2026-12-26]

A Function that is in both Commits is one list of steps, not two. Each step in it is the same, changed, only in the base or only in the head.

**Matching** goes level by level, from the outside in. On each level, and for each way of a diamond:
1. Steps with the same symbol, name and own text are matched, in order, so that as many as possible are. Of two answers with as many, the one that matches the earlier step of the base wins.
2. Between two such matches, steps with the same symbol and name are matched in order. They have changed.
3. So are two diamonds, or two loops, if each is the only one left between the two matches: a condition was reworded.
4. Any other step is only in the base or only in the head.

Then the ways and the insides of two matched steps are matched the same way. The ways of an `if` go by yes and no, those of a `match` by their pattern. A step whose own text is the same, with a change somewhere inside, says so and isn't itself changed.

**The own text** of a step is what stands in it, without the steps inside it and without comments, with runs of white space as one space. A step that a call is given is part of the call's text as a gap, so `f(g(1))` to `f(g(2))` changes `g` alone. Putting a call where a name was changes both: in #565 `ScopeClaims::new` has changed, because it is now given `once(required.clone())` where `scopes` stood. The diff shows that line as changed too.

**Order.** The list has the order of the head. A step only in the base stands behind the step it stood behind in the base.

**What goes in and out** is matched by name, and changed if the type is another.

A Function in one Commit only has all its steps in that one. A renamed Function is two (open question 7).

*Why:* Before and after have to lie at the same places, or nothing can be compared by eye: turning #565 on and off should change the funnel and the cube and leave the rest where it was. Wrong matches do more harm than missing ones, so a pair needs the same symbol and name, but for a diamond or loop that stands alone.

*Way back:* One function in the Core, which hands out one list. Nothing is stored.
