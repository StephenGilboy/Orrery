use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use super::narration::characters_of;
use super::{MapPlace, WalkError};
use crate::model::Side;

/// One place shown on the map by the Narrator: where, in which Commit, what is lit up, and a
/// sentence or two (D-139).
///
/// Its text can hold anything. It is never logged, and none of it is a link or a mark. It doesn't
/// say who wrote it: whoever shows a View brings the writer's name, and that it was generated.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RawView", into = "RawView")]
pub struct View {
    place: MapPlace,
    side: Side,
    lit: Vec<LitUp>,
    words: String,
}

impl View {
    /// The most characters its words can have, a character being one Unicode scalar value.
    pub const LIMIT: usize = 300;

    /// The most things that can be lit up in it.
    pub const MOST_LIT: usize = 8;

    /// Keeps the words as they are, and the order of what is lit up.
    ///
    /// Refuses words that are only blanks or too many, then too many things, and one thing twice.
    /// Whether they lie on the floor of the place isn't known here.
    pub fn new(
        place: MapPlace,
        side: Side,
        lit: Vec<LitUp>,
        words: String,
    ) -> Result<Self, WalkError> {
        let characters = characters_of(&words).ok_or(WalkError::EmptyWords)?;
        if characters > Self::LIMIT {
            return Err(WalkError::WordsTooLong { characters });
        }
        if lit.len() > Self::MOST_LIT {
            return Err(WalkError::TooManyLit { things: lit.len() });
        }
        let mut seen = BTreeSet::new();
        if !lit.iter().all(|one| seen.insert(&one.place)) {
            return Err(WalkError::LitTwice);
        }
        Ok(Self {
            place,
            side,
            lit,
            words,
        })
    }

    /// Where it is.
    pub fn place(&self) -> &MapPlace {
        &self.place
    }

    /// Before or after: which Commit is shown.
    pub fn side(&self) -> Side {
        self.side
    }

    /// What is lit up, in the order it was given. No place is there twice.
    pub fn lit(&self) -> &[LitUp] {
        &self.lit
    }

    /// What it says.
    pub fn words(&self) -> &str {
        &self.words
    }
}

/// The JSON of a View.
#[derive(Serialize, Deserialize)]
struct RawView {
    place: MapPlace,
    side: Side,
    lit: Vec<LitUp>,
    words: String,
}

impl TryFrom<RawView> for View {
    type Error = WalkError;

    fn try_from(raw: RawView) -> Result<Self, WalkError> {
        Self::new(raw.place, raw.side, raw.lit, raw.words)
    }
}

impl From<View> for RawView {
    fn from(view: View) -> Self {
        Self {
            place: view.place,
            side: view.side,
            lit: view.lit,
            words: view.words,
        }
    }
}

/// One thing that is lit up in a [`View`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RawLitUp", into = "RawLitUp")]
pub struct LitUp {
    place: MapPlace,
    label: Option<String>,
}

impl LitUp {
    /// The most characters its label can have.
    pub const LIMIT: usize = 40;

    /// The label stands in place of the thing's own name while the View is shown. It is kept as
    /// it is. Refuses one that is only blanks or too long.
    pub fn new(place: MapPlace, label: Option<String>) -> Result<Self, WalkError> {
        if let Some(label) = &label {
            let characters = characters_of(label).ok_or(WalkError::EmptyLabel)?;
            if characters > Self::LIMIT {
                return Err(WalkError::LabelTooLong { characters });
            }
        }
        Ok(Self { place, label })
    }

    /// Which thing.
    pub fn place(&self) -> &MapPlace {
        &self.place
    }

    /// What stands in place of its name, if anything does.
    pub fn label(&self) -> Option<&str> {
        self.label.as_deref()
    }
}

/// The JSON of what is lit up.
#[derive(Serialize, Deserialize)]
struct RawLitUp {
    place: MapPlace,
    // Named, so that serde refuses a label that is missing and doesn't read it as none.
    #[serde(deserialize_with = "Option::deserialize")]
    label: Option<String>,
}

impl TryFrom<RawLitUp> for LitUp {
    type Error = WalkError;

    fn try_from(raw: RawLitUp) -> Result<Self, WalkError> {
        Self::new(raw.place, raw.label)
    }
}

impl From<LitUp> for RawLitUp {
    fn from(lit: LitUp) -> Self {
        Self {
            place: lit.place,
            label: lit.label,
        }
    }
}
