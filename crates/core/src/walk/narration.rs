use super::WalkError;

/// The explanation of a Step in plain language. It was always generated, and says so.
///
/// Its text can hold anything, markup too, so it is shown as plain text and never logged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Narration {
    text: String,
    by: Option<NarratorName>,
}

impl Narration {
    /// The most characters it can have, a character being one Unicode scalar value (D-20).
    pub const LIMIT: usize = 4000;

    /// Keeps the text as it is. `by` is what the writer calls itself; see [`NarratorName::new`].
    ///
    /// Refuses a text of nothing but white space and control characters, and one over the limit.
    pub fn new(text: String, by: &str) -> Result<Self, WalkError> {
        if text.chars().all(|c| c.is_whitespace() || c.is_control()) {
            return Err(WalkError::EmptyNarration);
        }
        let characters = text.chars().count();
        if characters > Self::LIMIT {
            return Err(WalkError::NarrationTooLong { characters });
        }
        let by = NarratorName::new(by);
        Ok(Self { text, by })
    }

    /// What it says.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Who wrote it. None if they gave no name that can be seen.
    pub fn by(&self) -> Option<&NarratorName> {
        self.by.as_ref()
    }

    /// The flag to show beside it. There is no Narration without it.
    pub const fn is_generated(&self) -> bool {
        true
    }
}

/// What a Narrator calls itself: at most 100 characters, none of which could change the label
/// that the name is shown in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NarratorName(String);

impl NarratorName {
    /// The most characters it can have.
    pub const LIMIT: usize = 100;

    /// Leaves out the characters that control how text runs, and cuts what is left to the limit.
    /// None if that is empty or only blanks.
    pub fn new(name: &str) -> Option<Self> {
        let shown = name.chars().filter(|&c| !steers_text(c));
        let name: String = shown.take(Self::LIMIT).collect();
        (!name.trim().is_empty()).then_some(Self(name))
    }

    /// The name.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Control characters, Unicode's twelve bidirectional controls, which could turn the text around
/// them back to front, and the separators of lines and paragraphs.
fn steers_text(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{61c}'
                | '\u{200e}'
                | '\u{200f}'
                | '\u{2028}'..='\u{202e}'
                | '\u{2066}'..='\u{2069}'
        )
}
