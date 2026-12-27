use std::collections::BTreeSet;

use super::{Place, Rectangle};
use crate::change::kinds::KindRules;
use crate::map::BlockId;
use crate::model::{Diff, GroupKind, Kind, PackageRoot, QualifiedName, RepoPath, Snapshot};
use crate::steps::{StepNumber, Steps};

/// What a World is made from: one open Pull request.
#[derive(Clone, Copy)]
pub struct Opened<'a> {
    /// The Snapshot of the Commit it starts from.
    pub base: &'a Snapshot,
    /// The Snapshot of the Commit it ends with.
    pub head: &'a Snapshot,
    /// What differs between the two.
    pub diff: &'a Diff,
    /// The Steps of that Diff.
    pub steps: &'a Steps,
    /// Gives the Kind of every File, by its path in the head, or in the base if only that has it.
    pub rules: &'a KindRules,
}

/// The whole System, ready to be drawn: nothing is left for the window to work out (D-11).
#[derive(Debug, Clone, PartialEq)]
pub struct World {
    /// What the Pull request changed in all of it.
    pub changed: Changed,
    /// Every Step, in Reading order.
    pub steps: Vec<StepNumber>,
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
    /// What the Pull request changed in it, or in anything inside it. A thing that only one Commit
    /// has can have Nothing here: the Functions of a File that is no longer text are gone from
    /// the head, and nobody can say what happened to them (D-140).
    pub changed: Changed,
    /// The Steps that hold those changes, in Reading order. None if nothing changed.
    pub steps: Vec<StepNumber>,
}

/// What a Pull request changed in a thing. The one that says more is the greater.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Changed {
    /// Nothing in it changed.
    Nothing,
    /// Something did, but no code: a doc comment, a test, the paper trail, a path, or a File that
    /// isn't text.
    NotCode,
    /// Code in it changed (D-140).
    Code,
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
    /// Its id, its place on the System's floor, which Commit has it and what changed in it.
    pub thing: Thing,
    /// What it is.
    pub kind: GroupKind,
    /// The name it is shown under. Two groups may be shown alike, but their ids differ.
    pub name: String,
    /// The Files in it that are not drawn.
    pub left_out: LeftOut,
    /// The ground of each of its Packages, by their folder. None if it has only one.
    pub areas: Vec<Area>,
    /// The Files that are drawn, by the folder of their Package and then by path.
    pub files: Vec<File>,
}

/// How many Files of a group are not drawn, because nothing in them changed. Each counts once.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct LeftOut {
    /// Files of tests, and others in which every Function is a test.
    pub tests: usize,
    /// Any others without a Function.
    pub without_functions: usize,
}

/// The ground on which the Files of one Package of a group stand.
#[derive(Debug, Clone, PartialEq)]
pub struct Area {
    /// The Package's folder.
    pub package: PackageRoot,
    /// Its name in its manifest.
    pub name: String,
    /// Where it lies on the floor of the group.
    pub rectangle: Rectangle,
}

/// A File on the floor of its group.
#[derive(Debug, Clone, PartialEq)]
pub struct File {
    /// Its id, its place, which Commit has it and what changed in it.
    pub thing: Thing,
    /// Its path in the head, or in the base if only that has it.
    pub path: RepoPath,
    /// What it is for.
    pub kind: Kind,
    /// How many of its Functions are not drawn: tests that didn't change.
    pub tests_left_out: usize,
    /// The Functions that are drawn, in the order of the code. One that only the base has comes
    /// behind the one that it stood behind there.
    pub functions: Vec<Function>,
}

/// A Function on the floor of its File.
#[derive(Debug, Clone, PartialEq)]
pub struct Function {
    /// Its id, its place, which Commit has it and what changed in it.
    pub thing: Thing,
    /// Its name in its File.
    pub name: QualifiedName,
    /// Whether it is a test, as every Function in a File of tests is (D-68).
    pub is_test: bool,
}

/// What changed in things together, and the Steps that hold it.
pub(super) fn together<'a>(things: impl Iterator<Item = &'a Thing>) -> (Changed, Vec<StepNumber>) {
    let (mut changed, mut steps) = (Changed::Nothing, BTreeSet::new());
    for thing in things {
        changed = changed.max(thing.changed);
        steps.extend(&thing.steps);
    }
    (changed, steps.into_iter().collect())
}
