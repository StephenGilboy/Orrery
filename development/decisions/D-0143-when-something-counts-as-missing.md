### D-143 When something counts as missing [ENGINEERING 2026-12-27]

When the sentences of D-128 stand somewhere, in the cases that it leaves open.

**A File was read in part** if a place in its code could not be parsed, or if none of its Functions are there, because there was no thread to parse it on or no room for them. One of its two sides is enough. A File that was moved has two paths, and each counts for its own side. A File that was added doesn't count for another that had its path in the base.

**Every changed line is here** also for a File that was only moved, got another mode or is empty: no line of it is missing. With all changes of a File hidden it stands there too, because nothing says there that lines are missing.

**A refused entry has changed** if only one of the two Commits has it, or if git's id for it or its kind differs: a File, one that can be run, a link, a submodule or a folder. A refused folder is refused as a whole, so it has changed if anything in it did.

**Both sentences of the steps pane** are one paragraph, that about the names first.

**In the diagnostics** the number of problems stays above the list, and D-128's line stands between the two.

Adds to D-44, D-88 and D-128.

*Why:* Each follows from what D-128 says of the map and of the diff. The service has to tell these cases from what it read, since the words of a problem are for people and a path can hold the same words.

*Way back:* The three answers are made in `service::snapshot`, `core_rules::model` and `git::changes`, and the words are in `app`. Nothing is stored.
