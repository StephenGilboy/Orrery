### D-175 The inside of a Function in words [ENGINEERING 2026-12-28]

**A part** of a Function (D-174) is made of these, with a comma between:

| Part | Words |
| --- | --- |
| Kind and name | `step`, `decision`, `filter step`, `map step`, `loop`, `reduce step`, `goes in` or `comes out`, and its name as the shown Commit has it, with what its value is bound to, or its Type if it goes in: `goes in ctx: &CallContext` |
| What happened to it | `new`, `removed` or `changed`; nothing if nothing did |
| A change inside it | `something in it changed` |
| A change in what it uses alone | `what it uses changed` |
| A dashed outline | `not in this version` |
| More lines than are drawn | `500 of 100,000 lines shown` |

So `filter step scopes = filter, removed, not in this version`. These words stand below the map for the selected part. A reader hears them for each part, in the order of the code: what goes in, the steps, what comes out.

**After the words of the Function** follow, where they hold:
- `only one version can be shown, so changes aren't marked`, if the other Commit can't be taken apart,
- `500 of 65,600 inputs shown`, and `, and another one changed` if one of the others came, went or changed.

**The line on its empty floor** is `The steps in this version can't be shown` if the shown Commit is the one that can't be taken apart, and `No steps to show here` if nothing goes in, happens or comes out. Until its steps are known it is `Nothing here yet`, as in D-149.

Adds to D-149 and D-150.

*Why:* A `match` is a decision and a `while` a loop to whoever reads the code, and `filter`, `map` and `reduce` are what everyone calls them. A change that is only in what a step uses has no other sign than a pin, so the words have to tell the two pins apart.

*Way back:* One module in the app. Nothing is stored.

**Amended by D-184 and D-186** (2026-12-28): `can end here`, `can end inside`, where the called code is, and what a reader hears at each stop.

**Amended by D-203** (2026-12-29): where a call leads and where it can end, for a reader.
