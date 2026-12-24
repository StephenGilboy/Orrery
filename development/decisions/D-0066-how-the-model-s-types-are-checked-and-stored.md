### D-66 How the model's types are checked and stored [ENGINEERING 2026-12-24]

A type of the model that has a rule keeps its fields private and is made by one checked constructor, which returns a `ModelError` for a value that can't be right. Reading JSON goes through the same rules, so the cache, the state file and the socket can't bring in a wrong value either. A type with no rule has public fields. A list with no order of its own is sorted by its constructor, so equal contents are equal values. No id holds a Repository (D-65), and nothing outside the Core takes an id's text apart: a Step's key is an enum with one text form, and the root's is `code:`.

2 MB (D-44) is 2,000,000 bytes, and a File with more is too large, whether it is binary or not.

An Indexer hands in the ranges it sees, and the Core settles where a doc comment overlaps the code, which is the signature, or the body if there is none. Code that starts above the doc and ends below it, as with an attribute over `///` lines, starts after the doc, and the attribute is no part of the Function. In any other overlap the shared lines are code, and the doc ends before them. Read from JSON, ranges that overlap are settled the same way.

An Indexer can't fail. `ParsedFile::read` decides from the bytes whether a File is text, and counts its lines. A Function that is refused, lies past the last line or repeats a name is left out and adds one to the error count. A `ParsedFile` read from JSON is refused instead, because it was right when it was written.

*Why:* Twelve stories hand these values on, and a rule kept by the type is kept once. The state file is never rebuilt (D-32), so a wrong or doubled value in it would stay. A doc comment and the code around it decide between doc only, signature and body (D-17), so the answer can't differ by Indexer (D-10). An attribute above a doc comment turned up 39 times in 4,144 Rust files of public crates.

*Way back:* A rule can be loosened at any time. A changed text form of a key, a `StepContents` or a `PullRequestId` needs a migration of the state file. Changed ranges need a new version in the Indexer's tag.
