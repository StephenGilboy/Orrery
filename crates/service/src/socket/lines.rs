use std::io::{BufRead, BufReader, ErrorKind, Read, Result};

/// The most bytes that a line can have before its newline. Narration of the greatest length fits,
/// however it is escaped.
pub const LINE_LIMIT: usize = 65_536;

/// What stood before a newline.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Line {
    /// All of it, without the newline.
    Whole(Vec<u8>),
    /// More than [`LINE_LIMIT`]. It was thrown away as it came.
    TooLong,
}

/// Reads lines, and never keeps more of one than [`LINE_LIMIT`].
pub(super) struct Lines<R>(BufReader<R>);

impl<R: Read> Lines<R> {
    pub(super) fn new(from: R) -> Self {
        Self(BufReader::new(from))
    }

    /// The next one, once its newline is there. None at the end, also if something stands there
    /// without a newline: whoever sent it may not have been done.
    pub(super) fn next(&mut self) -> Result<Option<Line>> {
        let mut kept = Kept::new();
        loop {
            let part = match self.0.fill_buf() {
                Err(error) if error.kind() == ErrorKind::Interrupted => continue,
                part => part?,
            };
            if part.is_empty() {
                return Ok(None);
            }
            let end = part.iter().position(|byte| *byte == b'\n');
            let more = part.get(..end.unwrap_or(part.len())).unwrap_or_default();
            kept.add(more);
            let used = more.len() + usize::from(end.is_some());
            self.0.consume(used);
            if end.is_some() {
                return Ok(Some(kept.0.map_or(Line::TooLong, Line::Whole)));
            }
        }
    }
}

/// What has come of a line. None once it is more than [`LINE_LIMIT`].
struct Kept(Option<Vec<u8>>);

impl Kept {
    fn new() -> Self {
        Self(Some(Vec::new()))
    }

    fn add(&mut self, more: &[u8]) {
        match &mut self.0 {
            Some(line) if line.len() + more.len() <= LINE_LIMIT => line.extend_from_slice(more),
            _ => self.0 = None,
        }
    }
}

/// From outside a line that is kept too long looks like one that isn't.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_over_the_limit_is_thrown_away_as_it_comes() {
        let mut kept = Kept::new();
        for at in 1..=100 {
            kept.add(&[b'x'; 8_192]);
            let length = kept.0.as_ref().map(Vec::len);
            assert_eq!(length, (at <= 8).then_some(at * 8_192));
        }
    }
}
