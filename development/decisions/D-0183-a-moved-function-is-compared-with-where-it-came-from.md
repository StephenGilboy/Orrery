### D-183 A moved Function is compared with where it came from [ENGINEERING 2026-12-28]

Today a Function with a new name is new, and so is every step in it. In #710 all 18 steps of `publishing` in `page-tools.ts` were orange, though git shows 3 of its 16 lines as added: the others had stood in `publishPage`.

**The rule.** A Function that only the head has *comes from* a Function of the base if at least half of its lines did. Its lines are those from its signature to its end, by the rule for lines in D-75, without its doc comment. Blank lines and lines without a letter or a digit, such as `});`, don't count on either side of the half. One of its lines came from a Function if the diff shows it as unchanged and it was in that Function in the base. If two Functions fit, the one with more of the lines is it, and then the one that starts first. Without a line that counts it comes from none.

It is always a Function of the same File, or of the old path of a renamed one, since the diff knows no other lines as unchanged. What moves between Files stays with FU-0129. Two new Functions can come from the same one.

**What it is called**

| | |
| --- | --- |
| The head has no Function of the old name in that File, or it has one with fewer than half of those lines, by their text | `moved from publishPage` |
| The one with the old name still has at least half of them | `most of its code is from shareable_link` |

**Its steps are compared** with those of the Function it comes from, by D-121 as it is, and with it what goes in and out and what is used. Before, on its floor, shows the steps of the old one, and the words below the map name that one. The row above the map has the old name then, and not `not in this version` (D-150). If the old one can't be taken apart, the new one is shown as it is today, all new.

**A step on lines that didn't change can still mean something else.** That is why the steps are compared, and not only the lines looked up:

| What happened | What the map says |
| --- | --- |
| It stands in another branch or loop now | One step went and one came, as in D-121. Both have the outline |
| It uses a value that is made elsewhere now | The pin of D-174, since a line of use is only in one Commit |
| A new check before it can end the call first | The check has the outline, and that way says that it leaves (D-119). The step has nothing: it does what it did, and the check is what changed |
| Only its place among its neighbours is another | One step went and one came (D-121, rule 1) |

The third row is a choice. In `publishing`, `signAndSwap` runs only after a yes now, and nothing marks it. Marking all that comes after a new check would make most of a Function orange again. On the map and at each stop the check says `can end here` (D-184).

**What isn't drawn.** D-121 promises that a changed body never looks unchanged, and D-176 says so in words, but only for a Function that both Commits have. The same holds here. If no sheet, step, way or line differs, and the bodies do, a left-out call came or went, or the signature differs in more than the name, then `something that isn't drawn here changed` follows the words. If only the name and the doc comment differ, nothing follows.

**It is still one change of its own.** The old Function keeps its row and its change, whether it was removed or lost some lines, and the new one has its. The two aren't made into one, so all counts stay those of git (D-75). Where a Function is called new, the words change like this:

| Where | Today | With this |
| --- | --- | --- |
| The row under its name in the diff (D-146) | `New function` | `New function, moved from publishPage`, or `New function. Most of its code is from shareable_link` |
| The list of D-181 | | `moved from publishPage`, in place of `new` |
| The words below the map and for a reader (D-149) | `new` | `moved from publishPage`, in place of `new` |
| The list of Steps | It has counts and no Functions | The same |
| Claude's tools, in the record of a change in `step` | `added` | The same until FU-0170 is done, so Claude calls it new for now |

A name in these words is shown as any other name from the Repository is (D-95).

Answers open question 7 for what moves within a File. Changes D-121, where a renamed Function is two, D-146 and D-149 in the words above, D-150 for the row above the map, D-164, where an id means the same name in both Commits, and D-176 for what isn't drawn. D-47 stays: Functions are matched by name, and this comes after.

*What was measured.* `core::inside::compare` was run on `publishPage` at 8453d0a and `publishing` at 4740416, with nothing changed in it. Of the 18 steps on the floor 14 are the same. New are `nextPageIndexQuestion`, `generationOf`, `gate` and `stop !== undefined`, and `gate` among what goes in. By hand, those are the two new lines and the new input, and nothing else.

A rough script went through the last 250 commits of Polyphony up to 42634600. It finds Functions by their first line and can miss some. Of 455 new Functions outside tests, 65 have a line that was in one Function before, 42 have at least half, and 16 have at least 0.8. Those 16 read as moved by their names, such as `post_strings` from `strings`. Among the 42 some are copies, such as `shareable_link_with` from `shareable_link`, which is still there. That is why there are two ways to say it. How many of the 42 read right hasn't been counted: CORE-0020 does that before the rule is used.

*Why:* What Stephen looks for in a review is what changed. Orange on everything says nothing. A half is the least at which “most of its code” is true.

*Way back:* One function in the Core that names the pair. Without it a Function is new as today. Nothing is stored.

**Amended by D-192** (2026-12-29): what a line is, when the old Function still has one, and what is compared, in “The rule” and “What isn't drawn”. The example of a copy, `shareable_link_with`, was moved.

**Amended by D-206** (2026-12-30): the words on `Before`, in a narrow row of the list, and when the old Function can't be taken apart.
