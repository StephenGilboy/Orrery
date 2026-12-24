use std::ops::Range;

use core_rules::model::{Hunk, LineRange, ModelError};
use gix_imara_diff::{Algorithm, Diff, InternedInput, Token};

use super::DiffError;

/// The Hunks between two texts, where git's default diff puts them (D-58). Takes the work off
/// what is left, and refuses before it is done if that is too little.
pub(super) fn hunks(old: &[u8], new: &[u8], left: &mut u64) -> Result<Vec<Hunk>, DiffError> {
    let input = InternedInput::new(old, new);
    spend(left, search(&input.before, &input.after))?;
    let mut diff = Diff::compute(Algorithm::Myers, &input);
    // To place a Hunk the library may read both texts to their ends, equal lines included. It
    // reads eight lines or more in the time of one step of a search.
    let lines = (input.before.len() + input.after.len()) as u64;
    spend(left, diff.hunks().count() as u64 * lines / 8)?;
    diff.postprocess_lines(&input);
    let hunks = diff.hunks();
    let hunks = hunks.map(|hunk| Hunk::new(range(hunk.before)?, range(hunk.after)?));
    Ok(hunks.collect::<Result<_, ModelError>>()?)
}

/// From lines counted from 0, up to one past the last, to lines counted from 1.
fn range(lines: Range<u32>) -> Result<Option<LineRange>, ModelError> {
    let range = (!lines.is_empty()).then(|| LineRange::new(lines.start + 1, lines.end));
    range.transpose()
}

/// Takes work off what is left before it is done, or refuses it.
fn spend(left: &mut u64, work: u64) -> Result<(), DiffError> {
    *left = left.checked_sub(work).ok_or(DiffError::TooMuchWork)?;
    Ok(())
}

/// What it takes at most to find the lines that differ (D-74): lines times rounds.
fn search(old: &[Token], new: &[Token]) -> u64 {
    fn alike<'a>(
        old: impl Iterator<Item = &'a Token>,
        new: impl Iterator<Item = &'a Token>,
    ) -> usize {
        old.zip(new).take_while(|(old, new)| old == new).count()
    }
    let start = alike(old.iter(), new.iter());
    let (old, new) = (&old[start..], &new[start..]);
    let end = alike(old.iter().rev(), new.iter().rev());
    let (old, new) = (old.len() - end, new.len() - end);
    if old == 0 || new == 0 {
        return 0;
    }
    let lines = (old + new) as u64;
    // The library gives a search up after this many rounds: its `Myers::new`.
    let digits = u64::BITS - (lines + 3).leading_zeros();
    let rounds = (1 << digits.div_ceil(2)).max(256);
    lines * rounds
}
