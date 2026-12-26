### D-108 A checkbox that you press stays where it is [ENGINEERING 2026-12-26]

If you press the checkbox of a change, by mouse, by key or through the accessibility tree, the diff stays scrolled as it is. A line that was remembered from further down or up, such as that of `Next change`, `Previous change` or `Whole file`, isn't remembered any more. What is at the top then is.

The diff moves all the same in three cases. If it has too few lines left to be scrolled that far, it moves by as little as it takes. A checkbox that isn't wholly in view comes into view first. And if the lines of an earlier choice are still on their way, the diff may move when they come.

A press of Space on the map and `Whole file` leave the remembered line as D-102 has it. This changes one sentence of D-102: hiding a change and showing it again leads back to the line that was at the top, and no longer to a remembered one that wasn't.

*Why:* Tried in the real program (FU-0072). After `Next change` the diff of one small change fits in the pane, so its line is remembered and not at the top. A click on the checkbox of another change brought that line to the top, and the checkbox went 126 up from under the pointer. The next click there hides or shows some other change.

*Way back:* Two conditions in `app::panels::diff`. Nothing is stored.
