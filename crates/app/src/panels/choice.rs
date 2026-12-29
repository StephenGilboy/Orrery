//! What is folded of the current Step: which of its changes and which of its Files (D-130). Only
//! the window holds it, and it changes nothing but what you look at.

use std::collections::BTreeSet;
use std::ops::Range;

use service::api::{ChangedPart, PullRequestState, changes_in};
use service::map::{BlockId, Kind};

use super::words::Named;
use crate::look::pictures::Picture;

/// The changes of one Step in their Files, and what of them is folded.
pub(super) struct Choice {
    /// In the order of the diff.
    changes: Vec<BlockId>,
    /// What each of them is called.
    names: Vec<Named>,
    files: Vec<File>,
    /// That of the Files.
    kind: Kind,
    /// The changes that are folded by themselves, also those in a folded File. None is the only
    /// one of a File that [`File::is_one`].
    folded_alone: BTreeSet<BlockId>,
    /// Always some of the Files with a change.
    folded_files: BTreeSet<BlockId>,
    /// The changes that count as folded: by themselves, or because their File is.
    folded: BTreeSet<BlockId>,
}

/// A File of the Step.
struct File {
    id: BlockId,
    /// It is called by its path.
    named: Named,
    /// Its changes among all of the Step.
    changes: Range<usize>,
    /// Whether it has no change but its lines outside every function. Then the two fold as one.
    is_one: bool,
}

/// What an arrow stands before. The lines outside every function have the id of their File, so
/// that alone doesn't say which of the two is meant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Part {
    File(BlockId),
    Change(BlockId),
}

impl Part {
    pub(super) fn id(&self) -> &BlockId {
        match self {
            Self::File(id) | Self::Change(id) => id,
        }
    }
}

impl Choice {
    /// Everything in the Step that the Marker is on, all of it open.
    pub(super) fn all_of(state: &PullRequestState) -> Self {
        let marker = state.walkthrough.marker();
        let mut steps = state.opened.steps.as_slice().iter();
        let step = steps.find(|step| step.number() == marker);
        let kind = step.map_or(Kind::Code, |step| step.key().kind());
        let mut its = Self {
            changes: Vec::new(),
            names: Vec::new(),
            files: Vec::new(),
            kind,
            folded_alone: BTreeSet::new(),
            folded_files: BTreeSet::new(),
            folded: BTreeSet::new(),
        };
        for file in step.map_or(&[][..], |step| step.files()) {
            let changes = changes_in(file);
            let path = file.change().path();
            let picture = Picture::of_file(kind, file.change().status());
            let names = (0..changes.len()).map(|at| Named::change(path, picture, &changes, at));
            its.names.extend(names);
            let start = its.changes.len();
            its.files.push(File {
                id: BlockId::file(path),
                named: Named::file(path, picture),
                changes: start..start + changes.len(),
                is_one: is_one(changes.iter().map(|change| &change.part)),
            });
            its.changes
                .extend(changes.into_iter().map(|change| change.id));
        }
        its
    }

    /// Whether there is more than one change, so that you can go from one to the next.
    pub(super) fn is_there(&self) -> bool {
        self.changes.len() > 1
    }

    /// The Kind that all Files of the Step have.
    pub(super) fn kind(&self) -> Kind {
        self.kind
    }

    /// The changes that count as folded.
    pub(super) fn folded(&self) -> &BTreeSet<BlockId> {
        &self.folded
    }

    pub(super) fn folded_files(&self) -> &BTreeSet<BlockId> {
        &self.folded_files
    }

    pub(super) fn count(&self) -> usize {
        self.changes.len()
    }

    /// Folds this, or opens it again, and leaves all else as it is. A File that is opened has the
    /// same changes folded as before. Gives whether it did: nothing happens if it isn't of the
    /// Step, or is a File without a change.
    pub(super) fn switch(&mut self, part: &Part) -> bool {
        let is_folded = match part {
            Part::File(id) => {
                let mut files = self.files.iter();
                if !files.any(|file| file.id == *id && !file.changes.is_empty()) {
                    return false;
                }
                self.folded_files.contains(id)
            }
            Part::Change(id) => {
                let Some(file) = self.file_of(id) else {
                    return false;
                };
                if file.is_one {
                    self.folded_files.contains(&file.id)
                } else {
                    self.folded_alone.contains(id)
                }
            }
        };
        self.set(part, !is_folded);
        self.count_folded();
        true
    }

    /// The same for a change on the map, where one in a folded File is folded too. It is opened
    /// with its File.
    pub(super) fn switch_with_its_file(&mut self, id: &BlockId) -> bool {
        if self.file_of(id).is_none() {
            return false;
        }
        if self.folded.contains(id) {
            self.open(id);
        } else {
            self.set(&Part::Change(id.clone()), true);
        }
        self.count_folded();
        true
    }

