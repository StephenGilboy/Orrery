### D-142 How a Tour is written down [ENGINEERING 2026-12-27]

**A place** has one text, which is also its JSON. The System, a group, a File and a Function have the text of their id (D-68, D-140), such as `function:src/calls.rs//claims`. A step has `step:`, its path of numbers, `:` and the id of its Function, such as `step:3.1:function:src/calls.rs//claims`. The numbers go from 1 to 4,294,967,295, with a `.` between them and no zero or sign before them. What each counts is CORE-0012's to say. A Package of Strata is no place, and only a Function has steps.

**A View** is stored as its place, its side (`base` or `head`), what is lit up, each with its place and its label or `null`, and its words. **A Tour** is stored as its Views, the writer's name or `null`, and the flag that it was generated, which can't be false. The event is `TourSet` and its subject `tour`, so a new Tour replaces the one before it.

**What counts as text** is as in a Narration (D-82): characters are Unicode scalar values, text of nothing but white space and control characters is refused, and the rest is kept as given. That holds for the label of one thing too, which has none or one that says something. The writer's name is cleaned and cut as there, and a Tour whose writer gave none that can be seen has none.

**One thing is lit up once** in a View. The second time is refused, also if both say the same.

**A Tour is about the Pull request and not about a Step.** Opening it again with other Steps keeps the Tour. The Core doesn't know whether its places are there; SVC-0011 looks.

**Our own refusals hold no text** that was handed in, so they can be logged. An error of the JSON reader can quote what it read, and is not logged as it is.

Adds to D-66, D-82, D-139 and D-140.

*Why:* The state file is never rebuilt (D-32), so the text is written down before anything stores it. The numbers of a step stand before the Function's id because a name can hold any character, and a path can hold `:`. One place with two texts could be lit up twice, and one thing with two labels can't be drawn.

*Way back:* Until STO-0003 and SVC-0011 store a Tour, the types can simply change. After that a new text needs a migration of the state file. A limit can be raised at any time.

**Amended by D-161** (2026-12-28): what each number of a step counts, in “A place”.
