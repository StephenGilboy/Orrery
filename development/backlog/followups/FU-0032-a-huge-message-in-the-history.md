---
id: FU-0032
picked_up_by: "SVC-0005"
status: "done"
---

One Commit with a message of 510 MB fits the limit of a page of history or a search (D-78), and can take 2.2 MB on disk. The code review of GIT-0002 listed one made of bytes that are not UTF-8: about 5 seconds and 3.5 GB of memory at the peak. D-78 says about 3 seconds and names no memory. No real Commit is like that; the longest in Polyphony has 47 KB.

The message is copied once, and then made text as a whole, though only its first paragraph is needed. Two ways to close it: read the subject alone and copy nothing, or refuse a Commit over a few megabytes in a history, as opening one does over 2,000,000 bytes. The second changes D-78, so it needs a decision of its own. The code is in `crates/git/src/commits/`, which is not in SVC-0003's `paths`. SVC-0003 is where an open or a list that costs too much is called off, as with FU-0015.

Two test cases go with it, whoever changes the walk through the history (`crates/git/src/commits/history.rs`). The last review of GIT-0002 found that no test holds them. The code is right in both today: `history` and a search for an older number answer `Damaged`.

- A parent so damaged that its size can't be read, such as an empty file. The test there is damages one whose size can still be read.
- A damaged parent while the file `shallow` names a Commit. In the test there is, `shallow` is empty.

Moved from SVC-0003, which lists no history. SVC-0005 is the first that does.

Done by SVC-0005 (D-94): the list reads the first 2,000,000 bytes of a message, and the message isn't copied. The same Commit now takes 0.8 seconds and 0.5 GB. Both test cases are there.
