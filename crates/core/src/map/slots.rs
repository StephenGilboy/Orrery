use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use super::{BlockId, MapError};

/// The number of a place on the grid, counted from 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Slot(u32);

impl Slot {
    /// Any number is a slot.
    pub const fn new(number: u32) -> Self {
        Self(number)
    }

    /// The number itself.
    pub fn get(self) -> u32 {
        self.0
    }
}

impl fmt::Display for Slot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// One line of a slot table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlotEntry {
    /// What the child belongs to. None is no parent, which is not the root Package.
    pub parent: Option<BlockId>,
    /// What keeps the slot. In slice 1a it is always a Package, with no parent. On the zoom's map
    /// it is a group of Packages, under the System (D-137).
    pub child: BlockId,
    /// Its slot among the children of this parent.
    pub slot: Slot,
}

/// Which slot each child keeps under its parent (D-61). It holds every Package and every
/// group ever drawn, so a slot is never given to another when what had it is gone.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SlotTable(BTreeMap<(Option<BlockId>, BlockId), Slot>);

impl SlotTable {
    /// Refuses a child twice, and a slot twice, under one parent.
    pub fn new(entries: Vec<SlotEntry>) -> Result<Self, MapError> {
        let mut table = BTreeMap::new();
        let mut taken = BTreeSet::new();
        for SlotEntry {
            parent,
            child,
            slot,
        } in entries
        {
            if !taken.insert((parent.clone(), slot)) {
                return Err(MapError::SlotTwice(slot));
            }
            if table.insert((parent, child.clone()), slot).is_some() {
                return Err(MapError::ChildTwice(child));
            }
        }
        Ok(Self(table))
    }

    /// Every slot that is given, to be stored.
    pub fn entries(&self) -> impl Iterator<Item = SlotEntry> {
        self.0.iter().map(|((parent, child), slot)| SlotEntry {
            parent: parent.clone(),
            child: child.clone(),
            slot: *slot,
        })
    }

    /// The slot of a child under this parent.
    pub fn slot(&self, parent: Option<&BlockId>, child: &BlockId) -> Option<Slot> {
        self.0.get(&(parent.cloned(), child.clone())).copied()
    }

    /// This table, in which every one of these children has a slot. One that had none takes the
    /// lowest free one, in the order of their ids.
    pub fn with(
        &self,
        parent: Option<BlockId>,
        children: impl IntoIterator<Item = BlockId>,
    ) -> Self {
        let siblings = self.0.iter().filter(|((of, _), _)| *of == parent);
        let taken: BTreeSet<Slot> = siblings.map(|(_, slot)| *slot).collect();
        let free = (0..=u32::MAX)
            .map(Slot)
            .filter(|slot| !taken.contains(slot));
        let new: BTreeSet<(Option<BlockId>, BlockId)> = children
            .into_iter()
            .map(|child| (parent.clone(), child))
            .filter(|key| !self.0.contains_key(key))
            .collect();
        let mut table = self.0.clone();
        table.extend(new.into_iter().zip(free));
        Self(table)
    }
}
