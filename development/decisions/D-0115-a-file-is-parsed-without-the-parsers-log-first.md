### D-115 A File is parsed without the parser's log first [ENGINEERING 2026-12-26]

The guard of D-77 reads tree-sitter's log, for which the parser formats a line of text for each character it looks at. So a File is parsed without the log first. If that gives a tree without an error, that is the answer. In every other case the File is parsed again with the log and the limit of D-77 and D-83, and that parse alone decides, as before.

**The first parse is stopped** as soon as the parser says that all its readings are inside an error, and at 50,000 steps, at 50,000 pieces of text of 64 bytes, or after 200 ms. The parser calls back every 100 steps, and only then can it be stopped. The clock is allowed here, though D-77 has none, because it decides no answer, only whether the File is parsed a second time.

**The answers are the same**, so the Indexers keep their versions. A tree without an error costs in D-77's count the characters looked at, and at most once its tokens. The steps and pieces hold the characters under a bound: a look over a stretch of text either asks for more pieces or stays inside the one it has, and the parser looks at most five times a step. That is the grammar's scanner and its lexer, both again in error mode, and the keywords. In error mode it goes round for each run of characters it can't read, but those looks are one stretch, because the lexer goes on where it failed and the scanners of both grammars return at once. So at any call back it was at most `64 * (50,000 + 5 * 50,000)`, 19.2 million characters, far under both limits (50 and 100 million). This is read from the source of tree-sitter 0.27.3, tree-sitter-rust 0.24.2 and tree-sitter-typescript 0.23.2. Whoever raises one of them checks it again; a test holds the bound on known and generated texts.

**What it costs.** A File with an error, or a very long one, is parsed twice: 21 of Polyphony's 1,523. One made to be costly takes the first parse on top of what it takes today: 200 ms, the time to the next call back and the last step, 2.4 s at the most found. In memory the first parse gets less far than the guard of D-77 lets the same text go, for the two dearest texts that the guard stops. The allocator keeps some of it for the second. The notes of SVC-0007 have the numbers. They are no maximum, as in D-83.

Amends D-77 and D-83, by which every parse reads the log.

*Why:* On the Mac mini the log took 2.7 of the 3.1 s of a first Snapshot of Polyphony, with eight threads slower than one: the calls that format the text hold each other up there. In a container it took half of the parsing. Two threads in place of eight would still take 1.6 s. A copy of tree-sitter that counts its errors itself would need no second parse, but we would have to keep it up.

*Way back:* `parse` in `crates/index/src/functions/syntax.rs` calls the parse with the log alone.
