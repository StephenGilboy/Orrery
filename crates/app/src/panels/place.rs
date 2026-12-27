//! Your place in a diff: what stands at the top of the pane, told by what it is and not by its
//! row. So it is found again among other rows, when a change is hidden, the whole File is shown or
//! the pane has another width (D-102).

use std::ops::Range;

use service::api::DiffLine;
use service::api::queries::StepDiff;

use super::rows::{self, Item, Rows};
use super::scroll::ROW;

/// An item of the diff of a Step. Its Files are the same whatever is shown of them, so one is told
/// by its place among them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Place {
    file: usize,
    what: What,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum What {
    Path,
    Happened,
    InPart,
    Change(usize),
    /// That this change has no line.
    Unchanged(usize),
    /// What stands in place of the lines.
    Words,
    Line {
        numbers: Numbers,
        /// The change it stands under. None in a whole File, where no line does.
        under: Option<usize>,
    },
}

/// The numbers of a line on both sides. That of the head is its own, unless it was removed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Numbers {
    is_removed: bool,
    old: Option<u32>,
    new: Option<u32>,
}

impl Numbers {
    fn of(line: &DiffLine) -> Self {
        let [old, new] = [line.mark.old_line(), line.mark.new_line()];
        Self {
            is_removed: new.is_none(),
            old: old.map(|number| number.get()),
            new: new.map(|number| number.get()),
        }
    }

    /// Whether they are those of the same line. The side it has its own number on decides.
    fn is(&self, other: &Self) -> bool {
        if self.is_removed {
            self.old == other.old
        } else {
            self.new == other.new
        }
    }

    /// Whether this line stands at or after that one, by either side.
    fn is_from(&self, other: &Self) -> bool {
        let is_from = |its: Option<u32>, from: Option<u32>| {
            its.zip(from).is_some_and(|(its, from)| its >= from)
        };
        is_from(self.old, other.old) || is_from(self.new, other.new)
    }

    /// Whether this line stands before that one in its File. By change one can come after the
    /// other all the same. Never so if no side has both.
    fn is_before(&self, other: &Self) -> bool {
        let both = self.new.zip(other.new).or(self.old.zip(other.old));
        both.is_some_and(|(its, other)| its < other)
    }
}

/// The place at the top of the pane, until you scroll.
#[derive(Debug, Clone, Copy)]
pub(super) struct Kept {
    place: Place,
    /// How far the top of the pane is below the first row of the place.
    within: f32,
    /// How far the pane is scrolled down for it. That can be less than it takes to have the place
    /// at the top, near the end of the diff.
    pub offset: f32,
}

impl Kept {
    /// What is at the top of a pane that is scrolled down so far.
    pub(super) fn at(rows: &Rows, diff: &StepDiff, offset: f32) -> Option<Self> {
        let (place, first) = Place::at(rows, diff, (offset / ROW) as usize)?;
        Some(Self {
            place,
            within: offset - first as f32 * ROW,
            offset,
        })
    }

    /// How far to scroll down among these rows to have the same at the top. What stands in for a
    /// place that isn't there any more has its first row there.
    pub(super) fn top(&self, rows: &Rows, diff: &StepDiff) -> f32 {
        let Some(found) = self.place.find(rows, diff) else {
            return self.offset;
        };
        let within = if !found.is_same {
            0.0
        } else if self.within < found.rows.len() as f32 * ROW {
            self.within
        } else {
            // It has fewer rows now.
            (found.rows.len() as f32 - 1.0) * ROW
        };
        found.rows.start as f32 * ROW + within
    }
}

/// Where a place is among other rows.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Found {
    /// The rows of the item.
    pub rows: Range<usize>,
    /// Whether it is the same one, and not what stands in for it.
    pub is_same: bool,
}

impl Place {
    /// The place that a row belongs to, and the first row of it. What has none of its own, such as
    /// a gap, goes by the line or the path after it. None if nothing comes after it.
    pub(super) fn at(rows: &Rows, diff: &StepDiff, row: usize) -> Option<(Self, usize)> {
        let from = rows.item_at(row)?;
        (from..rows.items().len()).find_map(|at| Self::of(rows, diff, at))
    }

    /// That of one item, and its first row.
    fn of(rows: &Rows, diff: &StepDiff, at: usize) -> Option<(Self, usize)> {
        let (first, item) = *rows.items().get(at)?;
        let (file, what) = match item {
            Item::Path(file) => (file, What::Path),
            Item::Happened(file) => (file, What::Happened),
            Item::InPart { file, .. } => (file, What::InPart),
            Item::Change { file, change } => (file, What::Change(change)),
            Item::Unchanged { file, change } => (file, What::Unchanged(change)),
            Item::Missing { file, .. } | Item::NoLines(file, _) => (file, What::Words),
            Item::Line { file, .. } => {
                let mut its = Numbers::of(rows::line(diff, item)?);
                // A removed line isn't in the head, but one below it says where it would be, if that
                // is of the same change: the next change can stand above it in the File. An
                // added one needs no such help: wherever a line below it is shown, one of the
                // head is shown before that.
                if its.is_removed {
                    let below = rows.items().get(at + 1..)?.iter();
                    let below = below.take_while(|(_, item)| is_among_lines(item));
                    let mut below = below.filter_map(|(_, item)| rows::line(diff, *item));
                    its.new = below.find_map(|line| Numbers::of(line).new);
                }
                let above = rows.items().get(..at)?.iter().rev();
                let above = above.filter(|_| rows.is_by_change);
                let under = above.map(|(_, item)| *item).find_map(change_of);
                let what = What::Line {
                    numbers: its,
                    under,
                };
                (file, what)
            }
            Item::Space | Item::Gap | Item::NoNewline => return None,
        };
        Some((Self { file, what }, first))
    }

