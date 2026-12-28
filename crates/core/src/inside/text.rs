use std::borrow::Cow;
use std::cmp::Ordering;
use std::fmt;
use std::ops::Range;
use std::sync::Arc;

/// How many characters of a text are shown at most (D-120).
const SHOWN: usize = 200;

/// A text from the code: a name, a Type or the own text of a step.
///
/// It is a part of a text that others can share, so that a long chain is written down once however
/// many calls it has. Two are equal if they read the same.
#[derive(Clone)]
pub struct CodeText {
    whole: Arc<str>,
    part: Range<usize>,
}

impl CodeText {
    /// Any text can be one, also an empty one.
    pub fn new(text: &str) -> Self {
        Self {
            whole: text.into(),
            part: 0..text.len(),
        }
    }

    /// The part of this text at these bytes, in the same memory. None if the range isn't within
    /// it, ends before it starts, or cuts a character in two.
    pub fn part(&self, bytes: Range<usize>) -> Option<Self> {
        self.as_str().get(bytes.clone())?;
        Some(Self {
            whole: Arc::clone(&self.whole),
            part: self.part.start + bytes.start..self.part.start + bytes.end,
        })
    }

    /// All of it.
    pub fn as_str(&self) -> &str {
        // `part` only makes ranges that are there.
        self.whole.get(self.part.clone()).unwrap_or_default()
    }

    /// As it goes on the map: all of it if that is 200 characters or fewer, and otherwise the
    /// first 199 and an ellipsis.
    pub fn shown(&self) -> Cow<'_, str> {
        let text = self.as_str();
        if text.chars().nth(SHOWN).is_none() {
            return Cow::Borrowed(text);
        }
        let cut = text.chars().take(SHOWN - 1);
        Cow::Owned(cut.chain(['…']).collect())
    }
}

impl PartialEq for CodeText {
    fn eq(&self, other: &Self) -> bool {
        self.as_str() == other.as_str()
    }
}

impl Eq for CodeText {}

impl PartialOrd for CodeText {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for CodeText {
    fn cmp(&self, other: &Self) -> Ordering {
        self.as_str().cmp(other.as_str())
    }
}

impl fmt::Debug for CodeText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.as_str(), f)
    }
}

impl fmt::Display for CodeText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
