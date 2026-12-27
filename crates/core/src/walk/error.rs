use thiserror::Error;

use super::{AnnotationError, LitUp, Narration, Tour, View};
use crate::model::StepKey;
use crate::steps::StepNumber;

/// Why a command or an event is refused. It never holds text that was handed in, such as a
/// Narration, because it is logged.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum WalkError {
    /// The Pull request has no Step with this number.
    #[error("there is no Step {0}")]
    UnknownStep(StepNumber),
    /// Narration has a character that can be seen.
    #[error("the Narration is empty")]
    EmptyNarration,
    /// Narration has at most [`Narration::LIMIT`] characters.
    #[error("the Narration has {characters} characters, and {max} is the most", max = Narration::LIMIT)]
    NarrationTooLong {
        /// How many it has.
        characters: usize,
    },
    /// A Narration has at most [`Narration::MOST_ANNOTATIONS`] Annotations.
    #[error("the Narration has {annotations} Annotations, and {max} is the most", max = Narration::MOST_ANNOTATIONS)]
    TooManyAnnotations {
        /// How many it has.
        annotations: usize,
    },
    /// Every Annotation of a Narration is one that [`Annotation::new`](super::Annotation::new)
    /// takes. This is the first that isn't.
    #[error("Annotation {number}: {why}")]
    Annotation {
        /// Which it is, counted from 1.
        number: usize,
        /// What is wrong with it.
        why: AnnotationError,
    },
    /// Every Narration and every Tour was generated, and its JSON has to say so.
    #[error("it does not say that it was generated")]
    NotGenerated,
    /// A stored name is one that [`NarratorName::new`](super::NarratorName::new) leaves as it is.
    #[error("it is not the name of a Narrator")]
    NotANarratorName,
    /// A Pull request that is opened has at least one Step.
    #[error("a Pull request is opened with no Steps")]
    NoSteps,
    /// A key names one Step.
    #[error("the Step {0} is there twice")]
    StepTwice(StepKey),
    /// A place is written as in D-142. A Package is none, and only a Function has steps.
    #[error("it is not a place on the map")]
    NotAPlace,
    /// The words of a View have a character that can be seen.
    #[error("the words of a View are empty")]
    EmptyWords,
    /// The words of a View have at most [`View::LIMIT`] characters.
    #[error("the words of a View have {characters} characters, and {max} is the most", max = View::LIMIT)]
    WordsTooLong {
        /// How many they have.
        characters: usize,
    },
    /// At most [`View::MOST_LIT`] things are lit up in a View.
    #[error("{things} things are lit up in a View, and {max} is the most", max = View::MOST_LIT)]
    TooManyLit {
        /// How many there are.
        things: usize,
    },
    /// A thing that is lit up has one label or none.
    #[error("one thing is lit up twice in a View")]
    LitTwice,
    /// A label, if there is one, has a character that can be seen.
    #[error("the label of a thing that is lit up is empty")]
    EmptyLabel,
    /// A label has at most [`LitUp::LIMIT`] characters.
    #[error("the label of a thing that is lit up has {characters} characters, and {max} is the most", max = LitUp::LIMIT)]
    LabelTooLong {
        /// How many it has.
        characters: usize,
    },
    /// A Tour has at least one View.
    #[error("the Tour has no Views")]
    NoViews,
    /// A Tour has at most [`Tour::MOST_VIEWS`] Views.
    #[error("the Tour has {views} Views, and {max} is the most", max = Tour::MOST_VIEWS)]
    TooManyViews {
        /// How many it has.
        views: usize,
    },
}
