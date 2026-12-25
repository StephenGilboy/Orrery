### D-84 The state file [ENGINEERING 2026-12-25]

`state.sqlite` is opened with the same care as the cache (D-79), by the same code. What differs is what happens to a file that can't be used, because this one can't be made again.

**What it holds.** `events` has a row for each event: the two Commit ids of its Pull request, the text of its subject if it has one (D-82), and its JSON. An index holds one row for each subject, and the order is the order of adding. `slots` has the parent, the child and the slot. No parent is the empty text. Version 2 of the schema adds `repository`, the path of the checkout, for a person who looks for the folder; nothing reads it.

**A newer file** is refused and stays where it is, if SQLite can read its version. That is asked first. A write that was cut off in it is rolled back by SQLite, as it is in every file it opens. **An older one** is migrated in one transaction.

**A damaged file is set aside**, as `state.damaged-1.sqlite` or the next number that neither a file nor a journal has. An empty file counts as damaged: a crash can leave one, and it must not pass in silence. A journal that is still there goes along. The new names are hard links, which replace nothing, the journal's first; the folder is synced; then the file's old name goes, and after another sync the journal's. So the pair is whole under one name wherever it stops, and one file may end up with two. Every opening names all files that are set aside. It names them, and a newer file, by their real paths, with no link in them. On macOS a temporary folder is behind a link, so such a path isn't compared with the folder that was opened. A disk without hard links leaves the file where it is, and it can't be used.

**An Orrery that still has the old file open** can't use it any more. SQLite looks for a journal by its name, so it would play the new file's journal into the old one and delete it. Every call therefore takes the lock on the folder, as opening does, and compares the file at the name with the one that was opened before SQLite reads anything. The lock isn't shared between calls: an opening would then wait for as long as others keep calling.

**A row that can't be read** is passed over and counted, an Opened apart from the rest. A row whose event has another subject than the row is one. An index that disagrees with its table makes the whole file a damaged one, since nothing says which of the two is right, and so does a slot that can't be read, because its place would be given away.

**Slots** are only ever added. A table that disagrees with what is stored is refused as a whole.

**On macOS** every write is flushed through the disk's own cache (`fullfsync`). `recent.json` is written beside itself and renamed.

**What is not covered.** Another tool can switch the file to a write-ahead log. Orrery never does, and doesn't set such a log aside with a damaged file. A wrong bit in a journal's header can make SQLite throw it away, and take the half-written file for a sound one. A wrong bit in the version can make a sound file look newer; it is then refused and not lost.

Adds to D-32, D-50, D-52, D-79 and D-82.

*Why:* What you marked can't be worked out again. Setting the file aside for one bad row would lose every mark for one, and an error would close the Pull request to you. If the journal's old name went first, a stop there would leave a file with half a write in it that every check finds sound; that was tried.

*Way back:* A new version of the schema with its migration. The names of files that are set aside, and the counts, can change at any time.
