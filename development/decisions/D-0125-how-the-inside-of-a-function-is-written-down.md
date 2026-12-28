### D-125 How the inside of a Function is written down [ENGINEERING 2026-12-26]

D-119 says what the steps inside a Function are. This says what the Core's type for them holds, where D-119 leaves it open. Both Indexers follow it.

- **The place of a call** is where its own name starts, since in `a.b().c()` both calls start at `a`. The column is the number of bytes of the line before it.
- **A call of something that isn't a name** goes by what is called, as written, if there is no call and no closure in that, such as `SUBJECTS[kind]`, `(self.f)` or `new kinds[k]`, and by `()` otherwise, as the second call of `f()()` does. Its place is where what it is given starts, or that of its `new` if it has no brackets. It is a working call, given something or not, and a chain may start with one.
- **The lines of a step** run from the first token of its own text to the last, with the closures given to it. So a diamond's are those of its condition, value or pattern, a loop's those of its header, and a `catch`'s the line of that word. A step that stands before it and starts or ends its text isn't counted, unless there is nothing else: a diamond on `posts.iter().any(f)` alone has the own text `…`, and its lines are those of that condition. A call of a guard can lie outside the lines of its diamond.
- **A hexagon says whether it is a loop** or a list call such as `map`. D-121 matches two loops that stand alone, and nothing but the name would tell them apart.
- **Numbers** go from 1 through all levels: a step, then the steps inside it, then those of its ways, way by way. The Indexer gives them, and the Core refuses any others. The levels are counted from 1 too, and a step inside another or in a way is one deeper.
- **Two ways of one diamond may have the same answer**, as two arms under different `#[cfg]` do.
- **Texts share.** The text of a call is a part of the text of what it stands in, so a chain is written down once however many calls it has.
- **What the Core refuses** other than for the two limits (D-120) is a mistake of an Indexer. It reaches the caller as NotUnderstood, and the Indexer logs which rule was broken.

*Why:* Two Indexers would each choose for themselves, and CORE-0011 compares what they give. With a text of its own for each call, a crafted chain of 100,000 calls in a File of 400 KB would take 40 GB. An Indexer that counted in another order than the Core would have lines of what is used that lead to the wrong steps, and nothing would notice.

*Way back:* Nothing of it is stored (D-120), so the type and the Indexers can change together.

**Amended by D-184** (2026-12-28): the type of a way says what it leaves.
