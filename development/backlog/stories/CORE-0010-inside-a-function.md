---
id: CORE-0010
context: core
epic: CORE
title: The model of the inside of a Function
status: done
type: domain
wave: 16
branch: story/CORE-0010-inside-a-function
model_tier: mid
paths:
  - "crates/core/src/inside/**"
  - crates/core/src/lib.rs
  - crates/core/tests/inside.rs
  - crates/core/tests/insides/mod.rs
depends_on: [CORE-0001]
decisions: [D-11, D-45, D-65, D-66, D-80, D-119, D-120, D-121, D-122, D-125]
blocked_by_oq: []
acceptance:
  - "The inside of a Function has what goes in, what comes out, its steps, and the calls that were left out with their lines; claims_for_routed at #565's base can be written down in it by hand, as D-119 has it, and read back equal"
  - "A step has one of five symbols, of which the hexagon says whether it is a loop, a name, the name its value is bound to if any, its own text, its lines, whether it may leave, the calls that belong to it, its ways if it is a diamond, and the steps inside it, which a diamond can have too"
  - "A step that isn't a diamond and has ways, a diamond with none, an empty name of a step, a call or an input, an empty name that a value is bound to, an empty answer and an empty type are each refused with a typed error that names the line of the step or call, or the Function's first"
  - "Steps are numbered in the order of D-119 through all levels, a step before those inside it; a step may use what goes in and steps with a lower number, and one that uses itself, a later one or a number that isn't there is refused"
  - "A call that is in two steps, or in a step and in the list of what was left out, is refused, and so is a step or a call whose lines lie outside those of the Function, which the constructor is given; 100,000 calls of one chain that were left out share its text"
  - "2,000 steps, 32 deep, are taken; 2,001 give TooManySteps and 33 deep TooDeep, and neither is a panic; nor is a tree that is 100,000 deep"
  - "A name or a text of 200 characters is kept; a longer one is 199 and an ellipsis, cut between two characters, with the whole text beside it"
  - "The trait that gives the inside of a Function takes a path, the File's bytes and the Function's name, and answers with the inside, with the reason there is none (NoSuchFunction, NoBody, NotUnderstood, TooManySteps or TooDeep), or with nothing if there was no thread to parse on"
tasks:
  - "The types and what they refuse"
  - "The trait"
---

## Intent
There is one way to write down what a Function does, step by step, which both languages use and in which nothing can be left out without a word. Zoom 1 stands on it: the Indexers fill it, the Core compares and places it, and the window draws it.

## Interface
```rust
pub struct Inside { /* private */ }        // takes(), gives(), steps(), left_out(), text(), in_order()
impl Inside {
    pub const MOST_STEPS: usize = 2_000;
    pub const DEEPEST: usize = 32;
    pub fn new(function: LineRange, parts: InsideParts) -> Result<Self, InsideError>;
}
pub struct InsideParts { pub takes: Vec<Input>, pub gives: Option<CodeText>, pub steps: Vec<InnerStep>, pub left_out: Vec<Call>, pub text: CodeText }
pub struct Input { pub name: CodeText, pub written_type: Option<CodeText> }
pub struct InnerStep { pub number: InnerNumber, pub symbol: Symbol, pub name: CodeText, pub bound_to: Option<CodeText>,
    pub text: CodeText, pub lines: LineRange, pub may_leave: bool, pub calls: Vec<Call>, pub uses: BTreeSet<Source>,
    pub ways: Vec<Way>, pub inside: Vec<InnerStep> }
pub struct Way { pub answer: CodeText, pub leaves: bool, pub steps: Vec<InnerStep> }
pub struct Call { pub place: Place, pub name: CodeText, pub text: CodeText }
impl CodeText { new(&str), part(&self, Range<usize>) -> Option<Self>, as_str(), shown() -> Cow<str> }
pub struct Place { pub line: LineNumber, pub column: Column }   // Column: the bytes of its line before it
pub enum Symbol { Diamond, Funnel, Hexagon(Each), Wedge, Cube }
pub enum Each { ListCall, Loop }
pub enum Source { Input(InputNumber), Step(InnerNumber) }       // both counted from 1
pub enum NotOpened { NoSuchFunction, NoBody, NotUnderstood, TooManySteps, TooDeep }   // From<InsideError>
pub trait Opener { fn open(&self, path: &RepoPath, bytes: &[u8], name: &QualifiedName) -> Option<Result<Inside, NotOpened>>; }
```
`Step` is taken by the Walkthrough, so a step inside a Function has another name in the code. The slanted sheet isn't a step: it is an `Input`, or what comes out.

## Notes
`text` is the own text of the whole body without gaps, for D-121's last rule. `uses` may be empty for all steps until IDX-0006 and IDX-0007 fill it. A `Call` has its place, line and column, since `clone` can be on a line twice, its name by D-119 or D-125, and its chain up to and with the call as own text, which D-121 matches left-out calls by. That text is a part of one that all calls of the chain share. The steps are a tree, and 32 levels are few enough to let go of it on a usual stack; the test does that. This is not stored, so it needs no form for the cache (D-120). The Glossary's Symbol says what a step inside a Function is; add Way.

## Out of scope
Reading any language (IDX-0004, IDX-0005). Comparing two Commits (CORE-0011).
