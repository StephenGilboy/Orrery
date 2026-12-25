---
id: FU-0045
picked_up_by: "SVC-0005"
status: "done"
---

`diff_lines` refuses texts that can't be the ones the Hunks came from, but it can't notice every wrong one (CORE-0007). If the base and the head change places and each Hunk has as many removed lines as added ones, the lines come back the wrong way round and look right.

So the diff query has a test in which the two sides can be told apart: a File with one line replaced by one, a renamed File, an added one and a deleted one, each with the texts of its lines written out.

The query also takes the ids to hide for a whole Step, and `diff_lines` takes those of one File and refuses any other (CORE-0009). `changes_in` gives the ids of a File without its texts. So first refuse an id that is in no File's list, before any text is read, and then hand each File only its own. The test names one id of this Step together with one of another Step, and gets UnknownChange and no lines.
