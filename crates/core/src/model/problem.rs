use std::num::NonZeroU32;

use serde::{Deserialize, Serialize};

/// Something that was left out or could not be read. It is told and never stops the rest.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Problem {
    /// What happened, in words.
    pub what: String,
    /// Where: a path as it is, or a folder outside the Repository. It is text because a path that
    /// was refused is no `RepoPath`. It can hold a character that can't be seen or that turns text
    /// around, so whoever shows it writes that as its number (D-95).
    pub place: String,
    /// How many times it happened there.
    pub count: NonZeroU32,
}
