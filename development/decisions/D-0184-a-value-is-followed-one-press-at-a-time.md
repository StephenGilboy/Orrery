### D-184 A value is followed one press at a time [ENGINEERING 2026-12-28]

On the map of a Function (D-182) you pick one thing that goes in, and each press of `Next` goes to the next step that has to do with it, beside the code. No code is run for it, so there are names and no values.

**Picking.** Above the map stands `What goes in` with a button for each input, its name and its Type as written: `slug string`. At the end stands `Every step`. The buttons have two rows at most, and `4 more` opens the rest in a list of its own that scrolls. Of more than 500 the list says how many are left out, as the map does (D-174). When the map opens nothing is picked, the map is as today, and the main button below it follows one of them, such as `Follow slug`. It is the first input that a step uses and whose Type as written is a plain value: text, a number, or yes and no, also as a reference or an option of one. If there is none, it is the first that a step uses, and if no step uses any, the button is `Go through every step`. The Core picks it. Otherwise it would be `ctx` in `publishing`, which nearly every step uses. A Function that takes nothing in has only `Every step`. One without a step has neither.

**What following means.** A step belongs to a value if it uses it, or uses something that a step gives which belongs to it. That is what D-119, D-172 and D-178 say of use, followed on to the end. So `slug` in `publishing` leads through `text` and `next` to the answer. What a step with others inside it gives, such as a decision or a loop, belongs to the value too if one of the steps inside does. In `const t = draft ? f(slug) : g(slug); use(t)` the decision alone is what `t` comes from, and `use(t)` is a stop. That can be one step too many, if the one inside has nothing to do with what comes out. Too many is better than to end the walk early. Whether a step runs at all because of a check that uses the value isn't followed: nearly everything would belong to it then.

**The stops** are the steps that stand on the floor you are on, in the order of the code, those of them that belong to the value or have such a step inside. The others are faint. `Next` and `Back` go from one to the next, with `5 of 13` beside them. For `slug` there are 13 stops on the floor of `publishing`, which has 18 steps.

