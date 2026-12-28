### D-181 What a pull request touched is a list [ENGINEERING 2026-12-28]

In the review window a list takes the place of the map of the whole System: `What this pull request touched`. The map that stays there is the one of a single Function (D-182).

**What Stephen has seen.** Stephen used a trial of it on Polyphony's #710, with the map of one Function behind it, and called the walk on that map “genius”. Of the list Stephen has said nothing against and nothing more. So it goes ahead, and can still change.

**What is Stephen's to decide.** D-80 and D-136 have the System, its Applications and its Files as levels that you zoom through, and the gate of Zoom 1 in `requirements/product.md` asks that you go from Polyphony into a function and back. Without the big map in the review window neither can be shown there. That changes only with Stephen's yes, in a pull request of its own that changes `requirements/`. Until then the big map stays one button away: APP-0031 can be built and leaves it there, and **APP-0032, which takes it away, waits for that yes.**

**What is in it**, from the outside in:

- **The folder** that Packages stand in, such as `edge/workers`, as a heading. Packages directly in the Repository come first and have none.
- **Each Package that the Pull request touched**, by the name of its folder. If its manifest gives another name, that follows in the colour of secondary text: `core` and then `core-rules`. The names of groups, such as “Fugue”, aren't used here.
- **Its changed Files of the current Step**, by their path within the Package, and in each File of code the Functions that changed, in the order of the diff.
- **Its other changed Files** by Step, one closed row for each Step that isn't the current one, in the order of the Steps: `Code, in step 4: 13 files`, `Tests, in step 7: 3 files`, `Documents, in step 8: 7 files`. It opens to its Files. The Files of the current Step have no such row and stand right under the Package, in their Step's place among the others. Files of tests and documents never have Functions under them.
- **The other Packages of that folder** in one line, `Not touched: git, index, mcp, store`, after those that were touched. It names 50 at most, and then `and 12 more`.
- **`(root)`** comes last, with the Files that are in no Package. It has the name that it has in the list of Steps.

A name from the Repository, in `Not touched: …` too, is shown as D-95 has it, so one with a line break or marks that turn text around stays one name.

A row has an orange dot if something in it changed, the lines at its right, such as `+17 −2`, and one of these words: `new`, `changed`, `only the comment` or `removed`; a File can also be `moved from` its old path, and a Function what D-183 says. An untouched Package has no dot.

**What is open at the start** is what the current Step has: its Packages, their Files of that Step and the Functions in them. Every other row is closed, and its counts say what is in it: `16 files, +412 −96`. The first row that the Step has stands at the top, as near as the list scrolls, with its folder's heading over it if there is room. The rows of the Step are tinted as its row in the list of Steps is. When another Step comes, its rows open and those that only the last Step had opened close. What you opened or closed yourself stays as you left it, but for the rows of the Step that comes: they open. So the Functions of the current Step are always there without a press.

**How high it is.** In a window of 900 the panes are 840 high. The list has a row of 40 above it, with its title, and one of 24 below it, with its keys. It needs no words below it as the map does, since each row says all of its own. That leaves 776, which is 35 rows of 22.

| Pull request | Step | Rows from the Step's first Package to its last row |
| --- | --- | --- |
| #538, 64 Files | 4, `fermata`, the one with the most Functions | 34: the Package, 13 Files and 20 Functions. All in view |
| | 7, the tests of 5 Packages | 34: 5 Packages, 18 Files, a closed row for the code of each of the 5, `motif-fugue`, one heading, and two lines of what wasn't touched on two rows each. All in view, with one row to spare |
| | 1, `(root)` | 19: the Package and 18 Files. All in view |
| #710 | 2, `fugue-core` | 16: the Package, 4 Files and 11 Functions. All in view |
| Orrery's own #209 | 2, `app`, 33 Files and 209 Functions | 243. It begins at the top, and the rest is a matter of scrolling |

**A Repository with few Packages.** Orrery itself has seven, all in `crates`. A pull request in one of them shows one open Package and `Not touched: …` with the six others. A Repository without a workspace is `(root)` alone. Then its row stands first and there is no line of what wasn't touched, because there is nothing to say. The list of its changed Files does the work.

**A press** on a File or a Function of the current Step brings its lines to the top of the diff and opens what is folded there, as going in on the map does today (D-152, D-158). On one of another Step it selects the row, and `Go to step N` stands at the row's right; that moves the Marker and then brings the lines. A press on a Package or on the row of another Step opens or closes it. A File has an arrow that does so for its Functions. The row of what the diff was last led to is marked in both panes. `Next change` marks the row of that change and brings it into view. It doesn't take the focus.

**Without a mouse.** Tab reaches the list as it reached the map. Up and Down select a row, Right opens it or goes to the first row in it, Left closes it or goes to the row it is in, and Return is the press. In the accessibility tree it is a tree, `What this pull request touched`, and a row says its kind, its name, what happened, its lines, its Step and whether it is open: `function fugue_page_index, new, +12 −0, in this step`.

**It is never empty.** A Pull request without a changed File doesn't open, and the window says why, as today. Before one is open there is no list.

**Limits.** 500 Functions of a File and 2,000 rows in all, open or not, counted from the top, and then `140 more functions` or `1,200 more are not shown`. A Step's rows are counted first, so they are never the ones left out as long as they are under 2,000. Both numbers are chosen, not measured; the largest in the table above is 243 rows for a Step.

**The big map**, once Stephen has agreed, isn't in the review window any more, and nothing there leads to it. The code of it stays, for a tour of a codebase that an agent leads. What D-137, D-138, D-147, D-149 and D-150 say of the System, of groups and of Files holds there. Folding from the map (Space, the grey pin) goes with it from this window; the diff has it. The map no longer goes along with the notes as D-153 has it: the steps of a note light up if the map of their Function is open (APP-0028).

**Views and Tours** (D-139) have places on the System, an Application and a File, and Claude is told to start at the System. In a review window without those floors they can't be shown there. So SVC-0011, APP-0024 and MCP-0005 aren't started until the second plan says where a Tour is shown, and what comes after them waits too: CORE-0017, STO-0005, SVC-0013, MCP-0007 and APP-0029.

Takes the place of D-158 in this window, but for `Go to step N` and what leads the diff. Changes D-139 and D-153 as said above.

*Why:* After the walk of #710 Stephen called the map “more ‘decoration’ than functional” until one is in a function, and said: “Knowing all the root packages is useful and which ones changed … maybe having a directory list style and then when you open a function you get a map.” Finding `publishing` on the map was “near impossible”. The list says in words what the map said by place. A fresh agent that used the trial found `publishing` far down in the list, since everything that changed was open. That is why only the current Step's rows are.

The Files and Functions of three pull requests were counted with the service itself, at 58111b8b, 4740416 and Orrery's e21e0f55. That a list of 243 rows can be read hasn't been tried.

*Way back:* The World is made as before, and the map draws it as before. Putting it back is one place in the shell.

**Settled by D-189** (2026-12-28): Stephen agreed that the big map leaves the review window. Views and Tours wait for a milestone of their own, and the questions (CORE-0017 and what follows it) are taken not to wait for them.
