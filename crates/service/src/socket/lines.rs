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
        let mut line = Some(Vec::new());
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
            line = line.filter(|line| line.len() + more.len() <= LINE_LIMIT);
            if let Some(line) = &mut line {
                line.extend_from_slice(more);
            }
            let used = more.len() + usize::from(end.is_some());
            self.0.consume(used);
            if end.is_some() {
                return Ok(Some(line.map_or(Line::TooLong, Line::Whole)));
            }
        }
    }
}