    /// The rows of the same item among these, or if it isn't there the row of what stands in for
    /// it. For what stood under a change without lines now that is the row of the change (D-148).
    /// Otherwise it is the next line of the File, or its last one, or its path.
    pub(super) fn find(&self, rows: &Rows, diff: &StepDiff) -> Option<Found> {
        let items = rows.items();
        let path = items
            .iter()
            .position(|(_, item)| *item == Item::Path(self.file))?;
        let its = items.iter().enumerate().skip(path);
        let its = its.take_while(|(at, (_, item))| *at == path || !matches!(item, Item::Path(_)));
        let same = |at: usize| {
            Some(Found {
                rows: rows.rows_of(at)?,
                is_same: true,
            })
        };
        let instead = |at: usize| {
            Some(Found {
                rows: rows.rows_of(at)?,
                is_same: false,
            })
        };
        let numbers_of = |item: &Item| rows::line(diff, *item).map(Numbers::of);
        let mut lines = its
            .clone()
            .filter_map(|(at, (_, item))| Some((at, numbers_of(item)?)));
        let is_what = |(_, (_, item)): &(usize, &(usize, Item))| match (self.what, *item) {
            (What::Path, Item::Path(_)) | (What::Happened, Item::Happened(_)) => true,
            (What::InPart, Item::InPart { .. }) => true,
            (What::Change(change), Item::Change { change: its, .. }) => change == its,
            (What::Unchanged(change), Item::Unchanged { change: its, .. }) => change == its,
            (What::Words, Item::Missing { .. } | Item::NoLines(..)) => true,
            _ => false,
        };
        if let Some((at, _)) = its.clone().find(is_what) {
            return same(at);
        }
        let under = match self.what {
            What::Unchanged(change) => Some(change),
            What::Line { under, .. } => under.filter(|_| rows.is_by_change),
            _ => None,
        };
        let is_it = |(_, (_, item)): &(usize, &(usize, Item))| change_of(*item) == under;
        if let Some((row, _)) = under.and_then(|_| its.clone().find(is_it)) {
            let below = items.iter().enumerate().skip(row + 1);
            let mut own = below
                .take_while(|(_, (_, item))| is_among_lines(item))
                .peekable();
            if own.peek().is_none() {
                return instead(row);
            }
            let mut own = own.filter_map(|(at, (_, item))| Some((at, numbers_of(item)?)));
            if let What::Line { numbers, .. } = self.what
                && let Some((at, _)) = own.find(|(_, its)| numbers.is(its))
            {
                return same(at);
            }
        }
        let What::Line { numbers, .. } = self.what else {
            return instead(lines.next().map_or(path, |(at, _)| at));
        };
        if let Some((at, _)) = lines.clone().find(|(_, its)| numbers.is(its)) {
            return same(at);
        }
        let next = lines.clone().filter(|(_, its)| its.is_from(&numbers));
        // By change the lines aren't in the order of the File.
        let next = next.reduce(|one, other| {
            if other.1.is_before(&one.1) {
                other
            } else {
                one
            }
        });
        let last = || {
            lines.reduce(|one, other| {
                if other.1.is_before(&one.1) {
                    one
                } else {
                    other
                }
            })
        };
        instead(next.or_else(last).map_or(path, |(at, _)| at))
    }
}

/// Which change of its File these rows are the name of.
fn change_of(item: Item) -> Option<usize> {
    match item {
        Item::Change { change, .. } => Some(change),
        _ => None,
    }
}

/// Whether this can stand between two lines of a change, or is a line.
fn is_among_lines(item: &Item) -> bool {
    matches!(item, Item::Line { .. } | Item::Gap | Item::NoNewline)
}

#[cfg(test)]
mod tests {
    use service::api::NoHunks;
    use service::api::queries::FileLines;

    use super::super::rows::tests::{diff, file, rows_of};
    use super::*;

    /// Among the same rows every row is found again, whatever it says.
    #[test]
    fn whatever_has_rows_is_found_where_it_is() {
        let long = "word ".repeat(20);
        let mut added = file("a", &[&[&format!("+{long}")]]);
        added.is_read_in_full = false;
        added.status = service::api::FileStatus::Added;
        let mut without = file("b", &[]);
        without.lines = FileLines::NoHunks(NoHunks::Binary);
        let mut too_much = file("c", &[]);
        too_much.lines = FileLines::TooMuch;
        let diff = diff(vec![
            added,
            without,
            file("d", &[&["-x$"], &["+y"]]),
            too_much,
        ]);
        let rows = rows_of(&diff, 10.0, usize::MAX);
        let of_all: Vec<_> = rows.items().iter().map(|(_, item)| *item).collect();
        let is_there = |is: fn(&Item) -> bool| assert!(of_all.iter().any(is), "{of_all:?}");
        is_there(|item| matches!(item, Item::Happened(_)));
        is_there(|item| matches!(item, Item::InPart { .. }));
        is_there(|item| matches!(item, Item::NoLines(..)));
        is_there(|item| matches!(item, Item::Missing { .. }));
        is_there(|item| *item == Item::NoNewline);
        for row in 0..rows.len() {
            let offset = row as f32 * ROW + 5.0;
            let kept = Kept::at(&rows, &diff, offset).unwrap();
            assert_eq!(kept.top(&rows, &diff), offset, "{row}: {kept:?}");
        }
    }
}