    /// Opens what this Block of the map stands for, and gives whether it was folded. A Function is
    /// opened with its File. The id of a File can also be that of its lines outside every
    /// function, but on the map it is the File, and its changes stay as they are.
    pub(super) fn open_from_the_map(&mut self, id: &BlockId) -> bool {
        let mut files = self.files.iter();
        let is_folded = if files.any(|file| file.id == *id) {
            self.folded_files.remove(id)
        } else {
            let is_folded = self.folded.contains(id);
            self.open(id);
            is_folded
        };
        self.count_folded();
        is_folded
    }

    /// Opens this File and these changes of it, and folds nothing. Gives whether any was folded.
    pub(super) fn open_all(&mut self, file: &BlockId, changes: &BTreeSet<BlockId>) -> bool {
        let is_folded = self.folded_files.contains(file) || !self.folded_alone.is_disjoint(changes);
        self.folded_files.remove(file);
        for id in changes {
            self.open(id);
        }
        self.count_folded();
        is_folded
    }

    /// Folds every change, also in a folded File. A File stays as it is, unless it and its only
    /// change are one.
    pub(super) fn fold_all(&mut self) {
        for file in &self.files {
            if file.is_one {
                self.folded_files.insert(file.id.clone());
            } else {
                let its = self.changes.get(file.changes.clone()).unwrap_or_default();
                self.folded_alone.extend(its.iter().cloned());
            }
        }
        self.count_folded();
    }

    /// Opens every change and every File.
    pub(super) fn unfold_all(&mut self) {
        self.folded_alone.clear();
        self.folded_files.clear();
        self.count_folded();
    }

    /// Opens this change and its File, and folds every other change of the Step.
    pub(super) fn open_only(&mut self, id: &BlockId) {
        self.fold_all();
        self.open(id);
        self.count_folded();
    }

    /// The change after the only one that is open, or the first if another number of them is.
    pub(super) fn next(&self) -> Option<&BlockId> {
        match self.only_one() {
            Some(at) => self.changes.get(at + 1),
            None => self.changes.first(),
        }
    }

    /// The change before the only one that is open, or the last if another number of them is.
    pub(super) fn previous(&self) -> Option<&BlockId> {
        match self.only_one() {
            Some(at) => self.changes.get(at.checked_sub(1)?),
            None => self.changes.last(),
        }
    }

    /// What the only change that is open is called. None if another number of them is.
    pub(super) fn only_name(&self) -> Option<&Named> {
        self.names.get(self.only_one()?)
    }

    /// What this Function or File of the Step is called: a File by its path, which its lines
    /// outside any function are not. None if the Step doesn't have it.
    pub(super) fn name_of(&self, block: &BlockId) -> Option<&Named> {
        let mut files = self.files.iter();
        if let Some(file) = files.find(|file| file.id == *block) {
            return Some(&file.named);
        }
        let at = self.changes.iter().position(|id| id == block)?;
        self.names.get(at)
    }

    fn only_one(&self) -> Option<usize> {
        let mut changes = self.changes.iter();
        let first = changes.position(|change| !self.folded.contains(change));
        first.filter(|_| self.folded.len() + 1 == self.changes.len())
    }

    /// The File with this change.
    fn file_of(&self, change: &BlockId) -> Option<&File> {
        let at = self.changes.iter().position(|id| id == change)?;
        self.files.iter().find(|file| file.changes.contains(&at))
    }

    /// Folds this by itself, or opens it.
    fn set(&mut self, part: &Part, is_folded: bool) {
        let (folded, id) = match part {
            Part::File(id) => (&mut self.folded_files, id.clone()),
            Part::Change(id) => match self.file_of(id).filter(|file| file.is_one) {
                Some(file) => {
                    let id = file.id.clone();
                    (&mut self.folded_files, id)
                }
                None => (&mut self.folded_alone, id.clone()),
            },
        };
        if is_folded {
            folded.insert(id);
        } else {
            folded.remove(&id);
        }
    }

    /// Opens a change and its File.
    fn open(&mut self, change: &BlockId) {
        if let Some(file) = self.file_of(change).map(|file| file.id.clone()) {
            self.folded_files.remove(&file);
        }
        self.folded_alone.remove(change);
    }

    /// Works out anew which changes count as folded.
    fn count_folded(&mut self) {
        self.folded = self.folded_alone.clone();
        let files = self.files.iter();
        for file in files.filter(|file| self.folded_files.contains(&file.id)) {
            let its = self.changes.get(file.changes.clone()).unwrap_or_default();
            self.folded.extend(its.iter().cloned());
        }
    }
}

