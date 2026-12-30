# The Pull request view

What the window looks like. It began with the board “Pull request walkthrough” of the Phase 1 design board (D-01); the map is that of D-136. The board itself is a file in the Claude project and is not in this repository. Where the plan or a decision differs from the board, this page follows the plan. The APP stories draw what is here, and a reviewer compares each stored snapshot image with it.

## Layout, at 1440 by 900

- A top bar, 60 high: the Repository's name, a tag with the number (`PR #565`), the base and head as short ids (`ca7b004 → bafd109`), and at the right the buttons “Diagnostics” and “Pick another pull request”.
- Under it three panes: steps 420 wide on the left, the list of what was touched 580 in the middle, or the map of one Function in its place, the diff 440 on the right. A wider window gives its extra width to the middle and the diff, as 580 to 440. A narrower one takes it from them the same way, and the steps never have more than 40% of it (D-97).

**Steps pane**, top to bottom: the title. Under it what may be missing from the diff, if anything (D-128), and the button “About this pull request”, which shows the description in the room of the map and the diff (D-127). “Step 1 of 3” and “Understood 0 of 3” over a bar with one segment per Step. The step list, each row with its number, its title and what it holds, the current one tinted. The Narration, under a “generated” label, or the message of D-126 with a button that copies it. At the bottom the buttons “Back”, “Next step” (the main one) and “Understood”.

**List pane**, top to bottom: a row 40 high with the title; the list; and 24 for its keys. It is there when a Pull request opens. It is described under “The list of what was touched” (D-181, D-188).

**Map pane**, in its place after a press on “Open its map” in the row of a Function, in the list or in the diff, or on M (D-199), top to bottom: the row with the button “What was touched” and the way to where you are, 40 high, or 72 where it needs two rows; the map; and 97 for the words for one thing and the keys. It holds that one Function, and nothing is selected when it opens. In a low pane the map gets less first, and without room for it the words below go. It is described under “The map of one Function”.

**Diff pane:** for each File of the Step its path, then each of its changes with its own lines right under it, and a gap where lines are left out (D-130). The sign has a column of its own. The pane holds about 58 characters of a line; a longer line wraps in full, and only its first row has the sign and the line numbers. Above it a bar that stays in view says how many changes are folded and has “Fold all”, “Unfold all”, “Previous change”, “Next change” and “Whole file”. An arrow before each File and before each change folds it away and opens it again (D-130). A File has the picture of a page before its path and a Function a green block before its name, and what happened to either stands under it, in the same words here and on the map (D-146). [An older mock-up](one-change-at-a-time.png) has checkboxes that hide a change in place of the arrows (D-73), and the words from before D-146.

## Colours

| Use | Value |
| --- | --- |
| Text; secondary text | `#0E1A2B`; `#4A5565` |
| Pane; tile background | `#FFFFFF`; `#F3F5F7` |
| Behind code in an explanation | `#E3E8EE` |
| Main button; current Step's tint; done segment | `#B93F0B`; `#FDEBDD`; `#D9480F` |
| Map background; the System's floor; its edge | `#0E1A2B`; `#16263B`; `#3A5375` |
| Text on the map; the keys below it | `#E8EEF6`; `#DCE5F0` |
| What changed on the map: outline and pin; the number on the pin of another Step | `#FF8A3D`; `#FFB98A` |
| Added line: background; text | `#DDF0E4`; `#0C5A2A` |
| Removed line: background; text | `#FBE3DF`; `#8A1C0E` |
| Picture of a File: page; its corner; its outline and the sign on it | `#D6E0EC`; `#9AA1AA`; `#4A5565` |
| Picture of a Function: block; the letter on it | `#2A9D8F`; white |

The cubes, pages and blocks of the map, their floors and a grey pin have the colours of D-147.

## The steps pane

