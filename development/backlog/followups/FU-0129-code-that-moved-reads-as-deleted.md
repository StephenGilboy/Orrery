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

- Of the 183 lines that leave `config.test.ts` of Repertoire, 177 stand elsewhere, nearly all in `edge/packages/motif/test/config.test.ts`. Of the 118 of `call.ts` 116 do.
- None of those Files is new in #695: two earlier pull requests brought them. So git's search for renames can't help, and nor can a comparison within the Diff. It takes all Files of the head Snapshot.
- Another copy can have the same text. Part of these lines stand in `motif-fugue` too, which has its own copy. So Orrery can say `The same text stands in edge/packages/motif/src/domain/call.ts`, and not that it was moved there.
- In TypeScript a test is a callback without a name, which is no Function (D-83). A rule for Functions with equal text would find those of `call.ts` and miss the tests, so it has to go by lines.

What would settle it is a story for the Core, one for the service and one each for the window and the tools: a rule for when a run of removed lines counts as standing elsewhere, tried on more pull requests for false alarms; the sentence with the File, under the change; and perhaps such a change folded at first. Nothing may be left out without a word (D-15). For the tools, folded means that the lines come only when asked for, which needs an argument of `step`.

Decide first what it costs when a Pull request is opened: the Snapshot has the Functions and not the text of every File, so the texts would have to be read or their lines kept in the cache.

It waits because it is several stories and nothing shown today is wrong. It is worth taking up when the next milestone is planned, since pull requests that move code are the ones with the most lines to read.

Until then Claude can look at a Function in its new File with `function_source`, which reads any Function of the head, but not at a test in TypeScript.
