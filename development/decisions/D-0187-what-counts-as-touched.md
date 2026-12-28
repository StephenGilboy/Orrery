### D-187 What counts as touched [ENGINEERING 2026-12-28]

What D-181 leaves open for the list of what a Pull request touched:

1. **Touched** is a Package with a changed File, one that a changed File was in and isn't any more, and one that only one Commit has. The rest are the others of their folder, and both Commits have each of them.
2. **A File in another Package than before** stands in the new one, once, and with its old path if it was moved. The Package it left names it in `moved_out`, so that the window can say why that one is touched. Its lines count where it stands. A Package with nothing but that has an orange dot too, and is `changed`.
3. **Only Files of the Diff count.** If a manifest makes a folder a Package, the Files in it that didn't change aren't listed anywhere. The new Package says that only the head has it, and the one around it is touched only if something else in it is.
4. **`(root)`** is always in the list, and last. If nothing in it changed it has no Files, and so no dot.
5. **The name in the manifest** counts as another one if its text differs in any way, so `@polyphony/fugue` is shown behind `fugue`. If only that name changed, the head's is shown.
6. **Order.** Folders and Packages sort by the text of their path, as everywhere else.
7. **`only the comment`** is said of a Function alone. A File is new, changed, removed or moved, as the Diff has it.

Adds to D-181.

*Why:* `Not touched` would be untrue of a Package that lost its only changed File, or that the head doesn't have any more. In the last 400 pull requests of Polyphony neither happened: two moved Files between Packages, and each changed something else in the Package that lost them. Eleven had a new Package, always with Files of its own. A comment outside every Function, such as `//!`, is a changed line like any other to the Core, so of a File it can't be said that only comments changed.

*Way back:* All of it is in `core::touched`, and nothing is stored.