- The title has three rows at most, with `…` at the end if it needs more. Under it stands a small button, `About this pull request`, 24 high, with the colours of text and pane changed for each other while the description is shown.
- Between the two stands what may be missing from the diff, 13 high in the colour of secondary text, on as many rows as it needs: `Some changed files have names that Orrery can't show, so they are missing here.` and `Some moved files may stand here as one deleted and one new.` If both are so they are one paragraph, and if neither is, nothing stands there (D-128, D-143). Any other problem is only in the diagnostics.
- The bar's segments are filled for the Steps that are Understood; the others are outlined. The list shows five Steps at most, scrolls to the current one, and has `✓ understood` at the right end of a Step's row. The row of a Step of code has its Package's name first, such as `counterpoint`, and under it `What changed: 1 file, +10 −14`. The others have their title first, and under it the counts (D-112). A name that is too long loses its start, with `…` in its place, because the end is what tells `@polyphony/motif-fugue` from `@polyphony/motif-antiphon`; the counts and `✓ understood` stay whole.
- The Narration is in a frame on the colour `#F3F5F7`. Its first line is `generated by Claude`, with the name that its writer gave, or `generated`. A few marks in its text say how it looks (D-126, D-132), as in [this picture](explanation-before-and-after.png): the headline, 18 high on rows of 25, and labels, 13 on 18, both semibold; text, 15 on 23, with semibold words; code in a line, 13.5, on a grey of its own; items, with `•` or their number and their text 16 further in; and blocks of code, 13.5 on 20, on the same grey, which is 8 wider at the sides of the code and 6 above and below. Blank lines are 14 of free room, and an item or a label without one has 4 above it. Any other markup and every link is shown as typed, and nothing in the frame can be clicked. Line breaks stay, and a tab is four spaces. In the accessibility tree the frame is a group with that first line as its name, and in it stand the words without the marks that were read.
- In a Step without one stand `No explanation yet`, `Send this to Claude in the Claude app:`, the message of D-126 and the button `Copy the message`, with `Copied` beside it once pressed, until you go to another Step. Tab reaches it after the list. When it goes away while it has the focus, the list gets that.
- `Back` at the first Step and `Next step` at the last are dim. `Understood` is `✓ Understood` when it is on. A press on it is about what it showed when it was drawn last before the press: if the Marker goes to another Step meanwhile, nothing happens (D-106). A key that is held down counts once on all three.
- Why a command was refused stands in red above the buttons, on one row or, if the pane is narrow, on two. For a mark that can't be kept it is `This change to your marks can't be kept. Opening the pull request again can help.`
- The keys (D-95): with the focus anywhere in the pane, Left and Right go to the Step before and after, and Up, Down, Page Up and Page Down scroll what is above the buttons. The list has the focus at first. Tab goes from it to each button below it, and Shift+Tab to those above it. What has the focus has a dark line around it, 2 wide.
- In the accessibility tree the list is `Steps`, with a row such as `1, counterpoint, What changed: 1 file, +10 −14, understood`. `About this pull request` is a button that is on or off.
- A character that the fonts can't draw by itself, that can't be seen or that turns text around stands as its number, such as `[U+202E]`, underlined and in the colour of the main button (D-95).

## The list of what was touched

![The window with the list](../../crates/app/tests/snapshots/shell/window.png)

- In the row above it stands `What this pull request touched`, 14 high and semibold. Another Pull request starts with the list.
- Every row is 22 high. A folder is a heading in the letters of code and the colour of secondary text. Below it stand its Packages, semibold, each row one step of 16 further in than what it is in. `(root)` comes last, at the edge.
- From the left a row has an arrow, if there is something in it, an orange dot if something in it changed, the picture of a File or a Function as in the diff, its name, and what happened to it in the colour of secondary text: `new`, `changed`, `only the comment`, `removed`, `moved from old/a.rs`, for a new Function that came from another one `moved from publishPage`, or `most of its code is from publishPage` if that one still has its lines (D-183), and for a Package that Files left `changed, 2 files moved out`. A Package whose manifest gives another name has that before it. At the right are the lines, such as `+10 −14`, and before them the number of Files of a Package.
- What another Step has of a Package is one row, `Tests, in step 2: 1 file`. The Packages of a folder that weren't touched stand in one line, `Not touched: git, index`, which breaks between names.
- The rows of the current Step are open and have its tint. When another Step comes, its rows open and come to the top, and what only the last one had opened closes. What you opened or closed stays (D-181).
- The selected row has a thin line around it. The row of what the diff was last led to has a bar at its left, as in the diff. If it has no row, or stands in one that is closed, the nearest one around it has the bar.
- In a narrow pane the lines stay whole. An old path, an old name and the name in the manifest give way first, with `moved` left of the words before it, or `new` for a copy, then the number of Files, then what happened, and then the name, which loses its start. The pointer on anything that was cut shows all of it: a row, a heading and `Not touched: …`. For who uses keys alone it stands beside the selected row, with the heading of its folder if that is cut, while a key selected the row and the list has the focus (D-188, D-199).
- A click on a File or a Function of the current Step opens it in the diff and brings its lines to the top. On one of another Step it selects the row, which then has the button `Go to step 2`, or `Step 2` in a list narrower than 480, in the place of its lines. On any other row, and on an arrow, it opens or closes that.
- The row of each Function ends with the button `Open its map`, or `Map` in a list narrower than 480. What gives way does so for it too. For a reader it is `Open the map of publishing`, and the pointer shows `Open its map (M)` (D-199).
- The keys: Up and Down select a row, Page Up and Page Down one a page further, Right opens it or goes to the first row in it, Left closes it or goes to the one it is in, Return does what a click does, and M opens the map of the selected Function. Below the list stands `↑ ↓ select   → open   ← close   Return see its lines   M open its map`, or `↑ ↓ → ←   Return lines   M map` where that has no room. With the focus on the list there is a dark line around it, 2 wide.
- In the accessibility tree it is a tree, `What this pull request touched`, with every row, in view or not, such as `function claims_for_routed, changed, +3 −8, in this step`, which is selected or not, and expanded or not if it has an arrow.

## The map of one Function (D-182, D-199)

![The map of one Function](../../crates/app/tests/snapshots/zoom/only.png)

- `Open its map` in the list or in the diff, or M with the focus on the row, puts the map of that Function in the place of the list, and the map gets the focus. The diff stays at the same line. From the diff another one takes the place of the one that is open.
- Each opening is a new one: in front of the Function, with After shown, or Before if only the base has it, and with nothing selected. One that can't be taken apart shows the reason (D-176).
- A new Function whose lines came from another one opens beside that one (D-183, D-206): only the steps that differ are new, and `Before` has the steps, the code and the name of the other one, in the row above the map too. If the other one can't be taken apart, or until the steps are read, all is as for a new one, and `Before` says `not in this version`. The line below the map says where it came from either way.
- Nothing around the Function is drawn. Zooming out ends where its floor fits the pane, and so does dragging. `0` goes there.
- Escape on its floor, and the button `What was touched` above the map at any time, go back to the list. The focus is on it, the row of that Function is selected and in view, and what was open still is. What was closed around it opens, and closes again when another Step comes. In a step Escape goes out one floor, and a held Escape stops at the Function's floor.
- `Next change`, `Previous change` and another Step leave the map as it is. Back in the list the mark is at what they went to.
- Nothing on this map leads the diff, Space does nothing, and no pin is grey. `Go to step 2` stays below it.
- The row above it starts with the Function. In a long way of steps `…` stands after its name. The keys below it are `Click or Return in   Esc out, then to the list   Arrows select   + − zoom   0 all   B before, after`.
- `Follow slug` begins below it as before, and going back to the list ends it.

What is drawn in it, its words and its keys are in “The map in words” and “Going in and out on the map”. The map of the whole System, which those begin with, is not in the window. It is still drawn by the example `zoom` and the tests, for the Tours.

## About this pull request

- The title and the description of the Pull request, in the room of the map and the diff (D-127, D-141). [This mock-up](window-after-the-walk.png) shows it. It is there when a Pull request with a description opens and no Step is Understood, and whenever its button in the steps pane is pressed.
- In a column of at most 760, in the middle of the view, with 24 free beside it at the least, stand the whole title, 23 high; the totals in the colour of secondary text, such as `10 files, +184 −35: 1 of code, 5 of tests, 4 of paper trail`, without a Kind that has no File; the sections of the message, each under its heading, which is a label; and the main button `Go to step 1`, with the number of the current Step. A thin line in the colour `#F3F5F7` parts the view from the steps.
- The text has the marks and sizes of an explanation, but no headline: a line that would be one is a label. Lines that follow each other are joined to one paragraph or one item, with a blank for the break, but for the cases in D-127 and D-141, such as trailers and lines of code.
- `Security`, `Tests` and `Reviews` are folded at first: a row 35 high with an arrow and the heading, 13 high and semibold in the colour of secondary text, between two thin lines in the colour `#E3E8EE`. A click on it, Space or Return opens it, with its text below, and folds it again; a key that is held down counts once. Folded rows stand below each other with nothing between. What you opened stays open while the Pull request is. A heading with no text under it has no arrow.
- Nothing in the text can be pressed. Of more than 100,000 characters the first 100,000 are there, and then `12,345 more characters are not shown.` in the colour of secondary text. Without a description `This pull request has no description.` stands there.
- It goes away with its button in the steps pane, with either `Go to step 1`, with Right, with Escape wherever the focus is, with a click on any Step of the list, and whenever the Marker moves. The map and the diff are then as they were left. If the focus was in the view, the list of Steps gets it.
- While it is there the main button below the steps is `Go to step 1` too, `Back` and `Understood` are dim, and Left does nothing. In a pane too narrow for the three buttons they have less room around their words, from 28 down to 8.
- A press is about what was drawn when it began: if the view has come or gone since, the buttons that depend on it and Left and Right do nothing. A Right or an Escape that put it away does nothing more until it is let go.
- Tab goes to the view after the buttons of the steps, then to each row that folds and to its button, which come into view. With the focus on any of them, Up, Down, Page Up and Page Down scroll the view as they do the diff. A click on it gives it the focus.
- In the accessibility tree it is a group, `About this pull request`, in which the title and the headings are headings and each section is one text with all its words, in view or not. A section that folds is a button with its heading as the name, which is expanded or not, and its text is there only while it is open.

