### D-45 What one cache entry holds [ENGINEERING 2026-12-23]

A cache entry is keyed by blob id and Indexer tag. The tag is the Indexer's name and version, and an Indexer gives it from the path: the Rust one for `.rs`, the TypeScript one for `.ts`, `.mts` and `.cts`, and another for `.tsx`, which needs its own grammar. A path no Indexer knows gets the tag `plain`. The entry holds the line count, the parse error count, and the Functions by qualified name and ranges, without a path. The path is added when the entry is read. A line count is the number of newline bytes, plus one if the last line has none.

*Why:* The same bytes can sit at two paths, or at a path with another ending. An entry keyed by blob alone would then return Functions with the wrong path or from the wrong grammar. Holding the line count means that a second open reads no File at all.

*Way back:* Raise the version in the tag, and every entry is parsed again.
