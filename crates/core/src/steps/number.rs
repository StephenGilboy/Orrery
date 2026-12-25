use std::fmt;
use std::num::NonZeroU32;

/// The place of a Step in Reading order, counted from 1. It is what you see and type. What is
/// stored is the Step's key (D-49).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StepNumber(NonZeroU32);

impl StepNumber {
    /// The first Step.
    pub const FIRST: Self = Self(NonZeroU32::MIN);

    /// None for 0.
    pub fn new(number: u32) -> Option<Self> {
        NonZeroU32::new(number).map(Self)
    }

    /// The number itself.
    pub fn get(self) -> u32 {
        self.0.get()
    }
}

impl fmt::Display for StepNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}
