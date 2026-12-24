### D-79 The cache's file [ENGINEERING 2026-12-24]

`cache.sqlite` has one table with a row for each entry: blob id, the Indexer's name, its version, and the `ParsedFile` as JSON. The key is the blob id and the name, so an entry of another version replaces the one before it. SQLite comes with the app, through `rusqlite`, so the version tested is the version that runs.

**What an entry holds** is the Core's to say (D-66). A row that the Core refuses, or that can't be read as text, is a miss: the File is parsed again and the row is replaced. When the JSON of a `ParsedFile` or the table changes, the schema version in the store goes up by one. A test holds the stored form of one entry, so that a change is seen.

**A file that can't be used** is renamed to `cache.old.sqlite`, over an earlier one, and an empty cache is made in its place. That is one with another schema version, newer ones too, one whose table isn't exactly ours, one that is cut short, and one that SQLite finds damaged. The key's index is compared with the table on every open, so an entry never comes back for another blob. A file that is in use or can't be read, and anything that is no regular file, is left alone and is `CacheUnavailable`.

**Files.** The cache has mode 0600, and SQLite gives its journal the same. A new cache is always made in place from an empty file. Built elsewhere and moved in, it would take up a journal that a crash had left there, with the old entries in it. The folder is locked while a cache is opened, so that two that open at once don't both rename. No handle of ours is ever opened on the file itself, because closing it would drop SQLite's locks.

**Log lines** in the workspace go through `log`, with their numbers and names as fields (its feature `kv`), and a text from outside is written with its control characters escaped. egui and wgpu use the same.

**What is not done.** No entry is removed for its age: 100,000 take about 140 MB, and the file can be deleted at any time. No checksum is kept, so a bit that flips on the disk inside an entry and leaves it valid gives a wrong name or line number until the file is deleted. Two versions of the app that are open on one Repository could move the cache from under each other, and lose entries.

*Why:* The cache can always be made again, so starting over is better than mending, and only a file known to be bad is given up. Tried with 4,000 entries: stored in 34 ms, checked in 7 ms.

*Way back:* Raise the schema version, and every cache starts again.