## The diff pane

- Before the path of a File stands the picture of a page, and before the name of a Function a green block with a white `f`, each 16 by 16 (D-146). The page is as on the map: lines on it for code, a tick for tests and `¶` for the paper trail. For what isn't there any more, a removed Function or a deleted File, the picture has a dashed outline and no fill. None has the orange of a change. The accessibility tree has the word `file` or `function` in place of the picture.
- For each File its path on the tile's background, then each change with its lines right under it: those it adds and removes, with up to three unchanged ones before and after, up to a line of another change (D-130). An unchanged line near two changes stands under both. Between two places of a change is a thin line, and before the next File a free row. With `Whole file` all lines stand once below the changes of the File. Every row is 18 high.
- Under a change that adds no line and removes none stands `No line of it changed.`, in the colour of secondary text. Where lines are missing that is said once, below all changes of the File (D-148).
- A line has its number, 10 high, its sign and its text. The number is that in the head, or in the base for a removed line. With numbers of three digits 58 letters fit. A longer line goes on below, after a blank if the row has one that follows a word, with no number and no sign. A blank at the end of a line can't be seen.
- `No newline at the end of the file` stands under a last line that doesn't end.
- What happened to a File as a whole stands under its path, in a row of its own and in the colour of secondary text: `New file`, `File deleted` or `Moved from old/path.rs`. A path could have the same words in it, so they aren't beside it.
- Under that, or under the path if nothing stands there, a File whose code couldn't be read in full before or after the change says so in the same colours: `Orrery couldn't read all of this file's code, so a function may be missing on the map.` And after it, unless the File says that lines are missing or are not shown: `Every changed line is here.` (D-128, D-143). It takes as many rows as it needs, and isn't a stop for Tab.
- A File and each change of it has an arrow at its left, 8 wide and in the colour of secondary text: down while it is open and to the right once it is folded (D-130). The arrow of a File stands 5 from the edge of the pane, its picture 18 and its path 39. At the right of the path are the lines of all its changes, such as `+10 −14`.
- A change stands under that: its arrow under the File's picture, the green block, its full name, and at the right its lines, such as `+3 −8`, with `Open its map` before them, or `Map` in a pane narrower than 400 (D-199). `Rest of the file` has no such button. The row under the name says what happened to it, begins where the name does, and is part of the change: `New function`, `Function removed`, `How it is called, or what it gives back, changed`, `Its code changed` or `Only the comment above it changed`. For a new one that came from another it is `New function, moved from publishPage`, or `New function. Most of its code is from publishPage` if that one still has its lines (D-183). Each takes as many rows as it needs. All but the name has the colour of secondary text. The lines outside every Function are `Rest of the file`, or `All of this file` if no Function of the File changed, in one row with no picture. The latter has no arrow of its own, since its File's does for both, and a click on it folds the File. A File with no changed line and no changed Function has no such row, no arrow and no lines at the right.
- A click anywhere on the rows of a File, which are its path and what is said of it, or of a change folds it or opens it again, and so do Space and Return with the focus on it. A folded change keeps its rows and has no lines under it. A folded File keeps its path and what is said of it, and has no changes under it. A File that is opened again has the same changes folded as before.
- The rows of the change that the diff was last led to have a bar at their left, 3 wide and in the colour of a done segment, and so has the path of a File, or of a folded one with that Function. It stands over the line around what has the focus. In the accessibility tree the words of that change or path end with `, the one you went to`. That is what you last pressed in the list, or the change that `Next change` went to. It goes when the Marker moves, but for `Go to step 2` (D-158). The map leaves it.
- Pressing a changed Function of the Step in the list brings its first line to the top of the pane, and a File its path, as near as the pane scrolls. A Function without a line here brings its own row. A folded Function opens with its File, and a folded File opens; each other change stays folded or open by itself, so the others of that File are as they were before it was folded (D-152). Until the lines are read the last one that you went to counts, and a scroll, an arrow, `Fold all` or `Unfold all` calls it off (D-117). The arrows in the list leave the lines where they are.
- In place of lines, in the colour of secondary text:

| The File | Words |
| --- | --- |
| Is binary | Before or after the change it is a binary file, so its lines are not shown. |
| Is larger than 2 MB | Before or after the change it is over 2 MB, so its lines are not shown. |
| Is a symbolic link | Before or after the change it is a symbolic link, so its lines are not shown. |
| Is a submodule | Before or after the change it is a commit of another repository, so its lines are not shown. |
| Was only moved | Moved. Its text is the same. |
| Has another mode | Only its mode changed, such as whether it can be run. |
| Is empty | An empty file. |
| Is beyond a limit | Lines are missing here: +12 −3. This step has more than can be shown at once. |

- The first four begin with `After the change it is` for an added File and `Before the change it was` for a deleted one. For any other it isn't known on which side it is so, and code can stand on the other (D-103).

