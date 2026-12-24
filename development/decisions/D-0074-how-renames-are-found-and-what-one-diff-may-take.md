### D-74 How renames are found, and what one Diff may take [ENGINEERING 2026-12-24]

**Renames** are those that git 2.44 and later find by default, whatever the Repository's config says. Only Files that are gone and Files that are new take part, in three steps, each with what the one before leaves:

1. Equal ids. By path, each new File takes the first unused one that also has its file name, else the first unused one. A link or a submodule is renamed only this way, and only to its own kind.
2. A file name that is left exactly once on each side, if the two Files are at least 75% alike.
3. All pairs, the most alike first, down to 50%. Of equal ones a pair with one file name comes first, then the first by the new path, then the first in the new File's list. That list holds four Files that are gone. By path, each takes a free place, alike or not, and after that the place of the worst, if it is better, and of equally bad ones the first. With more than 1,000,000 pairs this step is left out.

How alike two Files are is the bytes in lines that both have, over the bytes of the larger File. A line over 64 bytes counts in pieces, and the CR of a CRLF in a text doesn't count.

Three differences from git are on purpose. With more than about a hundred equal Files git gives up looking for the same file name, and this doesn't. A File over 2 MB is not read (D-44), so one that was moved and edited is a deleted and an added File. Git tells only about 108,000 different lines apart, so in Files of many thousands of lines it counts some as equal that aren't, and can find a rename where this finds none.

**Limits** of one Diff:

| Limit | Usual | Over it |
| --- | --- | --- |
| Bytes of the changed Files, each time one is read, and 2,000 more for each | 512,000,000 | `TooManyBytes`, no Diff |
| Work of comparing lines. For a pair of texts: the lines of both without the equal ones at the start and the end, times the power of two above their square root, at least 256. Then an eighth of all lines of both, for each Hunk that is placed | 10,000,000,000 | `TooMuchWork`, no Diff |
| Bytes of the Files compared for a rename, and 2,000 more for each File whose size is looked up | 64,000,000 | No more renames are looked for |
| Lines stepped through for that | 500,000,000 | The same |

Where the search for renames is cut short, or its third step left out, the Files not matched are deleted and added, and a problem of the Diff says so. Its place is `.`, the root of the Repository: a third case beside the two that `Problem::place` names.

Both parts are in the `git` crate and not in the Core. They repeat git's answer and are no rule of Orrery's, and the search reads Files as it goes.

*Why:* `gix-imara-diff` finds no renames, and the crate of gitoxide that does brings filter code in (D-67). A File that was moved and edited would otherwise read as all new, and each of its Functions as removed and added. Compared with git 2.43 on Dec 24, 2026: the same renames in all 2,524 Commits of Polyphony with one parent, and, with lines of context, the same Hunks in every File. Without context git leaves the equal end of two texts out of its search, and then 35 of 16,839 Files have a Hunk elsewhere. In 800 made-up pairs of Commits, 43 had others, all explained by the CR and by a last line without a newline, which git before 2.44 didn't count.

The limits stop a crafted Commit that would keep the app busy for hours. The second counts as the library does. It stops a search after that power of two, and all of the limit took 16 to 64 seconds for random lines, from 300 to 1,000,000 a side. To place a Hunk it may read both texts to their ends, which took up to 16 seconds for all of the limit. A limit on time would give another answer on a slow disk.

*Corrected* on Dec 24, 2026, by the code review of the second pull request: the list of four was described as the four best, the first by path among equal ones, which is not what git does in a tie. The third difference was missing.

*Way back:* Each limit is one constant, and the search for renames is one module behind the same function.
