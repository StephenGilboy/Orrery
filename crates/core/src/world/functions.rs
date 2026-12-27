use std::collections::{BTreeMap, BTreeSet};

use super::Presence;
use super::pairs::PairedFile;
use crate::model::{Function, FunctionChange, Kind, QualifiedName};

/// One Function of the two Commits together.
pub(super) struct PairedFunction<'a> {
    /// As it is in the head, or in the base if only that has it.
    pub(super) function: &'a Function,
    pub(super) presence: Presence,
    /// Whether it is a test, as every Function in a File of tests is (D-68).
    pub(super) is_test: bool,
    /// What happened to it, if anything did.
    pub(super) change: Option<&'a FunctionChange>,
}

/// The Functions of a File that are drawn, in their order, and how many tests are not: those that
/// didn't change.
pub(super) fn drawn_functions<'a>(file: &PairedFile<'a>) -> (Vec<PairedFunction<'a>>, usize) {
    let changes = file
        .step
        .iter()
        .flat_map(|(_, file)| file.functions().changes());
    let changes: BTreeMap<_, _> = changes.map(|change| (&change.id().name, change)).collect();
    let paired = in_order(file.functions).into_iter();
    let paired = paired.map(|(function, presence)| PairedFunction {
        function,
        // The bytes of a File that the Diff doesn't have are the same in both Commits. If one of
        // them has none of its Functions, they couldn't be read there (D-75, D-140).
        presence: match (file.step, file.presence) {
            (None, whole) => whole,
            _ => presence,
        },
        is_test: function.is_test || file.kind == Kind::Tests,
        change: changes.get(&function.id.name).copied(),
    });
    let (drawn, left_out): (Vec<_>, Vec<_>) =
        paired.partition(|one| !one.is_test || one.change.is_some());
    (drawn, left_out.len())
}

/// Every Function of a File once, as they stand in the head. One that only the base has comes
/// behind the nearest one before it there that both have, or first if there is none.
fn in_order([base, head]: [&[Function]; 2]) -> Vec<(&Function, Presence)> {
    let in_base: BTreeSet<_> = base.iter().map(|function| &function.id.name).collect();
    let in_head: BTreeSet<_> = head.iter().map(|function| &function.id.name).collect();
    let mut behind: BTreeMap<Option<&QualifiedName>, Vec<_>> = BTreeMap::new();
    let mut nearest = None;
    for function in base {
        if in_head.contains(&function.id.name) {
            nearest = Some(&function.id.name);
        } else {
            let gone = (function, Presence::OnlyBase);
            behind.entry(nearest).or_default().push(gone);
        }
    }

    let mut all = behind.remove(&None).unwrap_or_default();
    for function in head {
        let name = &function.id.name;
        all.push((function, Presence::of(in_base.contains(name), true)));
        all.extend(behind.remove(&Some(name)).unwrap_or_default());
    }
    all
}
