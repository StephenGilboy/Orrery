### D-157 How an Annotation is written down and looked at [ENGINEERING 2026-12-27]

**An Annotation is stored** with its Narration, as its side, the path on that side, the first and the last line, the part or `null`, and its words:

`{"side":"head","path":"src/calls.rs","first":148,"last":148,"part":null,"words":"The claims are checked here."}`

They stand in the field `annotations` of the Narration, in the order in which they were given. A Narration without any is written without the field, as it was before there were Annotations, and one without the field has none. The field can't be `null`, and `part` has to be there.

**This is the form of the state file and of nothing else.** An answer to the Narrator gives them as D-153 says, with the File as its place in the Step and the part as two numbers, because a path and a part are text from the Repository (D-99).

**The Core looks at them one by one**, after the text and their number. At each it looks first at what can be seen without the File: the words, the numbers of the lines, the path, and last the form of the part. Whoever knows the Files looks after that whether the Step has this one with these lines, and then whether the part is in its line once, before it goes on to the next Annotation. The first that is wrong is named by its number, counted from 1, and by nothing that was handed in.

**What counts as text** is as in a Narration (D-82), for the words and for the part: characters are Unicode scalar values, nothing but white space and control characters is refused, and the rest is kept as given.

**Lines that a File doesn't have in full** on their side are not cut to those that are there. They stand nowhere, and whoever asks is told which they are.

Adds to D-66, D-82 and D-153. Amends D-154, which has the File and its lines before the form of the part.

*Why:* The state file is never rebuilt (D-32), so the form is written down before anything stores it. A text that is the same as before for a Narration without Annotations keeps an older Orrery able to read it until STO-0004 gives the file its new version (D-144). Of two things that are wrong in one Annotation it matters little which is named, so the Core doesn't have to wait for the File to say what it sees by itself. A note about lines of which half are gone would say something about code that isn't there.

*Way back:* Until STO-0004 and SVC-0012 store an Annotation, the types can simply change. After that a new form needs a migration of the state file.