- Until the diff is there: `Reading the diff`. If it can't be read: `The diff can't be read: `, the reason, and the button `Try again`, which Tab reaches after the bar.
- The keys (D-95): with the focus on it, Up and Down go by three rows, Page Up and Page Down by its height less two rows, and Left and Right to the Step before and after. The same keys do the same on the bar and the arrows. Tab goes to the pane after the buttons of the steps, then to the bar and to the arrow of each File and each change, which comes into view, and after that of a Function to the button for its map. M on either opens the map. A click gives the pane the focus.
- In the accessibility tree it is a group, `Diff of Step 1 of 3`, with the lines in view, such as `+    let x = 1;`. Every File and every change with an arrow is a button in it that is expanded or not, in view or not, such as `file src/a.rs, +10 −14` and `function claims_for_routed, its code changed, +3 −8`. A change has its File as its description, such as `file src/a.rs`. What is folded with its File isn't there. After a name the words begin with a small letter, and on their own with a capital.

### The notes of an explanation

- A note stands right above the first of its lines, as near as D-153 has it, in a frame like that of the Narration, 5 from both sides of the pane (D-153, D-167). Its first line is `2 of 6 · generated by Claude`, 12 high. Below that stand its lines, the part of a line if it has one, on the grey of code, and its words: `Line 148, scopes: …`, `Lines 139 to 142: …` or `Old line 118: …`, 15 high on rows of 23 as in the Narration. It takes as many whole rows of the diff as it needs.
- By change it stands under the change that its lines stand under, and with `Whole file` above them in the File. If the change or its File is folded it is folded too, in both. Where none of its lines is shown though nothing is folded, it stands under the path of the File and says `Its lines aren't shown here`, and at the very top if the Step has no such File.
- Right of the first line, or below it in a narrow pane, are its buttons, each 24 high. The first line ends with `…` before them if the name of the writer is long, with at least its first 28 letters there, as in `2 of 6 · generated by Claude`. A screen reader hears all of it. Until you have been at a note of the Step each has `Start at 1 of 6`, which leads to the first. After that the note you are at has `Back`, dim at the first, and `Next` in orange, and any other `Go on from here`, which makes it the one you are at. The last has `Back to 1` in place of `Next`, which leads to the first and isn't orange. The only note of a Step has `Start here` whenever you aren't at it, and `Back` alone, dim, when you are (D-182, D-202). Below the frame of the Narration, over the whole width of the steps pane, stands `Go through the code (6)`, which leads to the first. Each opens the File of the note and the changes that its lines are of, turns `Notes` on, puts the view of the description away, and brings the note to the top. No other change opens or folds, no command is sent, and the map stays as it is.
- The note you are at has a frame of 2 in the colour of text, any other one of 1 in that of secondary text. The lines that it is about stand on light yellow (`#FFF1B8`) with a bar in the colour of text at the left, 3 wide, and letters in that colour. Their sign keeps its colour. They are lit while the note is among the rows, in view or not. If the note is about a part of a line, that part has letters in the colour of the pane on the colour of text, on each row that it goes over.
- Under the words of the last note stands, in the letters of its first line, how many changes of the Step have no note, such as `5 of the 8 changes here have no note`, and nothing if all have one (D-153).
- While you are at a note, any other below it that stands among its lines or before the twelfth row of code after it has only its first line, in two rows, or in four where a narrow pane has its button below that. A screen reader hears all of it.
- A press with the mouse is for what the button said when it went down, also if another explanation comes before it is let go.
- The first time that you go to a Step with notes, its diff opens with note 1 at the top, or as near to it as the pane scrolls, though others can stand above it (D-182). You aren't at it: nothing is lit and the focus stays. Notes that came while the lines were read, or while something else stood in front of the diff, count (D-202). If you scroll, fold, press `Fold all`, `Unfold all`, `Previous change` or `Next change` or put the focus on an arrow or a button among its rows before that, you stay there. If a row of the list or `Go to step N` led you there, the diff opens at that File or Function. Notes that come later move nothing.
- When you come back to a Step, the line or the note that was at the top is there again, and you are at the note that you were at, if the one with its number has the same lines. That lasts while the Pull request is open.
- The words in it can't be pressed and don't have the focus, no mark in them changes how they look, and what can't be seen or drawn stands as its number, a line break too.
- The notes are those of the explanation that the diff was read for. Another one with the same lines is there at once, and one with other lines as soon as they are read, or when that fails. The line or the note at the top stays (D-102): if a note goes, what is below it takes its place.
- In the accessibility tree it is a group, `Note 2 of 6, generated by Claude`, with its lines and its words as a label, and its buttons, which say where they lead: `Next, to note 3`, `Start at 1 of 6, to note 1` or `Back to 1, to note 1`. Tab goes from the bar through the buttons in view and the arrows from the top down. After a press the focus is on `Next` of the note that it led to, on `Back to 1` at the last, or on `Back` at the only one, unless you put it somewhere else meanwhile. Where another explanation takes one of the two buttons away, the one that is left gets it. If the note goes, the diff gets it.

### The bar above the diff

- It stays in view while the diff scrolls. `2 changes, none folded`, `2 changes, 1 folded` or `2 changes, all folded` stands in it, with `Fold all` and `Unfold all` at the right, and under them `Previous change` and `Next change`, with the checkbox `Whole file` at the right, and `Notes` before it if the explanation of the Step has notes (D-167). The change in a folded File counts as folded. In a Step with fewer than two changes it has only the checkboxes, and beside it `1 change, folded` once it is. All of them are 24 high. What doesn't fit in a row has one of its own.
- `Fold all` folds every change and leaves the Files open, so that the Step reads as a short list of Files and Functions. `Unfold all` opens every change and every File.
- Under them is a row 18 high for the name of the only change that is open (D-112): that of its Function, or that of its File with `, rest of the file` or `, all of this file`. It has the picture, the letters and the colours of the change's own row or, for a File, of its path's. A name that is too long loses its start, with `…` in its place, and what is said of a File stays whole. With none or several open it is the Function or the File that the diff was last led to, folded or not, a File by its path (D-118, D-158). Without one the row is empty, and the accessibility tree has nothing of it. The room stays, so that the arrow you press doesn't move. A screen reader says the name of the one that is open when it changes, and not that of the other, which the map says. While the bar says `Reading the diff`, it is that of the change to come. A Step with fewer than two changes has no such row.
- `Next change` opens the change after the only one that is open, with its File, and folds every other; if none or several are open, the first. `Previous change` goes the other way and starts at the last. The first line of the change goes to the top of the pane, with the notes right above it, or its own row if it has no line (D-148), or as near to it as the pane scrolls. The list marks and selects its row (D-188), or the map, if that is there, goes into its Function, or into its File for lines outside any function. The focus stays on the button (D-158). An arrow leaves the map.
- A button is dim where it does nothing, and keeps the focus. Return does what Space does, and a key that is held down counts once (D-102).
- What you fold or open changes at once, since the lines of every change are there. Only with `Whole file` on is each choice read. Until its lines are there, those of the one before stay, and the bar says `Reading the diff`. A screen reader says the sentence when it changes.
- `Notes` puts all notes away and brings them back, and reads nothing. Off, it stays so until another Step comes.
- Another Step has everything open, whoever moved the Marker, and opens at its first line, at its first note or where you left it (D-182). `Whole file` stays as it is there, and in the next Pull request.
- `Whole file` shows every line of the Files and not only those near a change. When it is pressed, something is folded or opened, or the pane gets another size, the line at the top stays where it is. If its change is folded, the change's own row stands there, or the path if its File is folded (D-148). If it isn't shown any more for another reason, or with `Whole file` on, the next line of its File that is stands there, else the last one, else the path. All of it is as near to that as the pane scrolls, and the line is remembered until you scroll (D-102). An arrow that you press stays where it is, as far as the pane scrolls (D-108).

