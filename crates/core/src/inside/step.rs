use std::collections::BTreeSet;

use super::{Call, CodeText, InnerNumber, Source};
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
    /// Whether a `?` in it may leave the Function, or for a step inside a closure the closure (D-131,
    /// 19).
    pub may_leave: bool,
    /// The calls that belong to it, in the order in which they run.
    pub calls: Vec<Call>,
    /// Where the values it uses come from (D-119, D-172). Always empty for TypeScript, until its
    /// Indexer says.
    pub uses: BTreeSet<Source>,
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
    /// Whether it ends by leaving, as with `return` or `break`.
    pub leaves: bool,
    /// Its steps, in the order in which they run.
    pub steps: Vec<InnerStep>,
}
