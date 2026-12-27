### D-130 Fold the changes [ENGINEERING 2026-12-26]

The diff reads like an outline: files, in them their changes, and under each change its own lines. Each can be folded. Folding is the hiding of D-73 with another face, and the word is `folded` everywhere.

**The order.** Under a File's path stands each of its changes, and right under a change its lines. Until now all the changes of a File came first and then all its lines. Under a change stand its own changed lines, with up to three unchanged ones around each stretch. Lines of another change are never among them: the stretch ends there, with the thin line that stands wherever lines are left out. So each changed line stands under one change only, and never looks unchanged there. An unchanged one near two changes can stand under both. With `Whole file` on, the changes stand under the path and the whole File once below them, as today.

**The arrow** takes the place of the checkbox: `▾` before what is open, `▸` before what is folded. A click anywhere on the row does it, and so do Space and Return. A File has one before its path and each of its changes one before its name. A File with no change but `All of this file` has only the one before its path, and those words stand under it. A File without lines, such as a binary one, has none. A change of which no line changed, as can happen when a Function is only moved, has one and says `No line of it changed.` under its rows.

**A folded change** keeps its rows, without its lines. **A folded File** keeps its path, what happened to it, and its number of lines; its changes count as folded and their rows are gone. Opened again, each is as it was before. On the map the Block of a folded change says `folded` in place of `hidden`, and looks as D-73 says. Space there does what the arrow does, and opens the File too if that is folded.

**The bar** says `5 changes, none folded`, `5 changes, 2 folded` or `5 changes, all folded`. In place of `Show all` stand `Fold all` and `Unfold all`, each dim where it does nothing. `Fold all` folds the changes and leaves the Files as they are, so the outline is left; a File with no change but `All of this file` is folded with it, and its path stays. `Unfold all` opens the Files too. `Next change` and `Previous change` open one change, and its File if need be, and fold every other change. In a Step with one change that has its arrow too, and the bar has only `Whole file`, as before, and before it `1 change, folded` once it is.

**What stays.** A Step starts with everything open, whoever goes there, and nothing is stored. Claude is always given every change. A Function that you select on the map comes to the top of the diff by its first line, or by its own row if it is folded, or by its File's path if that is; nothing opens by itself. What D-102 and D-108 say of your place in the diff holds, with arrow for checkbox. An unchanged line that stands under two changes is remembered with the change it was under.

Amends D-73, D-102, D-108, D-111 and D-112, and D-117 for a folded File.

*Why:* “Navigating the changes is difficult as well. I'd like to collapse the changes.” Hiding did that already for one change, but a checkbox doesn't look like it, the lines stood far from the name they belong to, and a File couldn't be put away. Two ways, one to hide and one to fold, would be one too many. Everything starts open because D-15 promises that no Hunk is left out in silence; the bar keeps counting for the same reason.

*Way back:* The lines by change are one more query, and the old one stays, since Claude is given it.

**Changed by D-152** (2026-12-27): a click or Return on a folded Function or File on the map opens it. The arrow keys still open nothing.
