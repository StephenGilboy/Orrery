---
id: CORE-0010
context: core
epic: CORE
title: The model of the inside of a Function
type: domain
wave: 16
branch: story/CORE-0010-inside-a-function
model_tier: mid
paths:
  - "crates/core/src/inside/**"
  - crates/core/src/lib.rs
  - crates/core/tests/inside.rs
depends_on: [CORE-0001]
decisions: [D-11, D-45, D-65, D-66, D-80, D-119, D-120]
blocked_by_oq: []
acceptance:
  - "The inside of a Function has what goes in, what comes out, its steps, and the calls that were left out with their lines; claims_for_routed at #565's base can be written down in it by hand, as D-119 has it, and read back equal"
  - "A step has one of five symbols, a name, the name its value is bound to if any, its own text, its lines, whether it may leave, the calls that belong to it, its ways if it is a diamond, and the steps inside it, which a diamond can have too"
  - "A step that isn't a diamond and has ways, a diamond with none, and an empty name are each refused with a typed error that names the step's line"
  - "Steps are numbered in the order of D-119 through all levels, a step before those inside it; a step may use what goes in and steps with a lower number, and one that uses itself, a later one or a number that isn't there is refused"
  - "A call that is in two steps, or in a step and in the list of what was left out, is refused, and so is a step or a call whose lines lie outside those of the Function, which the constructor is given"
  - "2,000 steps, 32 deep, are taken; 2,001 give TooManySteps and 33 deep TooDeep, and neither is a panic"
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
pub struct Inside { takes: Vec<Input>, gives: Option<String>, steps: Vec<InnerStep>, left_out: Vec<Call>, text: String }
pub struct InnerStep { number, symbol: Symbol, name, bound_to: Option<String>, text, lines: LineRange,
                       may_leave: bool, calls: Vec<Call>, uses: Vec<Source>, ways: Vec<Way>, inside: Vec<InnerStep> }
pub struct Way { answer: String, leaves: bool, steps: Vec<InnerStep> }
pub enum Symbol { Diamond, Funnel, Hexagon, Wedge, Cube }
pub trait Opener { fn open(&self, path: &RepoPath, bytes: &[u8], name: &QualifiedName) -> Option<Result<Inside, NotOpened>>; }
```
`Step` is taken by the Walkthrough, so a step inside a Function has another name in the code. The slanted sheet isn't a step: it is an `Input`, or what comes out.

## Notes
`text` is the own text of the whole body without gaps, for D-121's last rule. `uses` may be empty for all steps until IDX-0006 and IDX-0007 fill it. A `Call` has its place, line and column, since `clone` can be on a line twice, its name by D-119, and its chain up to and with the call as own text, which D-121 matches left-out calls by. The steps are a tree, and 32 levels are few enough to let go of it on a usual stack; the test does that. This is not stored, so it needs no form for the cache (D-120). The Glossary's Symbol says what a step inside a Function is; add Way.

## Out of scope
Reading any language (IDX-0004, IDX-0005). Comparing two Commits (CORE-0011).
