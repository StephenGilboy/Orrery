//! What a Block looks like.

use egui::Color32;
use service::map::{BlockState, FunctionEdit, Kind, PackageState};

use crate::look;

/// The five ways a Block is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Look {
    Changed,
    Tests,
    PaperTrail,
    Removed,
    Untouched,
}

/// The line around the top of a Block. Its lengths are in points.
#[derive(Debug, Clone, Copy)]
pub(super) struct Outline {
    pub(super) colour: Color32,
    pub(super) width: f32,
    /// The length of a dash and of the gap after it. None is an unbroken line.
    pub(super) dashes: Option<[f32; 2]>,
}

impl Look {
    pub(super) fn of(state: BlockState) -> Self {
        match state {
            BlockState::Package(PackageState::Untouched) => Self::Untouched,
            BlockState::Package(PackageState::Changed(kinds)) => Self::of_kind(kinds.first()),
            BlockState::Package(PackageState::Removed(_))
            | BlockState::File {
                is_removed: true, ..
            }
            | BlockState::Function {
                edit: FunctionEdit::Removed,
                ..
            } => Self::Removed,
            BlockState::File { kind, .. } => Self::of_kind(kind),
            BlockState::Function { is_test: true, .. } => Self::Tests,
            BlockState::Function { .. } => Self::Changed,
        }
    }

    fn of_kind(kind: Kind) -> Self {
        match kind {
            Kind::Code => Self::Changed,
            Kind::Tests => Self::Tests,
            Kind::PaperTrail => Self::PaperTrail,
        }
    }

    /// The colour of the top. None is no fill at all.
    pub(super) fn fill(self) -> Option<Color32> {
        match self {
            Self::Changed => Some(look::CHANGED),
            Self::Tests | Self::PaperTrail | Self::Untouched => Some(look::UNTOUCHED),
            Self::Removed => None,
        }
    }

    /// The colour of the text on the top.
    pub(super) fn text(self) -> Color32 {
        match self {
            Self::Changed => look::TEXT,
            _ => look::ON_MAP,
        }
    }

    pub(super) fn outline(self) -> Outline {
        let (colour, width, dashes) = match self {
            Self::Changed => (look::CHANGED_EDGE, 3.0, None),
            Self::Tests | Self::Removed => (look::BROKEN_EDGE, 1.5, Some([4.0, 3.0])),
            Self::PaperTrail => (look::BROKEN_EDGE, 1.5, Some([1.5, 3.0])),
            // It parts an untouched Block from the one behind.
            Self::Untouched => (look::SHEET, 1.0, None),
        };
        Outline {
            colour,
            width,
            dashes,
        }
    }
}
