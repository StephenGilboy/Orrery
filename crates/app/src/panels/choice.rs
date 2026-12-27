//! Which changes of the current Step are shown (D-73). Only the window holds it, and it changes
//! nothing but what you look at.

use std::collections::BTreeSet;

use service::api::{PullRequestState, changes_in};
use service::map::{BlockId, Kind};

use super::words::Named;
use crate::look::pictures::Picture;

/// The changes of one Step, and which of them are hidden.
pub(super) struct Choice {
    /// In the order of the diff.
    changes: Vec<BlockId>,
    /// What each of them is called.
    names: Vec<Named>,
    /// The Files of the Step, each called by its path.
    files: Vec<(BlockId, Named)>,
    /// That of the Files.
    kind: Kind,
    /// Always some of the changes.
    hidden: BTreeSet<BlockId>,
}

impl Choice {
    /// Everything in the Step that the Marker is on.
    pub(super) fn all_of(state: &PullRequestState) -> Self {
        let marker = state.walkthrough.marker();
        let mut steps = state.opened.steps.as_slice().iter();
        let step = steps.find(|step| step.number() == marker);
        let files = step.map_or(&[][..], |step| step.files());
        let kind = step.map_or(Kind::Code, |step| step.key().kind());
        let named = files.iter().flat_map(|file| {
            let changes = changes_in(file);
            let path = file.change().path();
            let picture = Picture::of_file(kind, file.change().status());
            let names = 0..changes.len();
            let names = names.map(|at| Named::change(path, picture, &changes, at));
            let names: Vec<_> = names.collect();
            changes.into_iter().map(|change| change.id).zip(names)
        });
        let (changes, names) = named.unzip();
        let files = files.iter().map(|file| {
            let path = file.change().path();
            let picture = Picture::of_file(kind, file.change().status());
            (BlockId::file(path), Named::file(path, picture))
        });
        Self {
            changes,
            names,
            files: files.collect(),
            kind,
            hidden: BTreeSet::new(),
        }
    }

    /// Whether there is more than one change, so that one can be hidden.
    pub(super) fn is_there(&self) -> bool {
        self.changes.len() > 1
    }

    /// The Kind that all Files of the Step have.
    pub(super) fn kind(&self) -> Kind {
        self.kind
    }

    pub(super) fn hidden(&self) -> &BTreeSet<BlockId> {
        &self.hidden
    }

    pub(super) fn count(&self) -> usize {
        self.changes.len()
    }

    pub(super) fn shown(&self) -> usize {
        self.changes.len() - self.hidden.len()
    }

    /// Hides this change, or shows it again, and gives whether it did. Nothing happens if it is
    /// none of the Step.
    pub(super) fn switch(&mut self, id: &BlockId) -> bool {
        if !self.is_there() || !self.changes.contains(id) {
            return false;
        }
        if !self.hidden.remove(id) {
            self.hidden.insert(id.clone());
        }
        true
    }

    pub(super) fn show_all(&mut self) {
        self.hidden.clear();
    }

    /// Hides all but this change of the Step.
    pub(super) fn show_only(&mut self, id: &BlockId) {
        let others = self.changes.iter().filter(|change| *change != id);
        self.hidden = others.cloned().collect();
    }

    /// The change after the only one that is shown, or the first if another number of them is.
    pub(super) fn next(&self) -> Option<&BlockId> {
        match self.only_one() {
            Some(at) => self.changes.get(at + 1),
            None => self.changes.first(),
        }
    }

    /// The change before the only one that is shown, or the last if another number of them is.
    pub(super) fn previous(&self) -> Option<&BlockId> {
        match self.only_one() {
            Some(at) => self.changes.get(at.checked_sub(1)?),
            None => self.changes.last(),
        }
    }

    /// What the only change that is shown is called. None if another number of them is.
    pub(super) fn only_name(&self) -> Option<&Named> {
        self.names.get(self.only_one()?)
    }

    /// What this Function or File of the Step is called: a File by its path, which its lines
    /// outside any function are not. None if the Step doesn't have it.
    pub(super) fn name_of(&self, block: &BlockId) -> Option<&Named> {
        let mut files = self.files.iter();
        if let Some((_, named)) = files.find(|(id, _)| id == block) {
            return Some(named);
        }
        let at = self.changes.iter().position(|id| id == block)?;
        self.names.get(at)
    }

    fn only_one(&self) -> Option<usize> {
        let mut changes = self.changes.iter();
        let first = changes.position(|change| !self.hidden.contains(change));
        first.filter(|_| self.shown() == 1)
    }
}

#[cfg(test)]
mod tests {
    use service::api::RepoPath;

    use super::*;

    fn id(i: usize) -> BlockId {
        BlockId::file(&RepoPath::new(&format!("{i}")).unwrap())
    }

    /// So many changes, of which the digits of this number say whether each is shown.
    fn choice(count: usize, shown: u32) -> Choice {
        let hidden = (0..count).filter(|i| shown >> i & 1 == 0);
        Choice {
            changes: (0..count).map(id).collect(),
            names: (0..count)
                .map(|i| Named {
                    picture: Picture::Block { is_gone: false },
                    name: format!("{i}"),
                    said: String::new(),
                })
                .collect(),
            files: vec![],
            kind: Kind::Code,
            hidden: hidden.map(id).collect(),
        }
    }

    /// Which are shown after going to this one.
    fn after(choice: &mut Choice, to: Option<BlockId>) -> Vec<usize> {
        if let Some(to) = to {
            choice.show_only(&to);
        }
        (0..choice.count())
            .filter(|i| !choice.hidden().contains(&id(*i)))
            .collect()
    }

    #[test]
    fn next_and_previous_go_on_from_a_single_one_and_start_over_from_any_other_number() {
        for shown in 0_u32..256 {
            let mut its = choice(8, shown);
            let at = (shown.count_ones() == 1).then(|| shown.trailing_zeros() as usize);
            let to = its.next().cloned();
            assert_eq!(
                after(&mut its, to),
                [at.map_or(0, |at| (at + 1).min(7))],
                "{shown:b}"
            );
            let name = its.only_name().map(|its| its.name.clone());
            assert_eq!(
                name,
                Some(format!("{}", at.map_or(0, |at| (at + 1).min(7))))
            );
            let mut its = choice(8, shown);
            assert_eq!(its.only_name().is_some(), at.is_some());
            let to = its.previous().cloned();
            let expected = at.map_or(7, |at| at.saturating_sub(1));
            assert_eq!(after(&mut its, to), [expected], "{shown:b}");
        }
        assert_eq!(choice(8, 1 << 7).next(), None);
        assert_eq!(choice(8, 1).previous(), None);
    }

    #[test]
    fn a_change_is_hidden_and_shown_again_and_another_one_than_those_of_the_step_is_not() {
        let mut its = choice(3, 0b111);
        assert!(its.switch(&id(1)));
        assert_eq!((its.shown(), its.count()), (2, 3));
        assert!(its.hidden().contains(&id(1)));
        assert!(!its.switch(&id(3)));
        assert_eq!(its.shown(), 2);
        assert!(its.switch(&id(1)));
        assert_eq!(its.shown(), 3);
        assert!(its.switch(&id(0)));
        assert!(its.switch(&id(2)));
        its.show_all();
        assert_eq!(its.shown(), 3);
    }

    #[test]
    fn with_fewer_than_two_changes_none_can_be_hidden() {
        for count in [0, 1] {
            let mut its = choice(count, 0b11);
            assert!(!its.switch(&id(0)));
            assert_eq!((its.is_there(), its.shown()), (false, count));
        }
        assert!(choice(2, 0b11).is_there());
    }
}
