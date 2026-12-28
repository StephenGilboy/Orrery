use serde::{Deserialize, Serialize};

use super::{Annotation, AnnotationDraft, AnnotationError, WalkError};

/// The explanation of a Step in plain language, with [`Annotation`]s for what is said about a few
/// lines at a time. It was always generated, and says so.
///
/// Its text can hold anything. The window reads a few marks in it, such as `**`, and shows any
/// other markup and every link as typed (D-126). It is never logged.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RawNarration", into = "RawNarration")]
pub struct Narration {
    text: String,
    annotations: Vec<Annotation>,
    by: Option<NarratorName>,
}

impl Narration {
    /// The most characters it can have, a character being one Unicode scalar value (D-20).
    pub const LIMIT: usize = 4000;

    /// The most Annotations it can have.
    pub const MOST_ANNOTATIONS: usize = 8;

    /// One without Annotations. Keeps the text as it is.
    /// `by` is what the writer calls itself; see [`NarratorName::new`].
    ///
    /// Refuses a text of nothing but white space and control characters, and one over the limit.
    pub fn new(text: String, by: &str) -> Result<Self, WalkError> {
        Self::with_annotations(text, Vec::new(), by)
    }

    /// The same with Annotations, whose order is kept.
    ///
    /// Refuses what [`Self::new`] does, then too many Annotations, and then the first that
    /// [`Annotation::new`] refuses, with its number.
    pub fn with_annotations(
        text: String,
        annotations: Vec<AnnotationDraft>,
        by: &str,
    ) -> Result<Self, WalkError> {
        Self::written_by(text, annotations, NarratorName::new(by), |_| Ok(Ok(())))
    }

    /// The same for one who can see the Files. Has a look at each Annotation right after
    /// [`Annotation::new`] took it, and before the next one is made, so that the first that is
    /// wrong is named, whatever is wrong with it.
    ///
    /// The look says what is wrong with the Annotation, or fails with an error of its own.
    pub fn checked<E: From<WalkError>>(
        text: String,
        annotations: Vec<AnnotationDraft>,
        by: &str,
        look: impl FnMut(&Annotation) -> Result<Result<(), AnnotationError>, E>,
    ) -> Result<Self, E> {
        Self::written_by(text, annotations, NarratorName::new(by), look)
    }

    fn written_by<E: From<WalkError>>(
        text: String,
        drafts: Vec<AnnotationDraft>,
        by: Option<NarratorName>,
        mut look: impl FnMut(&Annotation) -> Result<Result<(), AnnotationError>, E>,
    ) -> Result<Self, E> {
        let characters = characters_of(&text).ok_or(WalkError::EmptyNarration)?;
        if characters > Self::LIMIT {
            return Err(WalkError::NarrationTooLong { characters }.into());
        }
        if drafts.len() > Self::MOST_ANNOTATIONS {
            let annotations = drafts.len();
            return Err(WalkError::TooManyAnnotations { annotations }.into());
        }
        let annotations = drafts.into_iter().zip(1..).map(|(draft, number)| {
            let refused = |why| WalkError::Annotation { number, why };
            let annotation = Annotation::new(draft).map_err(refused)?;
            look(&annotation)?.map_err(refused)?;
            Ok(annotation)
        });
        Ok(Self {
            text,
            annotations: annotations.collect::<Result<_, E>>()?,
            by,
        })
    }

    /// What it says.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// What it says about a few lines at a time, in the order in which to read it.
    pub fn annotations(&self) -> &[Annotation] {
        &self.annotations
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

/// The JSON of a Narration.
#[derive(Serialize, Deserialize)]
struct RawNarration {
    text: String,
    // Named, so that serde refuses a name that is missing and doesn't read it as none.
    #[serde(deserialize_with = "Option::deserialize")]
    by: Option<NarratorName>,
    generated: bool,
    // Left out if there are none, so that such a Narration is written as it was before there were
    // Annotations (D-157).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    annotations: Vec<AnnotationDraft>,
}

impl TryFrom<RawNarration> for Narration {
    type Error = WalkError;

    fn try_from(raw: RawNarration) -> Result<Self, WalkError> {
        if !raw.generated {
            return Err(WalkError::NotGenerated);
        }
        Self::written_by(raw.text, raw.annotations, raw.by, |_| Ok(Ok(())))
    }
}

impl From<Narration> for RawNarration {
    fn from(narration: Narration) -> Self {
        Self {
            generated: narration.is_generated(),
            text: narration.text,
            by: narration.by,
            annotations: narration.annotations.into_iter().map(Into::into).collect(),
        }
    }
}

/// What a Narrator calls itself: at most 100 characters, none of which could change the label
/// that the name is shown in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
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

/// Refuses a name that [`NarratorName::new`] would change.
impl TryFrom<String> for NarratorName {
    type Error = WalkError;

    fn try_from(name: String) -> Result<Self, WalkError> {
        let same = Self::new(&name).filter(|clean| clean.0 == name);
        same.ok_or(WalkError::NotANarratorName)
    }
}

impl From<NarratorName> for String {
    fn from(name: NarratorName) -> Self {
        name.0
    }
}

/// How many characters a text has, a character being one Unicode scalar value. None if it is
/// nothing but white space and control characters (D-82).
pub(super) fn characters_of(text: &str) -> Option<usize> {
    let blank = text.chars().all(|c| c.is_whitespace() || c.is_control());
    (!blank).then(|| text.chars().count())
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
