//! What the looks of the Blocks mean, above the map.

use std::sync::Arc;

use egui::{Galley, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2, vec2};

use super::looks::Look;
use crate::look;

const LOOKS: [(Look, &str); 6] = [
    (code(true), "code changed, in this step"),
    (code(false), "code changed, in another step"),
    (Look::Tests, "tests changed"),
    (Look::PaperTrail, "paper trail"),
    (Look::Removed, "removed"),
    (Look::Untouched, "untouched"),
];

const fn code(is_read: bool) -> Look {
    Look::Changed {
        is_read,
        is_comment: false,
    }
}

/// How wide and how high the small Block beside the words is.
const CHIP: f32 = 12.0;
/// What stays free at both sides, between the chip and its words, and between two of them.
const ASIDE: f32 = 16.0;
const BESIDE: f32 = 6.0;
const BETWEEN: f32 = 14.0;
/// How high a row is, and what stays free above the first and below the last.
const ROW: f32 = 20.0;
const AROUND: f32 = 12.0;

/// The legend for a pane. What doesn't fit in one row goes on in the next (D-111).
pub(super) struct Legend {
    /// Each look, its words and the middle of its chip, from the corner of the pane.
    entries: Vec<(Look, Arc<Galley>, Vec2)>,
    height: f32,
}

impl Legend {
    /// For a pane so wide.
    pub(super) fn new(painter: &Painter, width: f32) -> Self {
        let mut middle = vec2(ASIDE + CHIP / 2.0, AROUND + ROW / 2.0);
        let entry = |(look, words): (Look, &str)| {
            let words = painter.layout_no_wrap(words.to_owned(), look::text(12.0), look::ON_MAP);
            let right = CHIP / 2.0 + BESIDE + words.size().x;
            let first = ASIDE + CHIP / 2.0;
            if middle.x > first && middle.x + right > width - ASIDE {
                middle = vec2(first, middle.y + ROW);
            }
            let at = middle;
            middle.x += right + BETWEEN + CHIP / 2.0;
            (look, words, at)
        };
        let entries: Vec<_> = LOOKS.into_iter().map(entry).collect();
        Self {
            entries,
            height: middle.y + ROW / 2.0 + AROUND,
        }
    }

    /// How much of the pane it takes.
    pub(super) fn height(&self) -> f32 {
        self.height
    }

    /// Draws it from this corner of the pane on.
    pub(super) fn draw(self, painter: &Painter, corner: Pos2) {
        for (look, words, middle) in self.entries {
            let chip = Rect::from_center_size(corner + middle, Vec2::splat(CHIP));
            if let Some(fill) = look.fill() {
                painter.rect_filled(chip, 0, fill);
            }
            let outline = look.outline();
            // An outline 3 wide would leave little of so small a chip.
            let stroke = Stroke::new(outline.width.min(2.0), outline.colour);
            if let Some([dash, gap]) = outline.dashes {
                let around = [
                    chip.left_top(),
                    chip.right_top(),
                    chip.right_bottom(),
                    chip.left_bottom(),
                    chip.left_top(),
                ];
                painter.extend(Shape::dashed_line(&around, stroke, dash, gap));
            } else {
                painter.rect_stroke(chip, 0, stroke, StrokeKind::Inside);
            }
            let start = chip.right_center() + vec2(BESIDE, -words.size().y / 2.0);
            painter.galley(start, words, look::ON_MAP);
        }
    }
}

#[cfg(test)]
mod tests;