## The code of a whole Function (D-184)

It stands in the place of the diff while you follow a value.

- Above the code, on the colour of a tile and 46 high, the Function's name in 13 and its path below. One that is too long loses its start.
- A line looks as in the diff: its number, its sign, and its text in rows of 18 that end at a blank. An added or removed one has the diff's tint and colour, any other one the colour of the pane.
- A line of the step that you are at has the yellow of the lines that a note is about, dark letters and a dark bar of 3 points at the left. Its sign keeps its colour, so lit and changed are both seen.
- A name that counts there stands on a box of a stronger yellow, `#FFCC33`.
- The code moves by itself only when you go to another step or to the other version, and then as little as brings the first lit line into view, and the others if there is room. At another width the line at the top stays.
- `Tab` leads to it, a reader calls it `Code of publishing`, and the keys of the diff scroll it. A line that is lit is told with `, of this step` at its end.
- Without code it says `This function isn't in the version before.`, or `after`, or `The code of this function can't be read.`, and is called `Code`.

## Following a value through a Function (D-184, D-190)

On the map of a Function whose steps are known, from top to bottom: the row with the way to where you are, what goes in, the map, the card, and a row of buttons.

- `What goes in` with a button for each input, its name and its Type, in two rows at most. The others are in a list behind `4 more`. `Every step` ends the row. The picked one is filled with `#4B3596`, and pressing it again ends following. So does the button `What was touched`.
- Below it, 40 high and in the colour of the map's ground, is the room for `Called by`, for each Function with a step that Claude can explain (D-218). It is always kept, so the map stays where it is. With a route it has `Called by`, a button for each Function in the font of code on `#16263B` with a line around it, `›` between them, and `generated by Claude` in the colour of the keys. What has no room gives way: the writer's name first, then the Functions that enter first, which go behind `2 more`, then the letters of the nearest one. The one whose code is open has a white edge, and what has the focus a white line of 2 around it.
- A press on one puts its code in the place of the diff or of the followed code, below a row with `Close`. Nothing in it is lit. Until it is there it says `Reading the code`, and if it can't be read, why, with `Try again`. `Close`, Escape on the name or in the code, a second press and every move of the walk bring back what was there.
- Until one is picked, the words for one thing and the keys stand below the map as always, and below them the main button, such as `Follow slug`, or `Go through every step`.
- Then the card has their place, 118 high, or down to 80 so that the map keeps 160. It names the step, what it uses of the value and where that comes from, what it gives, and for a decision what each way does. What doesn't fit scrolls, with the wheel, or with Up, Down, Page Up and Page Down while one of its buttons has the focus. `Go into it: 3 steps with slug` has a row of its own at its end.
- Behind the step's name and `new`, `changed` or `removed`, which are in the colour of a change, stands `can end here` or `can end inside` in the colour of secondary text (D-203). A step that calls something has a row `Calls`:

| Known | The card |
| --- | --- |
| In this file | `publishPageIndex, in this file`, with the Function's name |
| In this Function | `in this function` |
| Imported | `imported. Orrery doesn't know where it leads.` |
| Not known, one call | `Orrery doesn't know where its code is.` |
| Not known, several calls | `3 calls. Orrery doesn't know where their code is.` |

- What Claude said of the step stands in the card on `#E3E8EE`, and nothing else there does (D-217). Its line is the first row, with `generated by Claude` behind it in the colour of secondary text: the name that the writer gave, or `generated` alone. What a name holds stands behind the name in `Uses` and `Gives`, and what the end of the call means behind the way that ends it, both in “…”: `next: “the new list of public pages”, made by publishPageIndex, from slug`. If more than one way ends the call it is `Where the call ends: “…”` after them. A stop without a line that has any of the others ends with `generated by Claude`. A Function that only Claude names for a call is `asking, in asking.ts, generated by Claude`.
- On `Before` of a Function that the head has, none of this is there, and the card ends with `Claude's words are about the version after.` When something new is said the card has it where you are, scrolled as it was.
- Below it `4 of 13` at the left, and `Back`, in a step `Back out`, and the main button at the right: `Next`, at the end `From the start`, or in a step `Back out`.
- Beside it the code of the whole Function takes the place of the diff with its bar. When following ends the diff is back as it was.

On the map the steps that have nothing to do with the value are faint, at 0.22, with the arrows and lines that lead to them, and so are their names, which are placed last. The stop you are at is the selected part: it has the white line, its whole name, and the lines of what it uses. The map goes to it only if it isn't in view.

| While a value is followed | |
| --- | --- |
| Click a step | Goes to that stop, or selects a step that is none |
| Click the stop you are at, or Return at a step | Goes into it, if it has steps in it |
| Click a faint step that you selected with a click before | Goes into it, if it has steps in it |
| `N` and `P`, on the map and its buttons | The next stop and the one before |
| `B`, or `Before` and `After` | The same step in the other version, or the last stop before it, and by the second press back |
| Escape | Goes out of a step to the stop you came from, and out of the Function, which ends following |
| Space | Nothing |

A reader hears each stop once: `5 of 13, decision next.value.status.unchanged, can end here`, and then the card: the facts first, and after `generated by Claude` all that is Claude's.

## The bar

- The name is 17 high. After it come the number on the tile's background, 24 high, and the two short ids, both 12 high in the colour of secondary text. A Pull request without a number has no tag. A name that is too long is cut with `…`, but keeps 120: where that doesn't fit, the ids go first and then the tag. The buttons, `Diagnostics` and `Pick another pull request`, are whole in a window at least 352 wide.
- Tab goes from the steps to the list, the buttons of the selected row, the diff and then the two buttons. With the map there it goes to `What was touched`, the row above the map, what goes into the Function, the map, the button below it if there is one, and on to the diff. The steps have the focus when a Pull request opens and when you come back to it from the list. The rest is as you left it.
- `Go to step 2`, in the selected row of the list or below the map, moves the Marker to the Step of the File or the Function beside it, and the lines of that come to the top once they are read. The map stays where it is, the row in the list stays selected and in view, and the one that is there gets the focus. A File or a Function of that Step that you press before the Marker moves takes its place. If the move is refused, or dropped because another command waits, or the Marker is seen on a third Step first, a later move opens the Step as any move does, at note 1 or where you left it (D-117, D-202).
- When the Marker moves, whoever moved it, the list opens the rows of its Step and brings them into view, and the pins of the map change and nothing else on it: where it is, a move that goes on, and what you selected stay (D-158).

## What went wrong beside the Pull request

- Under the bar, on the tile's background, stands one sentence at a time (D-103), with `and 2 more` in the colour of secondary text if there are others, and the button `Dismiss until the next start` at the right. The panes have what is left. With no room for 260 beside the button, it goes below the sentence. Where the window has no room for the count and the whole button, the count is left out. The sentence has four rows at most, and the accessibility tree has all of it. A screen reader says it when it appears.
- They come in this order. A Pull request without a number has the first letters of its id in place of `#565`.