/// Whether a File with these changes has none but its lines outside every function, so that one
/// arrow is enough for both (D-130).
pub(super) fn is_one<'a>(mut changes: impl Iterator<Item = &'a ChangedPart>) -> bool {
    let first = changes.next();
    matches!(first, Some(ChangedPart::Outside { .. })) && changes.next().is_none()
}

#[cfg(test)]
mod tests {
    use service::api::RepoPath;

    use super::*;

    /// How many changes each File has. The last has only lines outside every function.
    const FILES: [usize; 4] = [2, 0, 1, 1];
    const ALONE: usize = 3;

    fn file(at: usize) -> BlockId {
        BlockId::file(&RepoPath::new(&format!("{at}")).unwrap())
    }

    /// The ids of the changes. Those lines have the id of their File.
    fn changes() -> [BlockId; 4] {
        let function = |at: usize| BlockId::file(&RepoPath::new(&format!("f{at}")).unwrap());
        [function(0), function(1), function(2), file(ALONE)]
    }

    fn named(name: String) -> Named {
        Named {
            picture: Picture::Block { is_gone: false },
            name,
            said: String::new(),
        }
    }

    fn choice() -> Choice {
        let mut start = 0;
        let files = FILES.iter().enumerate().map(|(at, count)| {
            let changes = start..start + count;
            start = changes.end;
            File {
                id: file(at),
                named: named(format!("path {at}")),
                changes,
                is_one: at == ALONE,
            }
        });
        Choice {
            files: files.collect(),
            changes: changes().to_vec(),
            names: (0..4).map(|at| named(format!("change {at}"))).collect(),
            kind: Kind::Code,
            folded_alone: BTreeSet::new(),
            folded_files: BTreeSet::new(),
            folded: BTreeSet::new(),
        }
    }

    /// The File of each change.
    const OF: [usize; 4] = [0, 0, 2, ALONE];

    /// One with these changes and these Files folded, by the digits of the numbers. For the lines
    /// of the last File that is the same.
    fn with(alone: u32, files: u32) -> Choice {
        let mut its = choice();
        for (at, change) in changes().into_iter().enumerate() {
            if at != ALONE && alone >> at & 1 == 1 {
                assert!(its.switch(&Part::Change(change)));
            }
        }
        for at in [0, 2, ALONE] {
            if files >> at & 1 == 1 {
                assert!(its.switch(&Part::File(file(at))));
            }
        }
        its
    }

    /// Whether each change counts as folded, and whether each File is.
    fn state(its: &Choice) -> ([bool; 4], [bool; 4]) {
        let changes = changes().map(|change| its.folded().contains(&change));
        let files = [0, 1, 2, 3].map(|at| its.folded_files().contains(&file(at)));
        assert_eq!(its.folded().len(), changes.iter().filter(|is| **is).count());
        (changes, files)
    }

    fn each_state() -> impl Iterator<Item = (u32, u32)> {
        let all = (0..8).flat_map(|alone| (0..16).map(move |files| (alone, files)));
        all.filter(|(_, files)| files & 2 == 0)
    }

    #[test]
    fn a_change_is_folded_by_itself_or_with_its_file_and_each_is_remembered() {
        for (alone, files) in each_state() {
            let mut its = with(alone, files);
            let is_file = |at: usize| files >> at & 1 == 1;
            let is_alone = |at: usize| at != ALONE && alone >> at & 1 == 1;
            let expected = [0, 1, 2, 3].map(|at| is_alone(at) || is_file(OF[at]));
            let expected = (expected, [0, 1, 2, 3].map(is_file));
            assert_eq!(state(&its), expected);
            assert_eq!(its.count(), 4);
            // The same again undoes it.
            for (at, change) in changes().into_iter().enumerate() {
                for part in [Part::Change(change), Part::File(file(OF[at]))] {
                    assert!(its.switch(&part));
                    assert!(its.switch(&part));
                    assert_eq!(state(&its), expected, "{part:?}");
                }
            }
            // A File that has no change, and what isn't of the Step.
            let nothing = [Part::File(file(1)), Part::File(file(9))];
            for part in nothing.into_iter().chain([Part::Change(file(9))]) {
                assert!(!its.switch(&part), "{part:?}");
            }
            assert_eq!(state(&its), expected);
        }
    }

