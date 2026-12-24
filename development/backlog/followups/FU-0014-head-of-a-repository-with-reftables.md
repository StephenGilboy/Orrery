---
id: FU-0014
picked_up_by: "GIT-0002"
status: "done: GIT-0002"
---

gix 0.91.0 opens a Repository that git refuses: one with `extensions.refStorage = reftable`, or with an extension it doesn't know. Trees and blobs are read all the same, so GIT-0003 lets it open. With reftables the file `HEAD` holds a stand-in, and the history from it would be empty, as if the Repository had no Commit. GIT-0002 should tell the two apart, or say that such a Repository can't be read.

Done: `Repository::history` returns `CannotReadHead` there, and a Commit can still be opened by its id (D-78). gix 0.91.0 did not return an empty history: it can't read the stand-in, and its error quotes the file.