| What | Words |
| --- | --- |
| The state file can't be used | New marks and explanations may not be kept, and packages may stand elsewhere on the map than before, because the file that keeps them can't be used: the reason. |
| Marks and the like can't be read | 3 marks, explanations or moves between steps that were kept of #565 can't be read any more. |
| What the Steps were can't be read | Orrery can't read in full which steps #565 had before, so a mark may be shown that you set before its step changed, or be missing. |
| A state file was moved aside | The file that keeps your marks was damaged, so it was moved to /path and no longer counts. |
| The Narrator's socket can't be used | Claude can't connect: another Orrery is running, and Claude can only talk to that one. |

- The last one is there above every Pull request until you dismiss it, and then not until the next start. Other reasons than another Orrery are in the words of the socket (D-106).
- In the first row the reason is that of the system or of SQLite, or `a newer Orrery made it` or `another Orrery is changing it`. The second and the third row are one sentence after the other if both are so.
- Tab goes from the bar's buttons to this one and then to the steps, which have the focus when the Pull request opens. When the last sentence is dismissed the steps get it.

## The diagnostics

- The button `Diagnostics`, in the bar of a Pull request and of the list, shows them in place of what is below the bar (D-103). The bar has the Repository's name and the one button `Close` then, with the focus. `Close` and Escape lead back, and what was below is as you left it. When another Pull request opens meanwhile, they show its numbers and `Close` has the focus again. A key that is held down counts once.
- In a column of 1,200 stand the title `Diagnostics`, `The last pull request that opened: ca7b004 → bafd109`, with `, in ` and the path of its checkout if that isn't the open one, a row for each stage of that opening, how many problems there were, what they mean for you, and the problems. The numbers are those of the log (D-94).

| Stage | Its counts |
| --- | --- |
| Comparing the commits | 10 files, 14 hunks |
| Reading the functions | 12 parsed, 3400 from the cache |
| Making the steps and the map | 3 steps, 9 changed functions, 60 things |

- The time stands between the two, in the code font and aligned at its right, such as `45 ms`, or `under 1 ms`. In the accessibility tree a row is such as `Comparing the commits: 45 ms, 10 files, 14 hunks`.
- What they mean for you is `Orrery couldn't read these. There is nothing for you to do: the pull request is fine, but the map may lack a function.` If something may be missing from the diff, it is `Orrery couldn't read these. There is nothing for you to do.` and after it what the steps pane says (D-128). It is 14 high in the colour of secondary text. Without a problem stands `Nothing was left out.` and no more.
- A problem has a row 42 high: where it was, in the code font, and under it what happened, with `, 3 times` if it happened more than once. A text too long for its row is cut at its end with `…`, but how often stays. In the accessibility tree they are a list, `Problems`, with those in view, such as `old/data: its name is not UTF-8, 3 times`, of at most 10,000 letters for each part. Tab goes from `Close` to the list, and there Up, Down, Page Up and Page Down scroll it as they do the diff.
- With no problem it says `Nothing was left out.`, before any opening `No pull request was opened since Orrery started.`, and until the answer is there `Reading the last run`. A screen reader says the last two when they appear.

## The first screen, the list and the opening screen

The board has none of them. D-97 has the words and why each is as it is.

- **The first screen** has, in a column of 560 whose top is a third of the way down, the title `Orrery`, the line `Orrery reads a git checkout on this Mac. It never changes it.` and the main button `Open a repository`, which has the focus. Under the button stands what is opening, or why a folder can't be opened. The button works while one opens. At the start, what was open last opens again by itself, and its Pull request without the list in between (D-106).
- **The list** has the bar of the layout above it, with the Repository's name, 17 high, and the buttons `Diagnostics` and `Open another repository`. A name that is too long is cut with `…`, and the buttons are whole in a window at least 480 wide. Below, in a column of 880, stand the title `Pick a pull request`, the field with the button `Open` beside it, what goes on or went wrong, and a row for each Commit, 40 high: `#565`, the title and the first seven letters of the id. A Commit without a number has none. A title that is too long is cut before the id. The selected row has the current Step's tint and at its left a bar in the colour of a done segment, 3 wide. If a Pull request is open, the bar at the top has the button `Back to #565` too, left of the others.
- **The field** is 420 wide at the most and 37 high, and takes 200 letters. Above it stands, in the colour of secondary text, `Type a commit's id, or # and a pull request's number, or pick one of the newest`, which is also its name in the accessibility tree. It has the focus when you come to the list. Return and the button look for what it holds, and what you typed stays until a Pull request opens. With nothing in it the answer is that an id needs at least four characters. What you type is shown as egui draws it; the sentences about it show each odd character's number.
- What goes on, such as `Opening /path`, has the colour of secondary text, and what went wrong that of a removed line's text. It takes four rows at most, and the accessibility tree has all of it. A screen reader says it when it appears. Of a path with more than 200 letters the last 199 are shown, after `…`.
- **The opening screen** has, where the first screen has its title, `Opening #565`, the title on three rows at most if it is on the list, and the button `Back to the list`, which has the focus. Escape does the same.
- Tab goes from the field to `Open`, the rows and the buttons of the bar. The rows are one stop. Up and Down go by one row, Page Up and Page Down by those in view less one. Return opens the selected one, and a click the one under it. The selected row stays in view, unless you turned the wheel.
- In the accessibility tree the rows are a list, `Commits`, with one such as `#565, A title, bafd109`.
- Titles, names, paths and reasons are written as in the panes: a character that can't be seen or that turns text around stands as its number (D-95).

## Type

The board uses Space Grotesk for titles, Inter for text and JetBrains Mono for code, paths and counts. All three are under the SIL Open Font License. In an explanation Inter SemiBold stands out (D-126). Text is 13 to 14.5, in an explanation 15, titles 23, diff lines 11.5 on an 18 line, names on the map 13 to 10.

## On the board and not in the window

What a change reaches (1b), the strip on a real path (2), “Same input, before and after” (3), “Ask” and “Step in”. The threads that join a Block to what it breaks into are on the board too. On the present map a thing stands inside the one it belongs to.

## The map in words

How the map looks is in D-138 and D-147. These are its words (D-149). In the window only the map of one Function is there, and where you are begins with its name: `You are in claims_for_routed › scopes = filter`.

**On a floor with nothing on it** stands one line, in the middle of what is in view of that floor. It is in Inter, 13 high or as low as 10, on up to three rows, and in the colour of text on the map. It comes and goes with the names inside. It is left out where it has no room.

