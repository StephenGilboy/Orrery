### D-120 The inside of a Function is read when it is opened [ENGINEERING 2026-12-26]

The steps inside a Function are not in the Snapshot, the cache or the `ParsedFile`. When a Function is opened, its File is read at both Commits and parsed again, and only that Function is taken apart. The Core has the types and a trait for it beside `Indexer`; `index` implements the trait for each language. The last 64 answers are kept in memory while the Pull request is open, and nowhere else.

This amends D-94, by which a query keeps nothing and writes no log line: opening a Function does both, because it reads and parses Files. What it changes can’t be seen from outside but for the time it takes.

**Limits.** A Function with more than 2,000 steps, or with steps more than 32 deep, isn't opened, and the answer says which limit it was. The most in Polyphony are 255 and 11. A text on the map, such as a condition, is cut to 200 characters. The parser's own limits stay (D-77, D-83).

*Why:* You open a few Functions of a Pull request, and Polyphony has 9,225 at #565. Its largest File took 17 ms to parse and `calls.rs` 5 ms, in a script in a cloud container. Kept with the Snapshot, the steps of all of them would make each first opening slower and the cache several times its size, and a changed rule would mean parsing everything again. The epic SVC had the steps in the Snapshot; that chunk is changed.

*Way back:* The trait gives the same answer whoever asks. A cache can be put behind it, keyed by blob, Function and rule version.

**Amended by D-165** (2026-12-28): the answers that are kept may take 128 MB together by an estimate, but for the last one.

**Amended by D-173** (2026-12-28): a Function with more than 100,000 lines of what is used in one Commit, or one whose lines take too long to find, isn't opened either.

**Amended by D-174** (2026-12-28): the name of a part that is selected or under the pointer has up to 1,000 characters.
