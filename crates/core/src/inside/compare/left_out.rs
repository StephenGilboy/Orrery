use super::matching::{by_key, merge};
use super::{Call, Sides};

/// How many bytes a text can have and be compared whole.
const WHOLE: usize = 4_000;

/// Matches the calls that belong to no step by their text, the first with a text with the first
/// with that text in the other Commit.
///
/// The text of each call in a chain has those of all calls before it in it. A crafted chain with
/// 100,000 calls has gigabytes of text in one of a few hundred kilobytes, so of a long text only
/// the length and the two ends are compared (D-160).
pub(super) fn compare(base: Vec<Call>, head: Vec<Call>) -> Vec<Sides<Call>> {
    let pairs = by_key(base.iter().map(key), head.iter().map(key));
    merge(base, head, &pairs)
}

fn key(call: &Call) -> (usize, &[u8], &[u8]) {
    let text = call.text.as_str().as_bytes();
    let end = match text.len() {
        ..=WHOLE => text.len(),
        _ => WHOLE / 2,
    };
    let (start, rest) = text.split_at(end);
    (
        text.len(),
        start,
        rest.last_chunk::<{ WHOLE / 2 }>().map_or(&[], |end| end),
    )
}