| Floor | Words |
| --- | --- |
| The System without groups | `Nothing to show` |
| A group without drawn Files | `No files drawn here`, `No files drawn here: 12 files of tests didn't change`, `No files drawn here: 3 files didn't change` or `No files drawn here: 12 files of tests and 3 other files didn't change` |
| A File without drawn Functions | `No functions drawn here` or `No functions drawn here: 12 tests didn't change` |
| A Function | `Nothing here yet` before its steps are asked for, and then `Reading the steps`; `No steps to show here` if nothing goes in, happens or comes out (D-175) |
| One that can't be opened | The reason in the shown version, from the table below; after `The steps in this version can't be shown` and a full stop if the other one can be |
| One that can't be read this time | `The steps can't be read: ` and why, with the button `Try again` below the map if the Repository couldn't be read or the computer had no thread for it |

Why a Function can't be opened (D-176):

| Reason | Words |
| --- | --- |
| It isn't in its File | `Orrery can't find this function in its file` |
| It has no body | `This function is only declared, so it has no steps` |
| It doesn't parse | `Orrery can't make sense of this function's code` |
| Too many steps | `This function has more than 2,000 steps, which is too many to show` |
| Too deep | `This function has steps more than 32 deep, which is too deep to show` |
| Too many lines of use | `The steps of this function use more than Orrery can follow` |

**On the floor in a Function** (D-174) stands what goes in at the left, as slanted sheets, then the steps in rows that are read like text, and at the right a slanted sheet for what comes out. Each kind of step has a shape of its own, which can be told without its colour:

| Shape | What it stands for | Colour |
| --- | --- | --- |
| Slanted sheet | What goes in, and what comes out | `#9B82DC` |
| Cube | A step | `#6880A0`, or `#5B93E8` if it calls code that isn't known to be in the same file |
| Diamond | A decision | `#D66CA0` |
| Funnel, narrower at its foot and open at its top | A filter step | `#54B8E2` |
| Hexagon | A map step, or a loop | `#54B8E2` |
| Wedge, which gets narrower to the right | A reduce step | `#54B8E2` |

Arrows, `#7F9CC2`, lead on the floor from each step to the next one, and from the last to what comes out. An arrow to the next row is fainter. What came, went or changed has an orange outline, and what the shown version lacks is that outline alone, dashed, with a dashed opening for a funnel. If the other version's steps can't be shown, nothing is orange.

A step that both versions have gets a pin without a number if something changed further in, or if it is the same and what it uses changed. The pin is there in both versions and looks like the one of the Function: filled, a ring, or grey.

**Below each part stands its name**, in the letters of code, 13 high or as low as 10. Its rows are at most 1.42 times as wide as the part, and up to four. They end where a word does, which in code is also before a capital and behind a bracket. On one more row, in `#A9BBD1`, stands what the value of a step is bound to, or the Type of what goes in. Without room for both the name stands alone, then its start with `…`, then nothing. The name of what goes in or comes out then stands on its sheet, in dark letters (D-196). On the map it is cut to 200 characters. The selected part has its whole name on a dark ground, such as `scopes = filter`, and so has the one that the pointer rests on, each up to 1,000 characters.

**Below the name of a step stands** where the code is that it calls, and whether the call can end there (D-186, D-184, D-203). It is in Inter, so that no name can pass for it.

| Words | Of which steps |
| --- | --- |
| `in this file`, `in this function`, `imported`, or `a call` where Orrery doesn't know, in `#A9BBD1` | A cube that calls something |
| `can end here`, in `#F0A6C8`, and on its top a light disc with a dark bar | One with a `?` that ends the call, or a decision with a way that does |
| `can end inside`, in `#F0A6C8`, and on its top a light ring that is dark at both sides | One that has such a step only further in |

Both are on one row, `imported, can end here`, or on two. They are there only if the whole name is there and no other name loses its place: the letters get smaller first, then what the value is bound to is cut and left out, then where the call leads goes, then the end. The colour and the sign are always there. A step that the shown version lacks has none of them.

**Going into a step** with steps in it (D-177) is like going into a File. Its floor has the colour of its top, darkened, with an orange edge if the step itself changed, and the steps on it look as those on the Function's floor do. What stands beside it gets paler as it opens. Names of parts are there from 26 points of width on, and of those that changed from 16 on.

**Going into a decision** (D-177) shows its ways as bands from the back to the front, each on lighter ground with a little free around it, and its steps in a row on it. At the left stands the answer that leads there, 13 to 10 high, and below it, paler, what the way leaves if it ends by leaving, or `no steps` if there are none on it. If a condition has steps of its own, they have the first band, which says `first`. With more than eight, the last band says `3 more`.

| A band | Look | Words for a reader |
| --- | --- | --- |
| A way | Its answer, and `ends the call` or `no steps` | `way yes, ends the call`, `way no, no steps` |
| The way is new, or was removed | An orange edge, and in the version without it orange dashes and no ground | `, new` or `, removed`, and `, not in this version` |
| The way leaves in one version only, or something else in each | An orange edge, and in the version after it `now ends the call` or `no longer ends the call` in orange | `, changed` |
| More ways than have a band | `3 more`, and with an orange edge `something in them changed` in orange | `3 more ways, something in them changed` |
| What is done before it decides | `first` | `first, before it decides` |

What a way leaves is one of these seven, and nothing else in it is said to leave (D-179, D-184):

| It ends with | Words |
| --- | --- |
| A jump out of the Function, such as `return`, or a `throw` that nothing in it catches | `ends the call` |
| The same in a closure or an `async` block | `ends this callback` |
| `continue` | `goes on with the next round` |
| `break` out of a loop | `leaves the loop` |
| `break` out of a `switch`, without a label | `leaves the switch` |
| `break` with the label of anything but a loop | `leaves this block` |
| `throw` in a `try` with a `catch` | `goes to the catch` |

If there is no room for the second line below the first, it stands behind it, and if there is none for that either, the answer stands alone until you are nearer. A band can't be pressed. A reader hears it before the steps on it, and the arrow keys pass over it.

A line leads over the floor from what gives a value to the step that uses it, with an arrow's head, for the selected part and the one under the pointer and for no other. It is white, or orange if only the shown version has it. At most 500 are drawn, first those of the selected part.

**A reader hears** a list, `Map`. First in it is where you are, which is the floor that the middle of the view is on, in the deepest thing that is more than half open. On a floor with nothing on it the line above follows, also where the eye has none for lack of room.

| Where | Words |
| --- | --- |
| On the System's floor | `You are in Polyphony` |
| In a group | `You are in Polyphony › Counterpoint`, `You are in Polyphony › Shared packages` or `You are in Polyphony › (root)` |
| In a File, by its name on the map | `You are in Polyphony › Counterpoint › calls.rs`, or `You are in Polyphony › app › a/lib.rs` where another has that name |
| In a Function, by its whole name | `You are in Polyphony › app › a/lib.rs › ScopeClaims::new` |

