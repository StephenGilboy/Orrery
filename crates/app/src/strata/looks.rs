//! What a Block looks like.

use std::collections::BTreeSet;

use egui::Color32;
use service::map::{Block, BlockId, BlockState, FunctionEdit, Kind, PackageState};

use super::step::InStep;
use crate::look;

/// The ways a Block is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Look {
    /// Code that changed.
    Changed {
        /// Whether you are reading it in the current Step. Only then its top is filled (D-111).
        is_read: bool,
        /// Whether nothing but the doc comment of a Function changed.
        is_comment: bool,
    },
    Tests,
    PaperTrail,
    Removed,
    Untouched,
    /// A Function whose change is folded in the diff (D-130).
    Folded,
    /// The same of one that was removed.
    RemovedFolded,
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

/// Whether the change that this Block stands for is folded. That is one of a Function: a File has
/// the id of its lines outside every Function, and is never folded itself.
pub(super) fn is_folded(block: &Block, folded: &BTreeSet<BlockId>) -> bool {
    matches!(block.state, BlockState::Function { .. }) && folded.contains(&block.id)
}

impl Look {
    /// How this Block is drawn in this Step while these changes are folded.
    pub(super) fn of(block: &Block, step: &InStep, folded: &BTreeSet<BlockId>) -> Self {
        // The one place that asks. With `true` here every Block of changed
        // code is filled in every Step, and the legend needs one entry for them.
        let look = Self::of_state(block.state, step.is_read(block));
        match (is_folded(block, folded), look) {
            (false, _) => look,
            (true, Self::Removed) => Self::RemovedFolded,
            (true, _) => Self::Folded,
        }
    }

    fn of_state(state: BlockState, is_read: bool) -> Self {
        match state {
            BlockState::Package(PackageState::Untouched) => Self::Untouched,
            BlockState::Package(PackageState::Changed(kinds)) => {
                Self::of_kind(kinds.first(), is_read)
            }
            BlockState::Package(PackageState::Removed(_))
            | BlockState::File {
                is_removed: true, ..
            }
            | BlockState::Function {
                edit: FunctionEdit::Removed,
                ..
            } => Self::Removed,
            BlockState::File { kind, .. } => Self::of_kind(kind, is_read),
            BlockState::Function { is_test: true, .. } => Self::Tests,
            BlockState::Function { edit, .. } => Self::Changed {
                is_read,
                is_comment: edit == FunctionEdit::DocOnly,
            },
        }
    }

    fn of_kind(kind: Kind, is_read: bool) -> Self {
        match kind {
            Kind::Code => Self::Changed {
                is_read,
                is_comment: false,
            },
            Kind::Tests => Self::Tests,
            Kind::PaperTrail => Self::PaperTrail,
        }
    }

    /// The colour of the top. None is no fill at all.
    pub(super) fn fill(self) -> Option<Color32> {
        match self {
            Self::Changed { is_read: true, .. } => Some(look::CHANGED),
            Self::Changed { .. } | Self::Tests | Self::PaperTrail | Self::Untouched => {
                Some(look::UNTOUCHED)
            }
            Self::Folded => Some(look::FOLDED),
            Self::Removed | Self::RemovedFolded => None,
        }
    }

    /// The colour of the text on the top.
    pub(super) fn text(self) -> Color32 {
        match self {
            Self::Changed { is_read: true, .. } => look::TEXT,
            Self::Folded | Self::RemovedFolded => look::FOLDED_TEXT,
            _ => look::ON_MAP,
        }
    }

    /// What stands above its name.
    fn word(self) -> Option<&'static str> {
        match self {
            Self::Removed => Some("removed"),
            Self::Folded => Some("folded"),
            Self::RemovedFolded => Some("removed, folded"),
            Self::Changed {
                is_comment: true, ..
            } => Some("comment"),
            Self::Changed { .. } | Self::Tests | Self::PaperTrail | Self::Untouched => None,
        }
    }

    /// The words that can stand above its name, the best first. Without `comment` a name still says
    /// more than an empty top, and the dashes stay.
    pub(super) fn words(self) -> impl Iterator<Item = Option<&'static str>> {
        let can_do_without = matches!(self, Self::Changed { is_comment, .. } if is_comment);
        [Some(self.word()), can_do_without.then_some(None)]
            .into_iter()
            .flatten()
    }

    pub(super) fn outline(self) -> Outline {
        let (colour, width, dashes) = match self {
            Self::Changed { is_comment, .. } => {
                (look::CHANGED_EDGE, 3.0, is_comment.then_some([8.0, 3.0]))
            }
            Self::Tests | Self::Removed => (look::BROKEN_EDGE, 1.5, Some([4.0, 3.0])),
            Self::PaperTrail => (look::BROKEN_EDGE, 1.5, Some([1.5, 3.0])),
            Self::Folded | Self::RemovedFolded => (look::FOLDED_EDGE, 1.5, Some([1.5, 3.0])),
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
