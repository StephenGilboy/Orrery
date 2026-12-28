### D-173 What is used in a Function has two limits [ENGINEERING 2026-12-28]

In each Commit.

- *Lines:* a Function with more than 100,000 in one Commit isn't opened. The Core refuses it as it does more than 2,000 steps (`Inside::MOST_USES`), and the Indexer stops there and never has more in memory.
- *Moves:* the Indexer alone counts how often it goes from a value to what that was read from, or hands a value on, and gives up after 20 million. The Core doesn't know of it.

Both have the one reason `TooMuchUsed`, worded so that it holds for both: “the Function's steps use more than can be followed”.

*Why:* 2,000 steps limit nothing here. `fn f(a, b, …)` with 200,000 inputs, one `let t = (a, b, …);` and 2,000 times `g(t);` is a File under 2 MB with 400 million lines, some 14 GB in an answer (FU-0143).
*What was measured* (filled in with the first pull request, and again with the third): the most lines and moves in Polyphony, and how long 20 million moves take.
*Way back:* two numbers.
