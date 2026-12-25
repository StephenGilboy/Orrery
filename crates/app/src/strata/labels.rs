//! The names on the map.

use egui::emath::Rot2;
use egui::epaint::TextShape;
use egui::text::{LayoutJob, TextFormat};
use egui::{Align, Align2, Painter, Rect, Vec2, vec2};
use service::map::Scene;

use super::CurrentStep;
use super::camera::{Camera, contains};
use super::looks::Look;
use super::marks;
use crate::look;

/// The sizes a label can have. They are few, since egui draws each letter once for every size
/// and keeps it (D-71).
const SIZES: [f32; 4] = [11.0, 10.0, 9.0, 8.0];
/// How high a line of a label is, in sizes of its letters.
const LINE: f32 = 1.1;

/// Up to how many degrees to the side all names stay level. Turned letters are a little rougher.
const LEVEL: f64 = 5.0;

/// The name of each Plate, under the near end of its sheet's left edge. Under the right one, if
/// that is the lower one on screen.
pub(super) fn of_plates(painter: &Painter, scene: &Scene, camera: &Camera) {
    for plate in &scene.plates {
        let is_empty = scene.blocks.iter().all(|block| block.plate != plate.name);
        let name = plate.name.to_string().to_uppercase();
        let sheet = &plate.sheet;
        let (x, aside, align) = if camera.turn() > LEVEL {
            (sheet.x + sheet.width, -2.0, Align2::RIGHT_TOP)
        } else {
            (sheet.x, 2.0, Align2::LEFT_TOP)
        };
        let corner = camera.project([x, sheet.y + sheet.depth, sheet.elevation]);
        painter.text(
            corner + vec2(aside, 3.0),
            align,
            if is_empty {
                format!("{name}: NONE")
            } else {
                name
            },
            look::text(10.0),
            look::ON_MAP,
        );
    }
}

/// The label of each Block in the middle of its top, along its row, as large as it fits there. One
/// that doesn't fit at the smallest size is left out.
pub(super) fn of_blocks(painter: &Painter, scene: &Scene, camera: &Camera) {
    for block in &scene.blocks {
        let look = Look::of(block.state);
        let removed = (look == Look::Removed).then(|| "removed".to_owned());
        let lines = removed
            .into_iter()
            .chain(block.label.lines().map(marks::as_signs));
        let text = lines.collect::<Vec<_>>().join("\n");
        let border = look.outline().width;
        let [top, ..] = camera.faces(scene, block);
        let [back, right, front, left] =
            [0, 1, 2, 3].map(|i| top[i] + (top[(i + 1) % 4] - top[i]) / 2.0);
        let middle = camera.middle_of(scene, block);
        let is_level = camera.turn().abs() <= LEVEL;
        let along = if is_level {
            Rot2::IDENTITY
        } else {
            Rot2::from_angle((right - left).angle())
        };
        let laid_out = |size| {
            let format = TextFormat {
                line_height: Some(size * LINE),
                ..TextFormat::simple(look::code(size), look.text())
            };
            let mut job = LayoutJob::single_section(text.clone(), format);
            job.halign = Align::Center;
            painter.layout_job(job)
        };
        let fits = |size: Vec2| {
            let size = size + Vec2::splat(2.0 * border);
            if is_level {
                // On the slanted top the ends of a long name can touch the outline.
                size.x <= right.x - left.x && size.y <= front.y - back.y
            } else {
                let corners = [[-0.5, -0.5], [0.5, -0.5], [0.5, 0.5], [-0.5, 0.5]];
                let mut corners = corners
                    .map(|[x, y]| middle + along * (size * vec2(x, y)))
                    .into_iter();
                corners.all(|corner| contains(&top, corner))
            }
        };
        let mut sizes = SIZES.into_iter().map(laid_out);
        if let Some(label) = sizes.find(|label| fits(label.size())) {
            let start = middle - along * vec2(0.0, label.size().y / 2.0);
            painter.add(TextShape::new(start, label, look.text()).with_angle(along.angle()));
        }
    }
}

/// The number of the current Step on the corner of each of its Files Blocks, as the list of the
/// Steps has it.
pub(super) fn of_the_step(painter: &Painter, scene: &Scene, camera: &Camera, step: &CurrentStep) {
    let blocks = scene.blocks.iter();
    for block in blocks.filter(|block| step.files.contains(&block.id)) {
        let [top, ..] = camera.faces(scene, block);
        let number =
            painter.layout_no_wrap(step.number.get().to_string(), look::text(10.0), look::PANE);
        let size = vec2(number.size().x + 7.0, 14.0).max(vec2(14.0, 14.0));
        let chip = Rect::from_min_size(top[0] - vec2(3.0, 5.0), size);
        painter.rect_filled(chip, 7, look::MAIN_BUTTON);
        painter.galley(chip.center() - number.size() / 2.0, number, look::PANE);
    }
}

#[cfg(test)]
mod tests;
