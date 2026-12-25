use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use super::LineMark;
use super::changes::id_of;
use super::order::{Ordered, Place};
use crate::map::BlockId;
use crate::model::FunctionChange;
use crate::steps::ChangedFile;

/// A line that can be shown, with its newline if it has one.
pub(super) struct Marked<'a> {
    pub(super) mark: LineMark,
    pub(super) bytes: &'a [u8],
}

/// Marks each changed line with its change. Of a hidden change the removed lines are left out,
/// and the added ones are context.
pub(super) fn hide<'a, 'f>(
    lines: Vec<Ordered<'a>>,
    file: &'f ChangedFile,
    hidden: &BTreeSet<BlockId>,
) -> Vec<Marked<'a>> {
    let functions = file.functions();
    // The one id that all lines of a change share, by the name of its Function. None if it is
    // hidden.
    let mut ids = BTreeMap::new();
    let mut shown = |function: Option<&'f FunctionChange>| {
        let name = function.map(|function| &function.id().name);
        let id = ids.entry(name).or_insert_with(|| {
            let id = id_of(file, function);
            (!hidden.contains(&id)).then(|| Arc::new(id))
        });
        id.clone()
    };
    let marked = lines.into_iter().filter_map(|Ordered { place, bytes }| {
        let mark = match place {
            Place::Both { old, new } => LineMark::Context {
                old: Some(old),
                new,
            },
            Place::Base(old) => {
                let change = shown(functions.of_removed_line(old))?;
                LineMark::Removed { old, change }
            }
            Place::Head(new) => match shown(functions.of_added_line(new)) {
                Some(change) => LineMark::Added { new, change },
                None => LineMark::Context { old: None, new },
            },
        };
        Some(Marked { mark, bytes })
    });
    marked.collect()
}
