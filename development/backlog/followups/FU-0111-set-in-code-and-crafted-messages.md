---
id: FU-0111
picked_up_by: ""
status: "open"
---

What the review of the second half of APP-0015 (#165) found and let pass:

- A fence that is set in, for example inside an item of a list, doesn't begin a block of code (D-132). In a pull request's message the lines of such code are now joined into one, where they were shown one below the other before. The rows of a table and lines that begin with `>` run together in the same way.
- A line that begins with a tab, or with four spaces or more, counts as set in. One that begins with fewer spaces and then a tab doesn't.
- D-141 says that 100,000 letters of any other text took about 50 ms to lay out. For a message made for it that no longer holds: the first frame took 470 ms with 25,000 lines of `` `a` ``, and 620 ms with 33,000 lines that each have a letter and a direction mark. With words it took 80 ms. Each frame after the first took less than 5 ms.
- No security test opens a folded section, and no test presses Escape while a row has the focus. The reviewer tried Escape there and it does what it should.

It waits because nothing is lost: each letter is still there to read, and the first frame is late only for text that nobody writes by hand.

What settles it: a decision on what a set-in fence, a table and a quote look like, in a message and in a Narration alike, with the next story that changes `panels/marks.rs`. The two tests go with it.
