### D-210 How the steps of a Function and an explanation go over the socket [ENGINEERING 2026-12-30]

**Which Function.** A path and a name lead to the Function that the head has there. If the head has none, they lead to one of the base, under the path that its File has in the base, and only if the head lacks that Function. The old path of a Function that is still there leads nowhere. What is given is the version that an explanation is about (D-201), so a moved Function is as the head has it. If the head has the Function and it can't be taken apart there, it isn't opened, whatever the base has.

**The steps** are a flat list in the order of their numbers. Each says in which step it stands and in which way of that one, counted from 1. All numbers are those of the explained version, the same that an explanation gives.

**What is cut.** The name of a step or an input has at most 100 characters, as D-201 wants it back. Every other text has at most 200, and each cut text has beside it how many characters are left out. The path and the name of a Function are never cut, since they have to be sent back. A Function lists its first 100 inputs, and a step the first 100 things that it uses, inputs first, and its first 100 ways. Each list has beside it how many more there are. What stands in a way that isn't listed, or uses such an input, is there with its number.

**What was said.** Beside the steps stands what the state file has of the explanation: `none`, `unreadable`, `does_not_fit`, or all of it, by the numbers of steps and inputs. One that fits in all but one line is given as `does_not_fit`, with none of its lines, and so is one of a Function that can't be taken apart. The Functions that it names stand once each in a list, `named`, and `calls` and `route` have places in that, from 1. So the only text from the Repository in it is that list. The explanations of a Pull request are read once, when it is opened. If the state file can't be used, the answer is `none` for all of them: the window has a warning then, and what a program says is refused.

**One reading at a time.** Each opening of a Pull request has a gate that an opening over the socket goes through. The window doesn't. Who waits there for 20 seconds is refused with `still_reading`.

**A line that isn't a message** is refused with one sentence of ours, the same for each. It holds nothing of the line, not even the name of an unknown field. The words for a Function that is not there are constant too, for `function_steps` and for `function_source`.

Amends D-96 and D-159 in the words for a line that isn't a message. Adds to D-164, D-198 and D-201.

*Why:* Steps can stand in each other 32 deep, and as JSON that would come near the depth at which a reader gives up. A Function can be made to take ten seconds and a checkout can hang for good, so four programs that ask could take four processors, or every connection. The limits of the lists keep an answer to what its File of at most 2 MB can fill: the largest found has 14.5 MB, with control characters in the answers of its ways. Without them a File of 2 MB with 900,000 inputs gave 64 MB. Four such answers at once add 85 MB. Reading is what takes memory, up to about 1,600 MB for a File made for it, as when you open that Function in the window (D-165). The gate lets that happen once at a time and not four times, and no limit of an answer would make it less. With the gate a hang costs the one that reads. `serde` puts what was sent into its errors, and a path or a sentence of Claude's has no place in one. Nobody but `orrery-mcp` reads these words, and it is built with the socket.

*Way back:* `service::socket` and `mcp` are built together, and nothing of this is stored.
