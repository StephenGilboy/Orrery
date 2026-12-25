---
id: FU-0045
picked_up_by: "SVC-0005"
status: "open"
---

`diff_lines` refuses texts that can't be the ones the Hunks came from, but it can't notice every wrong one (CORE-0007). If the base and the head change places and each Hunk has as many removed lines as added ones, the lines come back the wrong way round and look right.

So the diff query has a test in which the two sides can be told apart: a File with one line replaced by one, a renamed File, an added one and a deleted one, each with the texts of its lines written out.
