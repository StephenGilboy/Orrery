//! What a Block looks like.

use std::collections::BTreeSet;

use egui::Color32;
use service::map::{Block, BlockId, BlockState, FunctionEdit, Kind, PackageState};

use crate::look;

/// The seven ways a Block is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Look {
    Changed,
    Tests,
    PaperTrail,
    Removed,
    Untouched,
    /// A Function whose change is hidden in the diff (D-73).
    Hidden,
    /// The same of one that was removed.
    RemovedHidden,
}

/// The line around the top of a Block. Its lengths are in points.
#[derive(Debug, Clone, Copy)]
pub(super) struct Outline {
    pub(super) colour: Color32,
    pub(super) width: f32,
    /// The length of a dash and of the gap after it. None is an unbroken line.
    pub(super) dashes: Option<[f32; 2]>,
}

/// How wide the outline of a Block of changed code is where its name has no room beside one of
/// full width (D-112).
pub(super) const NARROWER: f32 = 2.0;

/// Whether the change that this Block stands for is hidden. That is one of a Function: a File has
/// the id of its lines outside every Function, and is never hidden itself.
pub(super) fn is_hidden(block: &Block, hidden: &BTreeSet<BlockId>) -> bool {
    matches!(block.state, BlockState::Function { .. }) && hidden.contains(&block.id)
}

impl Look {
    /// How this Block is drawn while these changes are hidden.
    pub(super) fn of(block: &Block, hidden: &BTreeSet<BlockId>) -> Self {
        let look = Self::of_state(block.state);
        match (is_hidden(block, hidden), look) {
            (false, _) => look,
            (true, Self::Removed) => Self::RemovedHidden,
            (true, _) => Self::Hidden,
        }
    }

    fn of_state(state: BlockState) -> Self {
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
            Self::Hidden => Some(look::HIDDEN),
            Self::Removed | Self::RemovedHidden => None,
        }
    }

    /// The colour of the text on the top.
    pub(super) fn text(self) -> Color32 {
        match self {
            Self::Changed => look::TEXT,
            Self::Hidden | Self::RemovedHidden => look::HIDDEN_TEXT,
            _ => look::ON_MAP,
        }
    }

    /// What stands above its name.
    pub(super) fn word(self) -> Option<&'static str> {
        match self {
            Self::Removed => Some("removed"),
            Self::Hidden => Some("hidden"),
            Self::RemovedHidden => Some("removed, hidden"),
            Self::Changed | Self::Tests | Self::PaperTrail | Self::Untouched => None,
        }
    }

    pub(super) fn outline(self) -> Outline {
        let (colour, width, dashes) = match self {
            Self::Changed => (look::CHANGED_EDGE, 3.0, None),
            Self::Tests | Self::Removed => (look::BROKEN_EDGE, 1.5, Some([4.0, 3.0])),
            Self::PaperTrail => (look::BROKEN_EDGE, 1.5, Some([1.5, 3.0])),
            Self::Hidden | Self::RemovedHidden => (look::HIDDEN_EDGE, 1.5, Some([1.5, 3.0])),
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
