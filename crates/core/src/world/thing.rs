use super::Place;
use crate::map::BlockId;
use crate::model::GroupKind;

/// The whole System, ready to be drawn: nothing is left for the window to work out (D-11).
#[derive(Debug, Clone, PartialEq)]
pub struct World {
    /// What stands on the System's floor, in the order of D-124.
    pub groups: Vec<Group>,
}

/// What everything that stands on a floor has, whatever it is.
#[derive(Debug, Clone, PartialEq)]
pub struct Thing {
    /// What names it in this World and in any other.
    pub id: BlockId,
    /// Where it stands on the floor of what it is in.
    pub place: Place,
    /// Which of the two Commits has it. Its place is the same whichever is shown.
    pub presence: Presence,
}

/// Which Commit of a Pull request has a thing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Presence {
    /// The base and the head.
    InBoth,
    /// The base and not the head.
    OnlyBase,
    /// The head and not the base.
    OnlyHead,
}

impl Presence {
    /// For something that at least one of the two has.
    pub(super) fn of(in_base: bool, in_head: bool) -> Self {
        match (in_base, in_head) {
            (_, false) => Self::OnlyBase,
            (false, true) => Self::OnlyHead,
            (true, true) => Self::InBoth,
        }
    }
}

/// An Application, a Library, the shared packages, the root, or one Package alone.
#[derive(Debug, Clone, PartialEq)]
pub struct Group {
    /// Its id, its place on the System's floor and which Commit has it.
    pub thing: Thing,
    /// What it is.
    pub kind: GroupKind,
    /// The name it is shown under. Two groups may be shown alike, but their ids differ.
    pub name: String,
}
