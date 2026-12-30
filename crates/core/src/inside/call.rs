use super::{Called, CodeText};
use crate::model::LineNumber;

/// How many bytes of its line stand before something.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Column(u32);

impl Column {
    /// Any number can be one.
    pub const fn new(bytes: u32) -> Self {
        Self(bytes)
    }

    /// The number itself.
    pub fn get(self) -> u32 {
        self.0
    }
}

/// Where a call stands in its File.
///
/// It is where the call's own name starts, since in `a.b().c()` both calls start at `a`. For a
/// call of something that isn't a name, such as the second of `f()()`, it is where what it is
/// given starts, or its `new` if it has no brackets (D-125).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Place {
    /// The line.
    pub line: LineNumber,
    /// Where in the line.
    pub column: Column,
}

/// One call in the body of a Function.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call {
    /// Where it stands.
    pub place: Place,
    /// Its name by D-119, such as `clone` or `std::iter::once`. A call of something that isn't a
    /// name goes by what is called, as written, if there is no call and no closure in that, and
    /// by `()` otherwise (D-125).
    pub name: CodeText,
    /// The own text of its chain up to and with the call. Give a [`CodeText::part`] of what it
    /// stands in: with a text of its own for each call, a long chain takes all memory.
    pub text: CodeText,
    /// Where its code is (D-213). Its step says the same, or that nobody knows.
    pub called: Called,
}
