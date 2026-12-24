### D-77 How a Rust File is read [ENGINEERING 2026-12-24]

**Names.** Modules, traits, `impl` blocks and Functions give their name to what is in them, joined by `::`. Nothing else does. The type of an `impl` block loses its generic arguments, so `impl<T> Stack<T>` gives `Stack`; a type that is no plain name, such as `&Vec<T>`, stays whole. The trait keeps its arguments. Comments and spaces go, but for a space between two words, as in `dyn Error`. The second Function of one name is `f#2`, and a Function in it `f::inner#2`: numbers count whole names, in the order of the source. A byte that isn't UTF-8 becomes U+FFFD. A Function whose name would be over 1,000 bytes is left out and counts as an error.

**What belongs to a Function.** The run of `///` lines nearest to it is its doc comment, if nothing but attributes stands between. An empty line or another comment directly under it cuts it off, and then the lines stay with the File. Further down, below an attribute, neither matters. `/** */` and `#[doc]` are no doc comments here. A signature of several lines that ends in `{}` leaves no body.

**What is a test.** A Function with an attribute whose path is `test` or ends in `::test`, and everything in a module that is there only for tests: `cfg(test)` or `cfg(all(test, ...))`, above the module, inside it or at the top of the File. `any(test, ...)` and `not(test)` don't count, nor does `cfg(test)` on a Function or an `impl`.

**Text made to hurt the parser.** tree-sitter is C code that calls itself, once or so for each token, and that takes memory by the square of the length for some broken texts. So each parse has a thread of its own with a stack in proportion to the File, and a limit on the parser's steps, which are the same on every machine. A File over it has no Functions and one error. A File made with the limit in mind can still end the app or take hours. The Orchestrator accepts that for slice 1a: it takes a File made for it, in a Repository that Stephen chose to open, and nothing leaves the machine.

Adds to D-12, D-17, D-47 and D-66.

*Why:* Numbers in a name shift when a Function is added above, so a name says what it can. A doc comment that stands apart is as often a note on the whole section. Code under `any(test, ...)` is there without the tests. A stack overflow or a lack of memory ends the process, and no Rust code can catch either. What would hold for any File is a parser in a process of its own, and nothing here starts one (D-35). A limit on the size of a File doesn't help: 40 KB of `;-` takes 3.4 GB, and sound Files have up to 278 KB. A limit by the clock would put an answer into the cache that depends on how busy the machine was.

*Way back:* Raise the version in the Indexer's tag, and every File is parsed again. Open question 10, on running a pinned analyser as its own process, may bring a home for the parser too.
