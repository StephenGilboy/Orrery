### D-201 How an explanation of a Function is written down and looked at [ENGINEERING 2026-12-29]

**Which version.** An explanation is of the head if the head has the Function, and of the base only if the head lacks it. The Core works that out from the Function in the two Commits, and nobody hands it in. The number of a step is that of the version that is explained. An input is counted there too, in the order of the code, and not in the list of two Commits.

**It is stored** as this:

`{"function":{"path":"src/a.ts","name":"publishing"},"side":"head","steps":[{"number":7,"name":"publishPageIndex","line":"Builds the new list.","ends":null,"holds":"the new list","calls":{"path":"src/api.ts","name":"publishPageIndex"}}],"inputs":[{"number":3,"name":"slug","holds":"the name of the page"}],"route":[{"path":"src/tools.ts","name":"runTool"}],"by":"Claude","generated":true}`

Every field is always written: `null` for what a step or a writer doesn't have, `[]` for a list without anything. A field that is left out is refused, and so is `null` for a list. A field that isn't here is passed over, as in a Narration, and is gone when the explanation is written again. As in D-157 this is the form of the state file, and an answer to the Narrator has one of its own.

**The Core looks** first whether there is a line, an input or a route at all, then at how many there are of each. Then it goes through the lines, the inputs and the route in the order in which they were given, and stops at the first thing that is wrong. A route alone is an explanation.

| At one | It is refused if, in this order |
| --- | --- |
| A line | its number is there already; `line`, `ends` or `holds` is empty by D-82 or too long; what `calls` names can't be a Function; the version has no step of this number; the first 100 characters of the step's name, without white space where they are cut, are others; `ends` stands at a step without a way that ends the call; `holds` stands at one whose value has no name; `calls` stands at one that calls nothing, or where Orrery knows the Function, or names one that the version lacks |
| An input | the same, as far as an input has it |
| A Function of the route | it can't be one; it is the explained one; it is in the route already; the version lacks it; it isn't the first, and its name stands in the text of none before it |

After the route the explained Function's own name is looked for in the same way, in the text of any of them.

A refusal has the number that was given with a line or an input, wherever it stands in the list, and for the route the place, counted from 1. The explained Function has the place behind the last. No refusal has a text that was handed in.

**What Orrery knows of a call** is `in this function` and `in this file` (D-198). `imported` says that the name comes from elsewhere and not from where, so Claude may name the Function there. A decision, a loop or a list call that calls something has no answer by D-198, so Claude may name one there too. A step calls nothing if no call belongs to it, whatever its symbol.

**The name that is looked for** in a route is the last part of the Function's name, behind the last `::` or `.`, without the `#2` of a second one of that name and without `r#` before it. It has to stand there as a word: where it begins or ends with a letter, digit, `_` or `$`, there is none of those right next to it. A sign at its end is no part of a word, so `[key]` is there in `jobs[key]()`. The text of a Function goes from its signature to its end. Its doc comment doesn't count, since that often names a Function that isn't called. A comment inside does.

So the check lets through what isn't true, as D-186 says. A Function's own name stands in its text, so a second one with the same last part passes behind it, such as `B.save` behind `A.save`. It also refuses some routes that are true, and they have to be left out:
- through `new Page(…)`, whose Function is `Page.constructor`;
- through a Function that is imported under another name, or that `export default` has without a name;
- through a Function that is called without its name, as `from` is by `.into()`, `add` by `+` and `fmt` by `{}`;
- through a key without a letter or digit, such as `"/"`, one that ends in `.` or `::`, or one that is written with an escape;
- through a computed key with spaces, since `[a + b]` is named `[a+b]`.

**A stored explanation fits** if it is of this Function and this version, if each number has its name, if `ends`, `holds` and `calls` still have something to stand at, and if the version has each Function that it names. Neither the texts of the route nor what Orrery knows of a call is asked again. The two Commits are the same, so the texts are. And if Orrery has learned where a call leads, its own answer goes before Claude's and the rest stays: otherwise the first better rule for calls (FU-0173) would throw away every line.

Reading the JSON refuses what can be seen without the version. A number or a name that no step has is for the question above.

Adds to D-157, D-185, D-186 and D-198.

*Why:* The state file is never rebuilt (D-32), so its form is settled before anything stores one. The number that was given is the one that Claude can find again. Whoever hands in an explanation can't ask for the wrong version if there is nothing to ask with.

*Way back:* Until STO-0006 stores one, the types can simply change. After that a new form needs a migration of the state file.
