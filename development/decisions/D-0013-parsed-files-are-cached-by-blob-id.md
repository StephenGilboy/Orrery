### D-13 Parsed Files are cached by blob id [ENGINEERING 2026-12-23]

Parsed Files are cached by blob id in one SQLite file per Repository, outside the Repository. Amended by D-32: that file holds the cache only.

*Why:* A File is parsed once ever. Base and head share every unchanged File.

*Way back:* Delete the file and it rebuilds.
