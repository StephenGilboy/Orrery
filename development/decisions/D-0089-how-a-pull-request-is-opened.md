### D-89 How a Pull request is opened [ENGINEERING 2026-12-25]

**Three stages**, git, index and core, one after the other. Each writes one line to the log. The state file is opened in the last, and slots are stored when everything else has worked, so an opening that fails gives none.

**The state file** is opened anew for each opening, on a handle of its own.
- If another Orrery gives a slot between reading the table and storing it, the table is read and the Scene laid out again, five times at the most.
- If another Orrery sets the file aside in that time, it is opened once more.
- If it can't be used, that is a warning and no error. The answer is complete. If the slots can't be read, the Packages stand as if none had been given yet.
- Each file that is set aside gives a warning at every opening, until somebody moves it away.

**Problems.** The summary has those of the Diff and of both Snapshots, whether or not the Diff has the File. What is equal for both Commits is told once. A Pull request with nothing to show gives them with its error.

**Functions that one side lacks.** If one of the two Snapshots lacks the Functions of a File of the Diff, for a reason of D-88, neither has them in the answer. The File then has no Function changes and its Hunks are outside any Function. A renamed File is one File.

Adds to D-44, D-51, D-84 and D-88.

*Why:* An error for the state file would close the Pull request to you over a file that only holds marks and places. Handles are cheap, and an opening that takes seconds must not hold the one that commands use. Of a File whose Functions are known on one side only, every one would read as added or removed, which is wrong.

*Way back:* It is all in `service::open`, but for the Functions, which are one function of the Core. Nothing of it is stored.

**Amended by D-206** (2026-12-30): the stage core also reads the Files that a new Function may have come from, to find out.
