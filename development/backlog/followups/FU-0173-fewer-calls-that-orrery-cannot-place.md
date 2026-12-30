---
id: FU-0173
picked_up_by: ""
status: "open"
---

By D-186 the map says `a call` where Orrery doesn't know where the called code is. In #710, #565 and #538 of Polyphony that is so for 76 of 154 calls in Rust and 137 of 538 in TypeScript, counted by a rough script. What they are, and what would lower the number:

| | Rust | TypeScript | What would help |
| --- | --- | --- | --- |
| Several calls in one step | 33 | 21 | Saying it of each call in the card, and on the map only if all are in this File or all are imported |
| A method | 24 | 69 | The Type of the value. With a Type that is written at an input or a `let`, some can be told by rule. The rest needs 1b, whose Indexer resolves names |
| A name that neither the File nor an import has | 17 | 0 | `use super::*` in a test's `mod`, which leads to the File around it |
| A path, or a `new` of something not imported | 2 | 28 | Little. In TypeScript most are the language's own, such as `new Response`, and could be called that |
| A name bound in the Function to something else than one closure, or a parameter | 0 | 19 | Little by rule. 17 call what another call gave back, 13 of them what `ownerAlert` in the same File returns, and 2 call a parameter |

Methods on a Type that the File defines itself, such as `p.last_revision(slug)` in `page_index.rs`, are 7 of the 24 in Rust. Six need the Type of the value too, since the name alone doesn't say whose method it is. One is called on `self`.

So the steps with several calls come first, and then written Types. If about half is still not known in Rust once IDX-0008 has counted, this is worth a story before 1b.

**Counted by IDX-0008** (Dec 29, 2026) with the rule of D-198: 77 of 152 in Rust and 140 of 538 in TypeScript aren't known. 33 and 21 of them are steps with several calls. So about half is still not known in Rust. **Seen in the window by APP-0035** (Dec 29, 2026) on `publishing` of #710 and `readR2` of #538: `a call` is one short row below the name and takes no other name's room, so it doesn't get in the way. It says little, though: `new Set` and `bucket.list` have the same words as `recordListed`, which is Polyphony's own. The colour is what one sees first.

**Taken up by IDX-0010** (Dec 30, 2026, D-213): names that a `use …::*` brings in, and an answer for each call of a step. What it leaves out, counted on Polyphony at 7e6f9521:
- *Methods on a value or `self` whose Type is written*, with the method in an `impl` of the File: 0 steps in the three pull requests, about 58 in all.
- *`self::x()` and `super::x()`* in Rust: 1 step in the three, 20 in all.
- *The language's own names*, such as `new Response`: they need words of their own.

This stays open for those three.
