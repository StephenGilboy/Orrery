use std::iter::Peekable;

use super::LinesError;
use crate::model::{FileChange, Hunk, LineNumber, LineRange, ModelError};

/// A line of one of the two texts, with its newline if it has one.
pub(in crate::change) struct Ordered<'a> {
    pub(in crate::change) place: Place,
    pub(in crate::change) bytes: &'a [u8],
}

/// Which of the two texts have a line, with its number in each.
pub(in crate::change) enum Place {
    Base(LineNumber),
    Head(LineNumber),
    Both { old: LineNumber, new: LineNumber },
}

/// Every line of both texts in the order of the diff, an unchanged one once.
pub(in crate::change) fn in_order<'a>(
    file: &FileChange,
    base: &'a [u8],
    head: &'a [u8],
) -> Result<Vec<Ordered<'a>>, LinesError> {
    let (base, head) = (split(base)?, split(head)?);
    let is_outside =
        |hunk: &Hunk| ends_past(hunk.old_range(), &base) || ends_past(hunk.new_range(), &head);
    if let Some(at) = file.hunks().iter().position(is_outside) {
        return Err(LinesError::RangeOutsideFile {
            path: file.path().clone(),
            hunk: at + 1,
        });
    }

    let mut lines = Vec::with_capacity(base.len().max(head.len()));
    let (mut old, mut new) = (base.into_iter().peekable(), head.into_iter().peekable());
    let other_text = || LinesError::OtherText(file.path().clone());
    for hunk in file.hunks() {
        let (removed, added) = (hunk.old_range(), hunk.new_range());
        unchanged(&mut old, &mut new, removed, added, &mut lines).ok_or_else(other_text)?;
        while let Some((old, bytes)) = old.next_if(|line| is_in(removed, line)) {
            let place = Place::Base(old);
            lines.push(Ordered { place, bytes });
        }
        while let Some((new, bytes)) = new.next_if(|line| is_in(added, line)) {
            let place = Place::Head(new);
            lines.push(Ordered { place, bytes });
        }
    }
    unchanged(&mut old, &mut new, None, None, &mut lines).ok_or_else(other_text)?;
    // A side that ended before a Hunk started leaves the other side's lines behind.
    if old.next().is_some() || new.next().is_some() {
        return Err(other_text());
    }
    Ok(lines)
}

/// The number of a line in its text, and its bytes.
type Numbered<'a> = (LineNumber, &'a [u8]);

fn split(text: &[u8]) -> Result<Vec<Numbered<'_>>, ModelError> {
    let lines = text.split_inclusive(|byte| *byte == b'\n');
    let numbered = (1..=u32::MAX).zip(lines);
    numbered
        .map(|(number, bytes)| Ok((LineNumber::new(number)?, bytes)))
        .collect()
}

fn ends_past(range: Option<LineRange>, lines: &[Numbered<'_>]) -> bool {
    let last = lines.last().map(|(number, _)| *number);
    range.is_some_and(|range| Some(range.last()) > last)
}

fn is_in(range: Option<LineRange>, (number, _): &Numbered<'_>) -> bool {
    range.is_some_and(|range| range.contains(*number))
}

/// Takes the lines that both texts have, up to the next Hunk or the end of a text. None if two
/// that should be equal are not.
fn unchanged<'a>(
    old: &mut Peekable<impl Iterator<Item = Numbered<'a>>>,
    new: &mut Peekable<impl Iterator<Item = Numbered<'a>>>,
    removed: Option<LineRange>,
    added: Option<LineRange>,
    lines: &mut Vec<Ordered<'a>>,
) -> Option<()> {
    while let (Some(one), Some(other)) = (old.peek().copied(), new.peek().copied()) {
        if is_in(removed, &one) || is_in(added, &other) {
            break;
        }
        let ((old_number, bytes), (new_number, new_bytes)) = (one, other);
        if bytes != new_bytes {
            return None;
        }
        let place = Place::Both {
            old: old_number,
            new: new_number,
        };
        lines.push(Ordered { place, bytes });
        old.next();
        new.next();
    }
    Some(())
}
