### D-44 What the diff leaves out, and how it says so [ENGINEERING 2026-12-23]

A File is binary when either side has a zero byte in its first 8,000 bytes, which is git's rule. A File over 2 MB on either side is too large. Both are listed in the Change set and flagged, with no Hunks and no line totals, and both have a line count of 0. A symbolic link or a submodule on either side is treated the same way: a change to it is listed and flagged, with no Hunks. A tree entry whose path is not UTF-8 or would leave the Repository is refused and reported as a problem that names it, with the odd bytes escaped. A Pull request's summary carries these problems and the window shows their number beside the step list, so nothing is left out in silence.

*Why:* D-15 promises that every Hunk is shown. The promise holds only if what has no Hunks is visible as such. GIT-0003 already stops at 2 MB, and a diff that read further would undo that.

*Way back:* Raise the limit, or show the head of a large File.
