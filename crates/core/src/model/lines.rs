use std::iter::Sum;

use serde::{Deserialize, Serialize};

use super::ModelError;

/// The number of a line in a File, counted from 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "u32", into = "u32")]
pub struct LineNumber(u32);

impl LineNumber {
    /// Refuses line 0.
    pub fn new(line: u32) -> Result<Self, ModelError> {
        line.try_into()
    }

    /// The number itself.
    pub fn get(self) -> u32 {
        self.0
    }
}

impl TryFrom<u32> for LineNumber {
    type Error = ModelError;

    fn try_from(line: u32) -> Result<Self, ModelError> {
        match line {
            0 => Err(ModelError::LineZero),
            _ => Ok(Self(line)),
        }
    }
}

impl From<LineNumber> for u32 {
    fn from(line: LineNumber) -> Self {
        line.0
    }
}

/// How many lines.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub struct LineCount(u64);

impl LineCount {
    /// No lines.
    pub const ZERO: Self = Self(0);

    /// Any number is a count.
    pub const fn new(lines: u64) -> Self {
        Self(lines)
    }

    /// The number itself.
    pub fn get(self) -> u64 {
        self.0
    }
}

impl Sum for LineCount {
    fn sum<I: Iterator<Item = Self>>(counts: I) -> Self {
        counts.fold(Self::ZERO, |sum, count| Self(sum.0.saturating_add(count.0)))
    }
}

/// A run of lines in a File, both ends included. It is never empty.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "RawLineRange")]
pub struct LineRange {
    first: LineNumber,
    last: LineNumber,
}

impl LineRange {
    /// Refuses line 0 and an end before the start.
    pub fn new(first: u32, last: u32) -> Result<Self, ModelError> {
        RawLineRange { first, last }.try_into()
    }

    /// The line it starts with.
    pub fn first(self) -> LineNumber {
        self.first
    }

    /// The line it ends with.
    pub fn last(self) -> LineNumber {
        self.last
    }

    /// How many lines it holds, at least one.
    pub fn count(self) -> LineCount {
        LineCount(u64::from(self.last.0 - self.first.0) + 1)
    }

    /// Whether the line is one of its own.
    pub fn contains(self, line: LineNumber) -> bool {
        self.first <= line && line <= self.last
    }

    /// Whether the two share a line.
    pub fn overlaps(self, other: Self) -> bool {
        self.first <= other.last && other.first <= self.last
    }
}

#[derive(Deserialize)]
struct RawLineRange {
    first: u32,
    last: u32,
}

impl TryFrom<RawLineRange> for LineRange {
    type Error = ModelError;

    fn try_from(RawLineRange { first, last }: RawLineRange) -> Result<Self, ModelError> {
        if first > last {
            return Err(ModelError::RangeBackwards { first, last });
        }
        Ok(Self {
            first: first.try_into()?,
            last: last.try_into()?,
        })
    }
}
