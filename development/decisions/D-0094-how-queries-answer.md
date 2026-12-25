### D-94 How queries answer [ENGINEERING 2026-12-25]

A query copies what is open and then works on the copy, with no lock held. It changes nothing and writes no line to the log. Every answer about a Pull request carries its id; a query doesn't ask for one (D-53).

**History.** The title and the number of a Commit in the list or a search are read from the first 2,000,000 bytes of its message. For every Commit that can be opened, that is all of it. If the subject isn't at its end by then, the Commit has no number.

**Finding.** A text that starts with `#` is a number, which has no zero in front and nothing before it. Any other text is the start of an id, so `1234` is one.

**The last run** is that of the last opening that succeeded, with the problems it found. It is kept when another Repository opens, which closes the Pull request.

**The source of a Function** is asked for from the base or the head, and is looked up in the Snapshot of that side alone. A Function that only the other side has is unknown.

**The diff of a Step** may hold 500,000,000 bytes: for each line its size in memory and its text. The first File that doesn't fit, and those after it, come with their changes and `TooMuch` in place of lines. A File with no Hunks has its reason all the same, and one with every change hidden has no lines to give. So in the window hiding the first Files makes room for the next. The Narrator can't hide, so it can't read such a Step to its end.

Adds to D-44, D-53, D-74, D-78 and D-92.

*Why:* A Commit of 510 MB made the list take 3.5 GB, because its message was made text as a whole (FU-0032). To refuse the list would let one odd Commit hide all the others. One blob of empty lines at 200 paths takes a few kilobytes in a Repository and passes the limits of D-74, and its diff would take tens of gigabytes. An error for the whole Step would leave none of it to read. With the limit the plan review measured 662 MB for that Step, and 1,165 MB for lines of one letter. The largest Step of Polyphony's #64 has under 10,000 lines.

*Way back:* It is all in `service::api::queries`, but for one constant in `git::commits`. Nothing of it is stored.