- **Steps inside a step** are not gone through by `Next`. At a stop that has some of the value's in it the card has `Go into it: 3 steps with slug`. In there the walk goes on with the stops of that floor, and `Escape` or `Back out` comes back to the same stop outside. So the way through a Function stays short, and a loop is entered once and on purpose.
- **Before and After** (`B`): the walk is through the version that is shown. You stay at your step, or if the other version lacks it, at the last stop before it, or at the first if there is none before. If that version doesn't have the input, as the one before lacks `gate` in `publishing`, or no step uses it there, nothing is faint, and the card says `gate doesn't go in here in the version before.` or `… in the version after.`, or `Nothing in this version uses gate.` `B` again brings you back to your stop.
- **A click on a lit step** goes to that stop. A click on a faint one selects it, and `Next` goes on from the stop you were at. Only a second click on the same step, or Return at it, goes into one that has a floor. That differs from D-177, where the first click goes in, and holds only while a value is followed. A press on the picked input ends following.
- **At the last stop** `Next` is `From the start`, and on a floor further in `Back out`, which goes to the stop you came from.

**The card** below the map says, from the code alone:

| | |
| --- | --- |
| The step | Its name, and `new`, `changed` or nothing |
| What it uses of the value | `next, made by publishPageIndex, from slug`. An input is `slug, goes in`. What a step gives without a name in the code is `the result of nextPageIndexQuestion` |
| What it gives | The name in the code, if it has one |
| A decision | The condition as written, and for each way what it does: one of the words below if it leaves, and then the names of the steps on it, such as `ends the call, with generationOf, nextRefusedAnswer`. A way that doesn't leave has only the names of its steps, after `can end inside` if one of them can end the call, and an empty one has `no steps`. It never says that it goes on: a way that ends in `panic!` or `process.exit(1)` doesn't, and Orrery can't know every call that never comes back |
| Any step with a `?` in it, also a decision with one in its condition | `can end the call`, or `can end this callback` for one in an `async` block or a closure. The words of the table below would be too much, since a `?` leaves only sometimes |

**How a way leaves.** The steps know today only that a way leaves (D-119). That isn't enough: of the steps of `readR2` in #538, `r === null` leads to a `continue`, which only skips one file. “The call ends here” would be wrong there. So the Core's type says which it is, and both Indexers fill it:

| The way ends with | Words |
| --- | --- |
| `return` or `throw`, or in Rust the `none` way of an `ok_or` before a `?`, not in a closure | `ends the call` |
| the same in a closure or an `async` block | `ends this callback` |
| `continue` | `goes on with the next round` |
| `break` out of a loop | `leaves the loop` |
| `break` out of a `switch` | `leaves the switch` |
| `break` out of a labelled block | `leaves this block` |

A `throw` in a `try` that has a `catch` there is `goes to the catch`, and a `return` in a `try` with a `finally` still ends the call. A way whose last step merely has a `?`, such as `Some(x) => load(x)?`, doesn't leave, since that leaves only sometimes. It has `can end inside`, as in the card.

For a jump with a label the words are those of what it leaves. A step that isn't a decision can leave too, since a `?` can stand in any (`may_leave` in the Core), and has its own words in the card above. One in an `async` block or a closure stands on the same floor as its neighbours and must not be said to end the call. If a step can leave in more than one way, the one that leaves the most counts.

**On the map** a step that can end the call has `can end here` below its name, and one that has such a step further in has `can end inside`. It stands there whether or not a value is followed, and is said to a reader. This is what the new check in a moved Function gets (D-183).

**The code beside it.** While a value is followed, the pane at the right shows the whole Function in the version that is shown, with the added or removed lines marked as in the diff, since the diff leaves out lines that the walk stops at. The lines of the stop are lit as a note's are, the names that count in them more strongly. Lines never move but to bring those in view. When following ends the diff is back as it was left.

**Keys.** `N` and `P` are `Next` and `Back` while the map or its buttons have the focus. The arrows select as today. Tab goes from the row above the map to the inputs, the map, the card's button, `Back` and `Next`. A reader hears each stop once it is reached: `5 of 13, decision next.value.status.unchanged, can end here`, and then the card.

**What it can't follow.** Names are followed, not what a value turns into elsewhere. A value put into a list or a field with a call, such as `entries.push(…)`, isn't followed out of it again (FU-0154). At the last stop on the Function's own floor the card says `Nothing after this uses slug by name.`, and not that slug goes no further. On a floor further in it says nothing of the kind, since steps outside or the next round of a loop can still use it; the button is `Back out` there. For `Every step` it says nothing either.

Changes D-119, D-125 and D-161 in what a way says of itself, and D-177 in what a click does while a value is followed. The bands of a decision, which the last part of APP-0023 brings, get the same words for a way that leaves. Adds to D-174, D-175 and D-182.

*Why:* “I'd like to see what data the function is taking in and then walking with that data through the function to understand.” Stephen used a trial of it with the values of a real run and called the walk on the map “genius”. Values need the pull request's code to run, which is milestone 3 and Stephen's to decide (open question 12). So it was tried without: a fresh agent walked `publishing` with names, Types and a few sentences, and then the trial with values. None of its answers was wrong without values, but they were thinner. It missed sentences more than values: 5 of 13 stops were empty to it, because they said only what the code says. That is why D-185 exists. What only a run gives is one real example, such as the question that the Owner reads.

Following with every step inside in one row was not chosen: `readR2` has 32 steps on five floors, and `Next` would jump in and out.

*Way back:* What belongs to a value is one function in the Core. The walk is one module in the app. Nothing is stored.

**Amended by D-179** (2026-12-28): which jump a way says it takes, in the cases that “How a way leaves” leaves open.

**Amended by D-180** (2026-12-28): what a step hands to those inside it, what the number in `Go into it: 3 steps with slug` counts, and which Types are plain.

**Amended by D-190** (2026-12-29): how the walk behaves at its edges, and what the card says of a giver that the stop stands inside of.

**Amended by D-193** (2026-12-29): which names are lit.

**Amended by D-194** (2026-12-29): the card speaks of steps where a value isn't used.

**Amended by D-203** (2026-12-29): the end in the title of the card, and no row for a `?` that can end the call.

**Amended by D-217 and D-218** (2026-12-30): the order of Tab has the names of the row `Called by` before the map, and `Copy the message` after it (D-218, D-217).
