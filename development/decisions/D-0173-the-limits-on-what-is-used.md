### D-173 What is used in a Function has two limits [ENGINEERING 2026-12-28]

In each Commit.

- *Lines:* a Function with more than 100,000 in one Commit isn't opened. The Core refuses it as it does more than 2,000 steps (`Inside::MOST_USES`), and the Indexer stops there and never has more in memory.
- *Moves:* the Indexer alone counts how often it goes from a value to what that was read from, or hands a value on, and gives up after 20 million. The Core doesn't know of it. Handing the value of a name on, behind a decision, a loop or a closure, counts as eight, for the memory that it takes. So does each path that ends or leaves there, also one that hands nothing on, since a jump out of many loops waits at each of them.

Both have the one reason `TooMuchUsed`, worded so that it holds for both: “the Function's steps use more than can be followed”.

*Why:* 2,000 steps limit nothing here. `fn f(a, b, …)` with 200,000 inputs, one `let t = (a, b, …);` and 2,000 times `g(t);` is a File under 2 MB with 400 million lines, some 14 GB in an answer (FU-0143).
*What was measured* with the first pull request, in release in a cloud container. In Polyphony at bafd109 the 5,189 Rust Functions have 23,092 lines, and the most in one are 141. In our own crates it is 41,035 in 5,869, and 243. 20 million moves take one to two seconds beside the reading of the File. The slowest File made for it took 3.9 s, and was refused.

With the third, which adds assignments: 24,241 lines in Polyphony, and 196 at most; 44,469 in our own crates, and 355. 50,000 ways that all leave a loop, behind 50,000 names assigned in it, are refused after 2.0 s and with 180 MB at most. 45 such ways are taken, in 0.9 s.
*Way back:* two numbers.

**Amended by D-180** (2026-12-28): a step with steps in its closures is searched twice, and the moves of both searches count together.
