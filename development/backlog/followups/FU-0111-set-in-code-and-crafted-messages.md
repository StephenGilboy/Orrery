---
id: FU-0111
picked_up_by: ""
status: "open"
---

What the review of the second half of APP-0015 (#165) found and let pass:

- A fence with blanks before it, for example inside an item of a list, doesn't begin a block of code (D-132). In the message of a Pull request the lines of such code are now joined into one, where they were shown one below the other before. Only a line that begins with four spaces or a tab still stands on its own. The rows of a table and lines that begin with `>` run together in the same way.
- A line that begins with fewer than four spaces and then a tab is joined too, though a tab alone keeps it on its own.
- D-141 says that 100,000 letters of any other text took about 50 ms to lay out. For a message made for it that no longer holds. In a release build in the cloud the first frame took 470 ms with 25,000 lines of `` `a` ``, and 620 ms with 33,000 lines that each have a letter and a direction mark. With words it took 80 ms. Each frame after the first took less than 5 ms.
- No security test opens a folded section.

It waits because nothing is lost: each letter is still there to read, and the first frame is late only for text that nobody writes by hand.

What settles it: a decision on what a set-in fence, a table and a quote look like, in a message and in a Narration alike, with the next story that changes `panels/marks.rs`. The test goes with it.