If the shown Commit doesn't have that thing, `, not in this version` follows. The reader says all of it by itself when it changes. During a move it is where the move ends.

**After that comes each thing on that floor**, in the pane or not, in the order in which the World has them. A comma stands between its parts.

| Part | Words |
| --- | --- |
| A group | `application Overture`, `library Counterpoint`, `package app`; `shared packages` and `root` without a name |
| A File, with its whole path | `file of code crates/counterpoint/src/calls.rs`, `file of tests crates/counterpoint/tests/calls_behaviour.rs`, `document GLOSSARY.md` |
| A Function, with its whole name | `function claims_for_routed`, `test call_rules_apply` |
| Only one Commit has it | `new`, `removed`; with nothing changed in it only for a group |
| A new Function that came from another one, in place of `new` | `function publishing, moved from publishPage`; `function shareable_link_with, most of its code is from shareable_link` if the other one is still there |
| The same while `Before` shows the steps of the other one, by that one's name | `function publishPage, moved to publishing`; `function shareable_link, most of its code is in shareable_link_with too` |
| The code of a File or a Function | `its code changed` |
| Something else in a Function that isn't a test | `only the comment above it changed` |
| Something in a test, a group or any other File | `changed` |
| Its Steps | `in this step`, or without the one you are in `in step 2`, `in steps 2 and 3`, `in steps 1, 2 and 3` |
| A grey pin | `folded` |
| A dashed outline | `not in this version` |

So `test call_rules_apply, removed, in step 2, not in this version`. The reader is on the selected thing if it stands on this floor, and else on where you are. Pressing a thing goes into it.

**In a Function** (D-175) the parts on its floor follow in the order of the code: what goes in, the steps, what comes out. In a step they are the steps in there. Pressing one goes into it if it has steps, and selects it if not.

| Part | Words |
| --- | --- |
| What goes in, with its Type | `goes in ctx: &CallContext` |
| A step by its kind, with what its value is bound to | `step`, `decision`, `filter step`, `map step`, `loop` or `reduce step`, such as `filter step scopes = filter` |
| What comes out | `comes out` and its Type |
| Only one Commit has it, or it reads differently | `new`, `removed`, `changed` |
| A pin | `something in it changed`, `what it uses changed` or both |
| Where the code is that a cube calls | `in this file`, `in this function`, `imported` or `a call` |
| Where the call can end | `can end here` or `can end inside` |
| A dashed outline | `not in this version` |
| More lines than are drawn | `500 of 100,000 lines shown` |

So `filter step scopes = filter, removed, not in this version`. Where you are ends with `only one version can be shown, so changes aren't marked` if the other one can't. It ends with `something that isn't drawn here changed` if the Function changed and nothing that is drawn of it says so, such as a constant that is given back (D-176). If more goes in than has a place, `500 of 65,600 inputs shown` follows, and `, and another one changed` if one of the others came, went or changed. In a step where you are goes on with the steps, as in `You are in Polyphony › Counterpoint › calls.rs › claims_for_routed › scopes = filter`, and only the first of these three can follow.

## Going in and out on the map

The rules and their reasons are in D-150 and D-177. Where the map of one Function has others, “The map of one Function” says so.

**The row above the map** has a button for each part of the way to where you are, `Polyphony › Counterpoint › calls.rs › claims_for_routed`, in the letters of code, 13 high. A press goes there, and resting the pointer on one shows its whole name. If the shown Commit doesn't have the last one, `not in this version` follows in the colour of secondary text. At the right are `Before` and `After`, and the shown one is filled. Where there is little room the longest names are cut first, with `…`; if they would get narrower than 48 points, all but the names goes to a second row. In a step the way goes on with the steps. If the names would get narrower than 48 points there too, as with many steps or in a narrow window, `…` stands behind the System's name for as many as it takes, such as `Polyphony › … › claims_for_routed`. A press on it goes to the innermost of those, and a reader hears `6 more, up to every`.

| With the pointer | |
| --- | --- |
| Click a thing, its pin or its name | Goes into it |
| Click the floor around the one you are on | Goes out to that |
| Click the floor you are on | Nothing is selected any more |
| Drag, or two fingers | Moves the map |
| The wheel, or a pinch | Zooms around the pointer |
| Rest on a thing | Its whole name shows |
| Click what stands on the floor in the Function or the step you are in | Goes into a step with steps in it, and selects anything else |
| Rest on that | Its whole name shows, and so do the lines of what it uses and of what uses it |

| With the keys | |
| --- | --- |
| Arrows | Select the next thing that way, or in a Function the next part |
| Return | Goes into the selected thing or step |
| Escape | Goes out |
| Space | Folds the change of the Function that the words below the map name, or opens it. It ends no move |
| `+` and `−` | Zoom around the selected thing, or around the middle |
| `0` | Shows the whole System |
| `B` | Before, or after. In a step you go to its Function if the other version's steps can't be shown |

The selected thing has a white line around it, and so has a selected part of a Function. While a part without steps in it is selected, Return does nothing. Space is for the Function. The keys are the map's once you clicked it or went to it with Tab, and then a thin white line runs around the pane, 2 inside its edge.

**Below the map** stand, on the map's background, the words for one thing: the selected one, or else the one you are in, or during a move the one it goes to (D-158). They are the words that a reader hears, such as `function claims_for_routed, its code changed, in this step`, and for the System `polyphony, the whole system`. They are those of the selected part of a Function too, or of the step you are in. After them stands what isn't drawn in a group or a File, such as `12 files of tests and 3 other files didn't change and aren't drawn` or `1 test didn't change and isn't drawn`. The letters are those of code, 12 high, or 10 or 8 where the words don't fit at more. What doesn't fit at 8 either loses the start of its name, with `…` in its place, so what the thing is, the end of its name and what happened to it are there. The accessibility tree has all of it.

At their right stands the button `Go to step 2`, if the thing is a File or a Function that changed in another Step than the one you are in. In a narrow pane it is below them.

In a Function, above the keys, stands what the colours and signs of its steps say (D-203), 11 high on up to two rows, and only what the shown version has: a square of the cube's `#6880A0` with `calls code in this file`, one of `#5B93E8` with `calls other code, or Orrery doesn't know where`, the disc with `the call can end here`, and the ring with `it can end inside`. It gives way if the words for the thing would keep less than 26 of height. A reader hears nothing of it, since each step says these things in words.

At the bottom are the keys, 11 high, on two rows where one is too narrow: `Click or Return in   Esc out   Arrows select   Space fold   + − zoom   0 all   B before and after`.
