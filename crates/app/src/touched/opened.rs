//! What is open in the list.

use std::collections::BTreeMap;

use service::steps::StepNumber;
use service::touched::Touched;

use super::rows::{Key, packages};

/// What you opened and closed yourself. Beside that, what the current Step has is open, and nothing
/// else (D-181).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Opened {
    yours: BTreeMap<Key, bool>,
}

impl Opened {
    /// Whether this row is open, which the current Step has or not.
    pub(super) fn is_open(&self, key: &Key, is_of_the_step: bool) -> bool {
        self.yours.get(key).copied().unwrap_or(is_of_the_step)
    }

    /// Opens this row or closes it.
    pub fn set(&mut self, key: Key, is_open: bool) {
        self.yours.insert(key, is_open);
    }

    /// Forgets what you did to these rows.
    pub fn forget<'a>(&mut self, keys: impl IntoIterator<Item = &'a Key>) {
        for key in keys {
            self.yours.remove(key);
        }
    }

    /// Makes room for another Step: its rows open, whatever you did to them before.
    pub fn come_to(&mut self, touched: &Touched, step: StepNumber) {
        for (_, package) in packages(touched) {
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
