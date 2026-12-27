---
id: APP-0017
context: app
epic: APP
title: Files and functions that you can tell apart
status: done
type: shell
wave: 19
branch: story/APP-0017-files-and-functions-you-can-tell-apart
model_tier: mid
paths:
  - "crates/app/src/panels/**"
  - "crates/app/src/strata/words.rs"
  - "crates/app/src/strata/mod.rs"
  - "crates/app/src/look/**"
  - "crates/app/tests/**"
  - development/design/pull-request-view.md
depends_on: [APP-0016]
decisions: [D-73, D-85, D-95, D-102, D-111, D-112, D-117, D-129, D-138, D-146]
blocked_by_oq: []
acceptance:
  - "Before each path in the diff stands the page, with the sign of its Kind: lines, a tick or ¶. Before each name of a Function stands the green block. They have the colours and sizes of D-129 and D-146. The page of a deleted File and the block of a removed Function have a dashed outline and no fill. The rows for the lines outside every Function have no picture"
  - "Every row of the table in D-129 has its words, each with a test, and the same for a Function in a File of tests as for any other. They stand under the name, in the colour of secondary text, and belong to the change: a click on them switches it, and the bar of what is selected on the map stands beside them too"
  - "The rows of a change start 24 further in than those of its File. A name or a path too long for its row goes on below, beside the picture and not under it"
  - "On the map and in its accessibility tree the state of a Function has the words of D-129 in small letters, with , test after them for each Function that the map counts as a test today, and hidden and in this step after them as before"
  - "In the accessibility tree the row of a File starts with file and that of a Function with function, and so does the name in the bar above the diff"
  - "The bar above the diff has the picture before the name that it shows, and ends that of a File's own lines with , rest of the file or , all of this file"
security:
  - "Given a Function or a File whose name is New function or has blanks and breaks at its ends, when its row is shown, then the words of D-129 stand in their own row and can't be taken for the name, and a character that can't be seen stands as its number (D-95)"
tasks:
  - "The pictures, the words and the rows, the design page and the stored images"
---

## Intent
Stephen sees at a glance what is a file and what is a function, and reads what happened to it in words that need no knowledge of our code.

## Interface
None outside `app`.

## Notes
- [The mock-up](../../design/window-after-the-walk.png) shows both pictures. The looks come from the clickable trial of the zoom. Its thread says that they hold, and D-146 has what it added.
- `strata::words::edited` had the words for the map and the diff; they move to `look`. Rows are worked out in `panels/rows.rs`, all of one height, so the words are the second text of a change there.
- The letter *f* is drawn as a shape, since the fonts of the window have no italic.
- Tests of the map's words and the design page's table of states change on purpose.

## Out of scope
The look of the map, which the zoom replaces. Folding (APP-0018). A picture for a Type or a Package.
