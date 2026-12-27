---
id: FU-0129
picked_up_by: ""
status: "open"
---

When code or tests leave a File and stand in another Package, a Step shows every line as deleted. Nothing says that the same text is still there, so you and Claude read all of it, and have to trust that nothing was lost. A guest reviewer met it on Polyphony's #695, whose Steps 3 and 4 are mostly that.

What was measured on 2026-12-27, with a throwaway script: a removed line counts if it is in a run of four or more removed lines, over 40 characters in all, that stand in the same order in another `.ts`, `.rs` or `.js` File of the head.

| Pull request | Removed lines | Of them elsewhere in the head |
| --- | --- | --- |
| #695 | 874 | 654 |
| #259 | 23 | 0 |

The 654 are the most that can have moved. They include text that stands only in another Motif's own copy, as this shows for three Files that leave Repertoire:

| File | Removed lines | In the File of that name in `edge/packages/motif`, where the code went | In that of `edge/workers/motif-fugue`, which has its own copy | Only in the copy |
| --- | --- | --- | --- | --- |
| `test/config.test.ts` | 183 | 162 | 177 | 15 |
| `src/domain/call.ts` | 118 | 89 | 116 | 27 |
| `src/domain/config.ts` | 115 | 92 | 101 | 9 |

- So a line that says only "this stands elsewhere" would reassure you wrongly. Orrery can say `The same text stands in edge/packages/motif/src/domain/call.ts`, not that it was moved there, and it has to show which lines don't stand in that File.
- Those three Files of the package were there before #695: two earlier pull requests brought them. So git's search for renames can't help, and nor can a comparison within the Diff. It takes the Files of the head Snapshot.
- In TypeScript a test is a callback without a name, which is no Function (D-83). A rule for Functions with equal text would find those of `call.ts` and miss the tests, so it has to go by lines.

What would settle it is a story for the Core, one for the service and one each for the window and the tools: a rule for when removed lines count as standing in another File, and which File to name if several have them, tried on more pull requests for false alarms; the sentence with the File, under the change; and perhaps such a change folded at first. Nothing may be left out without a word (D-15). For the tools, folded means that the lines come only when asked for, which needs an argument of `step`.

Decide first what it costs when a Pull request is opened: the Snapshot has the Functions and not the text of every File, so the texts would have to be read or their lines kept in the cache.

It waits because it is several stories and nothing shown today is wrong. It is worth taking up when the next milestone is planned, since pull requests that move code are the ones with the most lines to read.

Until then Claude can look at a Function in its new File with `function_source`, which reads any Function of the head, but not at a test in TypeScript.
