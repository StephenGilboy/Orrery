use std::io::{BufRead, BufReader, ErrorKind, Read, Result};

/// The most bytes that a line can have before its newline. Narration of the greatest length fits,
/// with as many Annotations as it can have and however it is escaped (D-159).
pub const LINE_LIMIT: usize = 131_072;

/// What stood before a newline.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Line {
    /// All of it, without the newline.
    Whole(Vec<u8>),
    /// More than [`LINE_LIMIT`]. It was thrown away as it came.
    TooLong,
}

/// Reads lines, and never keeps more of one than [`LINE_LIMIT`].
pub(super) struct Lines<R> {
    from: BufReader<R>,
    /// What has come of the line that is read. None once it is more than [`LINE_LIMIT`].
    kept: Option<Vec<u8>>,
}

impl<R: Read> Lines<R> {
    pub(super) fn new(from: R) -> Self {
        Self {
            from: BufReader::new(from),
            kept: None,
        }
    }

    /// The next one, once its newline is there. None at the end, also if something stands there
    /// without a newline: whoever sent it may not have been done.
    pub(super) fn next(&mut self) -> Result<Option<Line>> {
        self.kept = Some(Vec::new());
        loop {
            let part = match self.from.fill_buf() {
                Err(error) if error.kind() == ErrorKind::Interrupted => continue,
                part => part?,
            };
            if part.is_empty() {
                return Ok(None);
            }
            let end = part.iter().position(|byte| *byte == b'\n');
            let more = part.get(..end.unwrap_or(part.len())).unwrap_or_default();
            match &mut self.kept {
                Some(line) if line.len() + more.len() <= LINE_LIMIT => line.extend_from_slice(more),
                _ => self.kept = None,
            }
            let used = more.len() + usize::from(end.is_some());
            self.from.consume(used);
            if end.is_some() {
                return Ok(Some(self.kept.take().map_or(Line::TooLong, Line::Whole)));
            }
        }
    }
}

/// From outside a line that is kept too long looks like one that isn't.
#[cfg(test)]
mod tests {
    use super::*;

    /// A sender of a line without end, who is cut off after so many bytes.
    struct Endless(usize);

    impl Read for Endless {
        fn read(&mut self, into: &mut [u8]) -> Result<usize> {
            let length = into.len().min(self.0);
            if length == 0 {
                return Err(ErrorKind::ConnectionReset.into());
            }
            into[..length].fill(b'x');
            self.0 -= length;
            Ok(length)
        }
    }

    #[test]
    fn what_is_over_the_limit_is_thrown_away_as_it_comes() {
        for (sent, kept) in [
            (LINE_LIMIT, Some(LINE_LIMIT)),
            (LINE_LIMIT + 1, None),
            (100 * LINE_LIMIT, None),
        ] {
            let mut lines = Lines::new(Endless(sent));
            let error = lines.next().unwrap_err();
            assert_eq!(error.kind(), ErrorKind::ConnectionReset);
            assert_eq!(lines.kept.map(|line| line.len()), kept, "{sent}");
        }
    }
}
