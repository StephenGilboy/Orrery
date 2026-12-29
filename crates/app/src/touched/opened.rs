//! What is open in the list.

use std::collections::{BTreeMap, BTreeSet};

use service::steps::StepNumber;
use service::touched::Touched;

use super::rows::{Key, packages};

/// What you opened and closed yourself. Beside that, what the current Step has is open, and until
/// another one comes what was opened to bring a row into view (D-181).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Opened {
    yours: BTreeMap<Key, bool>,
    for_a_row: BTreeSet<Key>,
}

impl Opened {
    /// Whether this row is open, which the current Step has or not.
    pub(super) fn is_open(&self, key: &Key, is_of_the_step: bool) -> bool {
        let yours = self.yours.get(key).copied();
        yours.unwrap_or_else(|| is_of_the_step || self.for_a_row.contains(key))
    }

    /// Opens this row or closes it.
    pub fn set(&mut self, key: Key, is_open: bool) {
        self.yours.insert(key, is_open);
    }

    /// Opens this row to bring one below it into view, which is no opening of yours (D-188).
    pub(super) fn open_for_a_row(&mut self, key: Key) {
        self.yours.remove(&key);
        self.for_a_row.insert(key);
    }

    /// Forgets what you did to these rows.
    pub fn forget<'a>(&mut self, keys: impl IntoIterator<Item = &'a Key>) {
        for key in keys {
            self.yours.remove(key);
            self.for_a_row.remove(key);
        }
    }

    /// Makes room for another Step: its rows open, whatever you did to them before.
    pub fn come_to(&mut self, touched: &Touched, step: StepNumber) {
        self.for_a_row.clear();
        for package in packages(touched) {
            let mut steps = package.steps.iter();
            let Some(files) = steps.find(|files| files.step == step) else {
                continue;
            };
            let around = [Key::package(package), Key::step(package, step)];
            self.forget(&around);
            for file in &files.files {
                self.yours.remove(&Key::File(file.id.clone()));
            }
        }
    }
}
