use crate::model::Side;

/// What two Commits have of one thing. At least one of them has it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sides<T> {
    /// Only the base has it.
    Base(T),
    /// Only the head has it.
    Head(T),
    /// Both have it.
    Both {
        /// As it is in the base.
        base: T,
        /// As it is in the head.
        head: T,
    },
}

impl<T> Sides<T> {
    /// None if neither has it.
    pub fn of(base: Option<T>, head: Option<T>) -> Option<Self> {
        match (base, head) {
            (Some(base), Some(head)) => Some(Self::Both { base, head }),
            (Some(base), None) => Some(Self::Base(base)),
            (None, Some(head)) => Some(Self::Head(head)),
            (None, None) => None,
        }
    }

    /// What the base has of it.
    pub fn base(&self) -> Option<&T> {
        match self {
            Self::Base(base) | Self::Both { base, .. } => Some(base),
            Self::Head(_) => None,
        }
    }

    /// What the head has of it.
    pub fn head(&self) -> Option<&T> {
        match self {
            Self::Head(head) | Self::Both { head, .. } => Some(head),
            Self::Base(_) => None,
        }
    }

    /// What this Commit has of it.
    pub fn on(&self, side: Side) -> Option<&T> {
        match side {
            Side::Base => self.base(),
            Side::Head => self.head(),
        }
    }

    /// What the base has, or the head if the base has nothing. For what is the same in both.
    pub(super) fn either(&self) -> &T {
        match self {
            Self::Base(one) | Self::Head(one) | Self::Both { base: one, .. } => one,
        }
    }

    /// Something else in place of what each has.
    pub fn map<U>(self, mut other: impl FnMut(T) -> U) -> Sides<U> {
        match self {
            Self::Base(base) => Sides::Base(other(base)),
            Self::Head(head) => Sides::Head(other(head)),
            Self::Both { base, head } => Sides::Both {
                base: other(base),
                head: other(head),
            },
        }
    }

    /// A part of what the base has and one of what the head has, empty for one that has nothing.
    pub(super) fn take<U: Default>(&mut self, part: impl Fn(&mut T) -> U) -> (U, U) {
        match self {
            Self::Base(base) => (part(base), U::default()),
            Self::Head(head) => (U::default(), part(head)),
            Self::Both { base, head } => (part(base), part(head)),
        }
    }
}

/// What a Pull request did to one thing inside a Function.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Change {
    /// Both Commits have it, and it is the same.
    Same,
    /// Both have it, and it is not the same.
    Changed,
    /// It went.
    OnlyBase,
    /// It came.
    OnlyHead,
}

/// What two Commits have of one thing, and what became of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Compared<T> {
    change: Change,
    sides: Sides<T>,
}

impl<T> Compared<T> {
    /// If both have it, `is_same` says whether it has changed.
    pub(super) fn new(sides: Sides<T>, is_same: impl FnOnce(&T, &T) -> bool) -> Self {
        let change = match &sides {
            Sides::Base(_) => Change::OnlyBase,
            Sides::Head(_) => Change::OnlyHead,
            Sides::Both { base, head } if is_same(base, head) => Change::Same,
            Sides::Both { .. } => Change::Changed,
        };
        Self { change, sides }
    }

    /// What became of it.
    pub fn change(&self) -> Change {
        self.change
    }

    /// What each of the two has.
    pub fn sides(&self) -> &Sides<T> {
        &self.sides
    }

    /// What each has, to complete it.
    pub(super) fn sides_mut(&mut self) -> [Option<&mut T>; 2] {
        match &mut self.sides {
            Sides::Base(base) => [Some(base), None],
            Sides::Head(head) => [None, Some(head)],
            Sides::Both { base, head } => [Some(base), Some(head)],
        }
    }

    pub(super) fn map<U>(self, other: impl FnMut(T) -> U) -> Compared<U> {
        Compared {
            change: self.change,
            sides: self.sides.map(other),
        }
    }
}
