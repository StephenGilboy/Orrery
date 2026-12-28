### D-165 What is kept of the Functions that were opened [ENGINEERING 2026-12-28]

**What.** Every answer that isn't an error, so a Function that can't be taken apart too: its reason is the same next time. An error is about the Repository or a thread, so the next call tries again.

**For how long.** While the Pull request is open. The list is replaced together with the Pull request, under the same lock, also if the same one is opened again. An opening that ends after that keeps its answer in the list that is gone. Moving the Marker changes nothing in it.

**How much.** At most 64 answers (D-120), and together at most 128 MB by an estimate. The one asked for longest ago goes first, and the last one always stays, however large it is. The estimate is, for both Commits together:
- 75 bytes for each byte on the lines of the Function,
- 1,500 bytes for each step,
- 16 bytes for each line of what is used, which is its size.

The most measured on crafted Functions were 73 for a byte, with 65,600 inputs of one letter, and about 1,000 for a step. A Function on a line that it shares, as in a File on one line, counts all of that line. That errs on the safe side.

**Two at once.** Two callers who ask for the same Function while it isn't there yet both read it, and the later answer stays. Neither waits for the other.

**The log.** Each time a Function is read, one line has its id in quotes, the milliseconds, the steps in the base and in the head, and `opened`, `opened in part`, `refused`, or `failed` with the reason. An answer that was kept writes none, and neither does a call with no Pull request open. No source text and no name of a step is written.

**A File that stopped being text.** The Snapshot of that Commit has no Functions of it, so by D-164 they are only in the other, and the answer says so of all their steps. It reads as if they had come or gone. Whoever shows it can tell from the File's own change.

Adds to D-164. Amends D-120, which had the number of answers as the only limit.

*Why:* Going back to a Function should cost nothing, and 64 crafted Functions of 2 MB would take over 6 GB. A real one of 1,000 bytes and ten steps in both Commits counts 0.18 MB, so the 64 decide for real code. Counting the memory exactly would need every type of the Core to know its size.

*Way back:* One file in the service, with the four numbers at its top. Nothing is stored.

**Amended by D-171** (2026-12-28): the estimate has 100 bytes for each byte, 2,000 for each step and 36 for each line of what is used, and counts the places too.