    #[test]
    fn on_the_map_one_that_counts_as_folded_is_opened_with_its_file() {
        for (alone, files) in each_state() {
            for (at, change) in changes().into_iter().enumerate() {
                let mut its = with(alone, files);
                let before = state(&its);
                assert!(its.switch_with_its_file(&change));
                let after = state(&its);
                assert_eq!(after.0[at], !before.0[at]);
                if before.0[at] {
                    assert!(!after.1[OF[at]]);
                } else if at == ALONE {
                    assert!(after.1[ALONE]);
                } else {
                    assert_eq!(after.1, before.1);
                }
                // The other of the same File shows whether it was folded by itself.
                let others = (0..4).filter(|other| OF[*other] != OF[at]);
                for other in others {
                    assert_eq!(after.0[other], before.0[other]);
                }
                if at == 0 {
                    assert_eq!(after.0[1], alone >> 1 & 1 == 1);
                }
            }
            let mut its = with(alone, files);
            assert!(!its.switch_with_its_file(&file(9)));
            assert!(!its.switch_with_its_file(&file(0)), "a File is no change");
        }
    }

    #[test]
    fn a_click_on_the_map_opens_and_never_folds() {
        for (alone, files) in each_state() {
            for (at, change) in changes().into_iter().enumerate() {
                let mut its = with(alone, files);
                let before = state(&its);
                assert_eq!(its.open_from_the_map(&change), before.0[at]);
                // By itself each other change is as it was.
                let mut expected = with(alone, files);
                if before.0[at] {
                    assert!(expected.switch_with_its_file(&change));
                }
                assert_eq!(state(&its), state(&expected));
                assert!(!its.folded().contains(&change));
                assert!(!its.open_from_the_map(&change), "it is open");
            }
            for at in 0..FILES.len() {
                let mut its = with(alone, files);
                let is_folded = files >> at & 1 == 1;
                assert_eq!(its.open_from_the_map(&file(at)), is_folded);
                assert_eq!(state(&its), state(&with(alone, files & !(1 << at))));
            }
            let mut its = with(alone, files);
            assert!(!its.open_from_the_map(&file(9)));
            assert_eq!(state(&its), state(&with(alone, files)));
        }
    }

    #[test]
    fn all_can_be_folded_and_opened_and_one_can_be_open_alone() {
        for (alone, files) in each_state() {
            let mut its = with(alone, files);
            its.fold_all();
            let is_file = |at: usize| files >> at & 1 == 1 || at == ALONE;
            assert_eq!(state(&its), ([true; 4], [0, 1, 2, 3].map(is_file)));
            its.unfold_all();
            assert_eq!(state(&its), ([false; 4], [false; 4]));
            for (at, change) in changes().into_iter().enumerate() {
                let mut its = with(alone, files);
                its.open_only(&change);
                let (folded, folded_files) = state(&its);
                assert_eq!(folded, [0, 1, 2, 3].map(|other| other != at));
                let expected = [0, 1, 2, 3].map(|other| other != OF[at] && is_file(other));
                assert_eq!(folded_files, expected);
                assert_eq!(its.only_name().unwrap().name, format!("change {at}"));
            }
        }
    }

    #[test]
    fn next_and_previous_go_on_from_the_only_open_one_and_start_over_from_any_other_number() {
        for (alone, files) in each_state() {
            let its = with(alone, files);
            let (folded, _) = state(&its);
            let is_one = folded.iter().filter(|is| !**is).count() == 1;
            let at = folded.iter().position(|is| !is).filter(|_| is_one);
            let ids = changes();
            let next = at.map_or(Some(0), |at| Some(at + 1).filter(|at| *at < 4));
            assert_eq!(its.next(), next.map(|at| &ids[at]));
            let previous = at.map_or(Some(3), |at| at.checked_sub(1));
            assert_eq!(its.previous(), previous.map(|at| &ids[at]));
            let name = its.only_name().map(|named| named.name.clone());
            assert_eq!(name, at.map(|at| format!("change {at}")));
        }
    }

    /// Lines outside every function have the id of their File, which is called by its path.
    #[test]
    fn a_file_is_called_by_its_path_and_a_change_by_its_name() {
        let its = choice();
        let name = |id: &BlockId| its.name_of(id).map(|named| named.name.clone());
        assert_eq!(name(&file(ALONE)).unwrap(), "path 3");
        assert_eq!(name(&changes()[1]).unwrap(), "change 1");
        assert_eq!(name(&file(9)), None);
    }

    #[test]
    fn a_step_without_a_change_has_nothing_to_go_to() {
        let mut its = choice();
        its.changes.clear();
        its.names.clear();
        its.files.clear();
        assert_eq!((its.next(), its.previous()), (None, None));
        assert!(!its.is_there() && its.only_name().is_none());
    }
}
