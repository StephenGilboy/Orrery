### D-129 A file and a function look like what they are [ENGINEERING 2026-12-26]

**In the diff** a small picture stands before each name, 16 wide and high:

- a File is a page with a folded corner, `#D6E0EC` with an outline of 1 in `#4A5565`
- a Function is a green block with rounded corners, `#2A9D8F`, with a white *f*. A removed one has no fill, but the outline and the letter in that green

They are the looks of the zoom, so a function is the same thing everywhere. If a decision for the zoom picks others, these follow. They are drawn as shapes and are no files.

**The words** stand in a row of their own under the name, the first letter a capital:

| What happened | Words | Until now |
| --- | --- | --- |
| A Function only in the head | `New function` | added |
| Only in the base | `Function removed` | removed |
| Its signature changed | `How it is called, or what it gives back, changed` | signature changed |
| Its body changed | `Its code changed` | body changed |
| Only its doc comment changed | `Only the comment above it changed` | doc comment changed |
| The lines outside every Function | `Rest of the file` | Outside any function |
| A File only in the head | `New file` | added |
| A File only in the base | `File deleted` | deleted |
| A File with another path | `Moved from old/path.rs` | moved from old/path.rs |

`All of this file`, for a File of which no Function changed, stays. The rows of a change are set in 24 from those of its File. The number of lines stays at the right of the name.

**On the map** and for a screen reader the same words are used, in small letters: `claims_for_routed, its code changed, in this step`. The last four rows of the table are for the diff alone, and the map keeps its words for a File. `, test` stays after them for what the map counts as a test, also `new function, test`; the diff doesn't say it, since the Step does. The short words on a Block, `comment` and `removed`, stay until the zoom takes the place of this map.

The accessibility tree says `file` or `function` before a name in the diff, since the picture isn't there: `function claims_for_routed, its code changed, +3 −8`.

Amends D-73, D-85, D-95 and D-112, and the words that D-102 and D-111 quote. What Claude is given doesn't change.

*Why:* “Everything just looks the same. It's too hard to know what's a file, what's a function. "Comment" "Removed" all that is just hard.” A path and the name of a function stood in the same letters on the same grey, and the words were those of our code: they didn't say whether a function or a file was removed, or what a changed body means for you. `Its code changed` doesn't say that it behaves differently, because Orrery can't know that.

*Way back:* The pictures are one place in `app::panels`, the words two lists in `app`.
