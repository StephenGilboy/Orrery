### D-149 The new map in words [ENGINEERING 2026-12-27]

**Where you are.** You are on the floor of the deepest thing that has the middle of the view on its ground and is more than half open, which is from a size of 0.54 on (D-147), and that all things around it are too. If there is none you are on the System's. The names inside a thing and the line on its empty floor come at that same moment.

**The line on an empty floor**

| Floor | Words |
| --- | --- |
| The System without groups | `Nothing to show` |
| A group without drawn Files | `No files drawn here`, and what isn't drawn: `No files drawn here: 12 files of tests didn't change`, `No files drawn here: 3 files didn't change` or `No files drawn here: 12 files of tests and 3 other files didn't change` |
| A File without drawn Functions | `No functions drawn here`, or `No functions drawn here: 12 tests didn't change` |
| A Function | `Nothing here yet` |

It never says that a File has no Functions, because Orrery reads two languages only (D-112).

Its middle is that of the rectangle around the part of the floor that is in the pane. It is written in Inter, 13 high or as low as 10, on up to three rows of at most 0.9 of that rectangle's width. All of it is on the floor and in the pane, and off pins, solids and names. It looks for room after the selected thing's name and before all others. Where it has none, as where only a corner of the slanted floor is in view, it is left out. It comes and goes with the names inside.

**What a reader hears** is a list, `Map`. First in it is a text that says where you are, such as `You are in Polyphony › Counterpoint › calls.rs`. A group and a File have the name there that they have on the map, and a Function its whole name. On an empty floor the line follows, whether or not the eye has it, and otherwise an item for each thing on the floor, in the pane or not, in the order of the World. An item is made of these, with a comma between:

| Part | Words |
| --- | --- |
| Kind and name | `application`, `library` or `package` and its name; `shared packages` or `root` alone, because their names say the same; `file of code`, `file of tests` or `document` and its whole path; `function` or `test` and its whole name |
| What happened | `new` or `removed`, by which Commit has it; else `its code changed` for a File or a Function; `only the comment above it changed` for a Function that isn't a test and has another change; `changed` for a test, any other File and a group; nothing if nothing changed. With nothing changed in it only a group is `new` or `removed` |
| Its Steps | `in this step` if the current one is among them, else `in step 2`, `in steps 2 and 3` or `in steps 1, 2 and 3` |
| A grey pin | `folded` |
| A dashed outline | `not in this version` |

The reader is on the selected thing if it stands on this floor, and otherwise on the text that says where you are. Of a name the first 1,000 characters are told, and `…`. Odd ones stand as their number, as `told` has it (D-95).

Adds to D-138 and D-140, and changes the order in which names look for room in D-147.

*Why:* The camera names the thing it was sent to, which can be closed or out of sight after a drag, so it doesn't say where you are. Two Files of one name stand on two grounds for the eye, and a list has no ground, so it has the whole path. `folded` is the one word for a change that you put away (D-130), and “left out” is said of what isn't drawn. The World knows of a test and a document only that something in them changed, and the diff says the rest. A Function that only the base has can be one that the head's File, no longer text, can't show; nobody can say that it was removed.

*Way back:* The words are one module in the app, `zoom/words.rs`, and nothing is stored.

**Amended by D-177** (2026-12-28): where you are goes on with the steps that you are in.

**Amended by D-183** (2026-12-28): the word for a new Function whose code mostly comes from another one.
