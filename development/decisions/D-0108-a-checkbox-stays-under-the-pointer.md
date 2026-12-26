### D-108 A checkbox that you press stays where it is [ENGINEERING 2026-12-26]

If you press the checkbox of a change, by mouse, by key or through the accessibility tree, the diff stays scrolled as it is, and the line that `Next change` or `Previous change` went to isn't remembered any more. It stays so when there are more or fewer lines below. Only when the diff has too few lines left to be scrolled that far does it move, by as little as it takes. One that isn't in view comes into view first, since it gets the focus. A press of Space on the map and `Whole file` leave the remembered line as D-102 has it.

Changes a sentence of D-102: hiding a change and showing it again leads back to the line at the top, and no longer to a line that `Next change` went to and that stood further down.

*Why:* Tried in the real window (FU-0072). After `Next change` the diff of one small change fits in the pane, so its line is remembered and not at the top. A click on the checkbox of another change brought that line to the top, and the checkbox went 126 up from under the pointer. The next click there hides or shows some other change.

*Way back:* One condition in `app::panels::diff`. Nothing is stored.
