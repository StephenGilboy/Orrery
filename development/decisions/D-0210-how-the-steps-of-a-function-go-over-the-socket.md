### D-210 How the steps of a Function and an explanation go over the socket [ENGINEERING 2026-12-30]

**Which Function.** A path and a name lead to the Function that the head has there. If the head has none, they lead to one of the base, under the path that its File has in the base, and only if the head lacks that Function. The old path of a Function that is still there leads nowhere. What is given is the version that an explanation is about (D-201), so a moved Function is as the head has it. If the head has the Function and it can't be taken apart there, it isn't opened, whatever the base has.

**The steps** are a flat list in the order of their numbers. Each says in which step it stands and in which way of that one, counted from 1. All numbers are those of the explained version, the same that an explanation gives.

**What is cut.** The name of a step or an input has at most 100 characters, as D-201 wants it back. Every other text has at most 200, and each cut text has beside it how many characters are left out. The path and the name of a Function are never cut, since they have to be sent back. A step lists at most 100 things that it uses, inputs first, and says how many more there are.

**One reading at a time.** Each opening of a Pull request has a gate that an opening over the socket goes through. The window doesn't. Who waits there for 20 seconds is refused with `still_reading`.

**A line that isn't a message** is refused with one sentence of ours, the same for each. It holds nothing of the line, not even the name of an unknown field.

Amends D-96 and D-159 in the words for a line that isn't a message. Adds to D-164, D-198 and D-201.

*Why:* Steps can stand in each other 32 deep, and as JSON that would come near the depth at which a reader gives up. A Function can be made to take ten seconds and a checkout can hang for good, so four programs that ask could take four processors, or every connection. With the gate a hang costs the one that reads. `serde` puts what was sent into its errors, and a path or a sentence of Claude's has no place in one. Nobody but `orrery-mcp` reads these words, and it is built with the socket.

*Way back:* `service::socket` and `mcp` are built together, and nothing of this is stored.
