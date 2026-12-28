### D-159 How Annotations are checked, sent and shown [ENGINEERING 2026-12-28]

**The check** is part of the command that sets a Narration, so it holds for whoever sends one. Each Annotation is looked at by itself, first its own form (D-157), then whether the Step has a File with changed lines and this path on this side, and that side all the lines, and last whether the part is in its line exactly once. A part that overlaps itself, as `aa` does in `aaa`, is there twice. The line is taken as `step` gives it: without its newline, and with a replacement character for bytes that aren't UTF-8. A File is read only once its path was found in the Step, each side once, and no other command waits meanwhile.

**A refusal** has a reason of its own for each row of the table in D-154, and beside it the number of the Annotation, from 1, where one is meant. A list that isn't of the right form is no message, and is refused in words of ours, because those of the reader quote what was sent.

**Who gives them back.** Only `step`, each with its words, its side, its lines, its File as a place in the list of files, from 0, and its part as the numbers of its first and last character, from 1, a character being one Unicode scalar value. `steps` and the answer to a command say how many there are. One that is stored but doesn't stand in its Step comes with no File and no part.

**In the diff by change** the window says which lines it wants noted, and is told for each its File and the change that it stands under. Both limits on that diff, that of D-94 and that of the window, go by the lines that are there without any Annotation. The others may take 1,000,000 bytes in one answer. The File with which they pass that, and those after it, come without them. An Annotation there has a change only if all its lines are given all the same. Its note stands above the first of its lines that is given under that change, since a line of its own can stand under another one. With `Whole file` every line counts, as before.

**Reading again.** The window reads the diff again when the lines of the Annotations become others, not when only words do. While it reads for one set of them it asks for no other, and then for the newest. If that reading fails, the diff that is there stays, and the next change of the state asks again.

Changes the 65,536 bytes of D-96 to 131,072. Adds to D-94, D-96, D-153 and D-157.

*Why:* If a long line that somebody annotates counted as any other, a program on the socket could push changed lines out of the window, and Narration must never change which Hunks you see. An answer that reads Files after a command is done could fail though the command went through, so it only counts. If each new set of Annotations made the reading for the one before worthless, a program that sends them without end would keep the diff from ever coming.

*Way back:* `service::socket` and `mcp` are built together, and nothing new is stored. The check can go without a trace, and then an Annotation can stand at lines that aren't there.
