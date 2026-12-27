use std::iter;
use std::ops::Range;
use std::sync::Arc;

use super::hide::Marked;
use crate::map::BlockId;
use crate::model::{FileChange, Side};
use crate::walk::Lines;

/// Where [`Lines`] stand in a diff by change.
pub(super) struct Noted {
    /// Under which change.
    pub(super) change: Arc<BlockId>,
    /// The places of its unchanged lines, as stretches from the top down.
    pub(super) unchanged: Vec<Range<usize>>,
}

/// Where each of these stands (D-153). None for lines that the File doesn't have, all of them, on
/// their side. Takes all lines of the diff, with none hidden.
///
/// It is linear in the lines of the File and the lines noted: to go through the File for each
/// would take too long for many of them.
pub(super) fn place(
    file: &FileChange,
    lines: &[Marked<'_>],
    noted: &[Lines],
) -> Vec<Option<Noted>> {
    // A deleted File has this path too, and no line in the head.
    let path_on = |side| match side {
        Side::Base => file.base_path(),
        Side::Head => Some(file.path()),
    };
    let is_here = |one: &Lines| path_on(one.side) == Some(&one.path);
    // The same are asked for in each File of a Step, and most Files have none of them.
    if !noted.iter().any(is_here) {
        return noted.iter().map(|_| None).collect();
    }
    let places = Places::of(lines);
    let placed = noted.iter().map(|one| {
        let one = Some(one).filter(|one| is_here(one))?;
        let its = places.of_lines(one)?;
        let change = lines.get(places.stands_at(its)?)?.mark.shared_change()?;
        Some(Noted {
            change: Arc::clone(change),
            unchanged: stretches(its.iter().copied().filter(|at| !places.is_changed(*at))),
        })
    });
    placed.collect()
}

/// Where in the diff the lines of each side are, and the changed ones.
struct Places {
    /// The first is that of line 1 in the base, and so on.
    base: Vec<usize>,
    head: Vec<usize>,
    /// From the top down.
    changed: Vec<usize>,
}

impl Places {
    fn of(lines: &[Marked<'_>]) -> Self {
        let all = || lines.iter().map(|line| &line.mark).enumerate();
        let on = |side: Side| {
            let its = all().filter(move |(_, mark)| match side {
                Side::Base => mark.old_line().is_some(),
                Side::Head => mark.new_line().is_some(),
            });
            its.map(|(at, _)| at).collect()
        };
        let changed = all().filter(|(_, mark)| mark.change().is_some());
        Self {
            base: on(Side::Base),
            head: on(Side::Head),
            changed: changed.map(|(at, _)| at).collect(),
        }
    }

    /// The places of these lines. None if one of them isn't there.
    fn of_lines(&self, lines: &Lines) -> Option<&[usize]> {
        let its = match lines.side {
            Side::Base => &self.base,
            Side::Head => &self.head,
        };
        let first = usize::try_from(lines.range.first().get()).ok()?;
        let last = usize::try_from(lines.range.last().get()).ok()?;
        its.get(first.checked_sub(1)?..last)
    }

    fn is_changed(&self, at: usize) -> bool {
        self.changed.binary_search(&at).is_ok()
    }

    /// The place of the changed line that lines at these places stand under: the first that is
    /// theirs, or else the first of the other side among them, or else the nearest, and the one
    /// below them if two are as near.
    fn stands_at(&self, its: &[usize]) -> Option<usize> {
        if let Some(own) = its.iter().find(|at| self.is_changed(**at)) {
            return Some(*own);
        }
        // Their side has all other lines, so what is between two of them is of the other one.
        let between = its.iter().zip(its.iter().skip(1));
        if let Some((above, _)) = between.into_iter().find(|(one, next)| *one + 1 < **next) {
            return Some(above + 1);
        }
        let (first, last) = (*its.first()?, *its.last()?);
        let (above, below) = self
            .changed
            .split_at(self.changed.partition_point(|at| *at < first));
        match (above.last(), below.first()) {
            (Some(above), Some(below)) if first - above < below - last => Some(*above),
            (above, below) => below.or(above).copied(),
        }
    }
}

/// Joins places that follow each other.
fn stretches(places: impl Iterator<Item = usize>) -> Vec<Range<usize>> {
    join(places.map(|at| at..at + 1))
}

/// Joins stretches that touch or overlap. They come in the order of their first place.
pub(super) fn join(stretches: impl Iterator<Item = Range<usize>>) -> Vec<Range<usize>> {
    let mut stretches = stretches.peekable();
    let joined = iter::from_fn(|| {
        let mut one = stretches.next()?;
        while let Some(next) = stretches.next_if(|next| next.start <= one.end) {
            one.end = one.end.max(next.end);
        }
        Some(one)
    });
    joined.collect()
}
