use std::cmp::Ordering;

use crate::repo::TreeFile;

/// A File that differs, as each Commit lists it.
pub(super) enum Pair {
    /// Only the head has it.
    Added(TreeFile),
    /// Only the base has it.
    Deleted(TreeFile),
    /// Both have it, with other bytes or another mode.
    Both { old: TreeFile, new: TreeFile },
}

/// What differs path by path between two lists that are sorted by path.
pub(super) fn changed(old: Vec<TreeFile>, new: Vec<TreeFile>) -> Vec<Pair> {
    let (mut old, mut new) = (old.into_iter().peekable(), new.into_iter().peekable());
    let mut pairs = Vec::new();
    loop {
        let order = match (old.peek(), new.peek()) {
            (Some(old), Some(new)) => old.path.cmp(&new.path),
            (Some(_), None) => Ordering::Less,
            (None, _) => Ordering::Greater,
        };
        let pair = match order {
            Ordering::Less => old.next().map(Pair::Deleted),
            Ordering::Greater => new.next().map(Pair::Added),
            Ordering::Equal => old
                .next()
                .zip(new.next())
                .map(|(old, new)| Pair::Both { old, new }),
        };
        match pair {
            None => return pairs,
            Some(Pair::Both { old, new }) if old == new => {}
            Some(pair) => pairs.push(pair),
        }
    }
}
