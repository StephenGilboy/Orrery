use std::fmt;
use std::num::NonZeroU32;

/// The number of a step inside a Function, counted from 1 through all its levels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct InnerNumber(NonZeroU32);

/// The number of a parameter, counted from 1 in the order of the code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct InputNumber(NonZeroU32);

/// The number of a step in the list of two Commits, counted from 1 through all its levels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ListedStep(NonZeroU32);

/// The number of a parameter in the list of two Commits, counted from 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ListedInput(NonZeroU32);

impl ListedStep {
    /// That of the first step.
    pub(super) const FIRST: Self = Self(NonZeroU32::MIN);

    /// That of the step behind it.
    pub(super) fn next(self) -> Self {
        Self(self.0.saturating_add(1))
    }
}

macro_rules! counted_from_one {
    ($($number:ident)*) => {$(
        impl $number {
            /// None for 0.
            pub fn new(number: u32) -> Option<Self> {
                NonZeroU32::new(number).map(Self)
            }

            /// The number itself.
            pub fn get(self) -> u32 {
                self.0.get()
            }
        }

        impl fmt::Display for $number {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.fmt(f)
            }
        }
    )*};
}

counted_from_one!(InnerNumber InputNumber ListedStep ListedInput);

/// Where a value that a step uses comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Source {
    /// It goes into the Function.
    Input(InputNumber),
    /// A step above gave it, or is the one that this step is inside of.
    Step(InnerNumber),
}

impl fmt::Display for Source {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Input(number) => write!(f, "input {number}"),
            Self::Step(number) => write!(f, "step {number}"),
        }
    }
}
