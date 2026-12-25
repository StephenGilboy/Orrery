//! What the looks of the Blocks mean, above the map.

use egui::{Align2, Painter, Rect, Shape, Stroke, StrokeKind, vec2};

use super::looks::Look;
use crate::look;

const LOOKS: [(Look, &str); 5] = [
    (Look::Changed, "code changed"),
    (Look::Tests, "tests changed"),
    (Look::PaperTrail, "paper trail"),
    (Look::Removed, "removed"),
    (Look::Untouched, "untouched"),
];

pub(super) fn draw(painter: &Painter, room: Rect) {
    let mut left = room.left() + 16.0;
    for (look, words) in LOOKS {
        let middle = egui::pos2(left + 6.0, room.center().y);
        let chip = Rect::from_center_size(middle, vec2(12.0, 12.0));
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
        let text = painter.text(
            chip.right_center() + vec2(6.0, 0.0),
            Align2::LEFT_CENTER,
            words,
            look::text(12.0),
            look::ON_MAP,
        );
        left = text.right() + 14.0;
    }
}
