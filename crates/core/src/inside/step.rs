use std::collections::BTreeSet;

use super::{Call, Called, CodeText, InnerNumber, Source};
use crate::model::LineRange;

/// The shape a step is drawn as, which says what it does to the data (D-80, D-119). The slanted
/// sheet is no step: it is an [`Input`](super::Input), or what comes out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Symbol {
    /// Decide.
    Diamond,
    /// Filter: many go in, some come out.
    Funnel,
    /// Do the same to each.
    Hexagon(Each),
    /// Reduce: many go in, one comes out.
    Wedge,
    /// Do something to a value.
    Cube,
}

/// What does the same to each. Both are drawn alike, but only loops are matched by standing alone
/// (D-121).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Each {
    /// A call on a list, such as `map`.
    ListCall,
    /// A loop, such as `for` or `while`.
    Loop,
}

/// Where the code goes on if a step or a way of a decision leaves (D-179, D-184).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Leaves {
    /// Nowhere in this Function: the call ends.
    Call,
    /// Nowhere in the closure or `async` block around it.
    Callback,
    /// With the next round of a loop.
    Round,
    /// Behind a loop.
    Loop,
    /// Behind a `switch`.
    Switch,
    /// Behind a block, or another statement, that has a label.
    Block,
    /// With the `catch` around it.
    Catch,
}

/// One step inside a Function, with the steps inside it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InnerStep {
    /// Its number. A step comes before those inside it, and those before the ones of its ways.
    pub number: InnerNumber,
    /// What it does to the data.
    pub symbol: Symbol,
    /// What it is called (D-119). Never empty.
    pub name: CodeText,
    /// The name or pattern that its value is bound to, if any. Never empty.
    pub bound_to: Option<CodeText>,
    /// Its own text, which two Commits are compared by, with a `…` for each step that stands
    /// before it or inside it. It may be empty, as for a `catch`.
    pub text: CodeText,
    /// The lines from the first token of its own text to the last, with the closures given to it.
    /// So a diamond's are those of its condition, value or pattern, a loop's those of its header,
    /// and a `catch`'s the line of that word. A step that stands before it and starts or ends its
    /// text isn't counted, unless there is nothing else in the text (D-125).
    pub lines: LineRange,
    /// What a `?` in it may leave, if it has one: the call, or only a closure or an `async` block. If
    /// it has both, that is the call (D-179).
    pub may_leave: Option<Leaves>,
    /// The calls that belong to it, in the order in which they run.
    pub calls: Vec<Call>,
    /// Where the code is that a cube calls. None if it calls nothing, and for any other symbol
    /// (D-198). Each of its calls says it for itself, also with others.
    pub called: Option<Called>,
    /// Where the values it uses come from (D-119, D-172).
    pub uses: BTreeSet<Source>,
    /// Those of them that it doesn't name itself: only the closures given to it do (D-180). Empty
    /// for a step without steps in its closures, where nobody asks.
    pub only_in_closures: BTreeSet<Source>,
    /// The ways of a diamond, in the order of the code. Any other step has none.
    pub ways: Vec<Way>,
    /// The steps of the closures given to it. A diamond has those of its condition or value.
    pub inside: Vec<InnerStep>,
}

/// One way that a diamond can go.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Way {
    /// The answer that leads here, such as `yes` or a pattern. Never empty. Two ways of one
    /// diamond can have the same, as two arms under different `#[cfg]` do.
    pub answer: CodeText,
    /// What it leaves, if it ends by leaving, as with `return` or `break`.
    pub leaves: Option<Leaves>,
    /// Its steps, in the order in which they run.
    pub steps: Vec<InnerStep>,
}
