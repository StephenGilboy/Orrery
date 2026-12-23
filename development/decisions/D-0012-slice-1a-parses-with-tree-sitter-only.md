### D-12 Slice 1a parses with tree-sitter only [ENGINEERING 2026-12-23]

Slice 1a parses with tree-sitter only: Functions and their line ranges. No type checker, no call edges.

*Why:* Executes nothing, is fast, and is enough to say what changed.

*Way back:* The Indexer sits behind a trait. Slice 1b adds a resolving indexer beside it.
