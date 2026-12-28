---
id: FU-0173
picked_up_by: ""
status: "open"
---

By D-186 the map says `a call` where Orrery doesn't know where the called code is. In #710, #565 and #538 of Polyphony that is so for 104 of 154 calls in Rust and 150 of 538 in TypeScript. What the 104 in Rust are, and what would lower the number:

| | Rust | TypeScript | What would help |
| --- | --- | --- | --- |
| A method | 42 | 82 | The Type of the value. With a Type that is written at an input or a `let`, some can be told by rule; the rest needs 1b, whose Indexer resolves names |
| Several calls in one step | 33 | 21 | Saying it of each call in the card, and on the map only if all are in this File or all are imported |
| A name bound in the Function | 17 | 19 | IDX-0008 itself. The script didn't tell a closure that is bound once from the rest in Rust, and 11 of the 17 are one closure of `next_page_index` |
| A name that neither the File nor an import has | 10 | 0 | `use super::*` in a test's `mod`, which leads to the File around it |
| A path, or a `new` of something not imported | 2 | 28 | Little. In TypeScript most are the language's own, such as `new Response`, and could be called that |

Methods on a Type that the File defines itself would lower it by little: at most 3 of the 104 have the name of a method in their File, and 7 of the 150. So the steps with several calls come first, and then written Types.

IDX-0008 counts again with the real rule. If more than half is still not known in Rust, this is worth a story before 1b.
