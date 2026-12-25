//! The names on the map.

use egui::text::{LayoutJob, TextFormat};
use egui::{Align, Align2, Painter, Rect, Vec2, vec2};
use service::map::{Block, Scene};

use super::CurrentStep;
use super::camera::{Camera, elevation};
use super::looks::Look;
use super::marks;
use crate::look;

/// The sizes a label can have. They are few, since egui draws each letter once for every size
/// and keeps it (D-71).
const SIZES: [f32; 4] = [11.0, 10.0, 9.0, 8.0];
/// How high a line of a label is, in sizes of its letters.
const LINE: f32 = 1.1;

/// The name of each Plate, under the near end of its sheet's left edge.
pub(super) fn of_plates(painter: &Painter, scene: &Scene, camera: &Camera) {
    for plate in &scene.plates {
        let is_empty = scene.blocks.iter().all(|block| block.plate != plate.name);
        let name = plate.name.to_string().to_uppercase();
        let sheet = &plate.sheet;
        let corner = camera.project([sheet.x, sheet.y + sheet.depth, sheet.elevation]);
        painter.text(
            corner + vec2(2.0, 3.0),
            Align2::LEFT_TOP,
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

/// The label of each Block in the middle of its top, as large as it fits there. One that doesn't
/// fit at the smallest size is left out.
pub(super) fn of_blocks(painter: &Painter, scene: &Scene, camera: &Camera) {
    for block in &scene.blocks {
        let look = Look::of(block.state);
        let removed = (look == Look::Removed).then(|| "removed".to_owned());
        let lines = removed
            .into_iter()
            .chain(block.label.lines().map(marks::as_signs));
        let text = lines.collect::<Vec<_>>().join("\n");
        let room = room_on(block, scene, camera).shrink(look.outline().width);
        let laid_out = |size| {
            let format = TextFormat {
                line_height: Some(size * LINE),
                ..TextFormat::simple(look::code(size), look.text())
            };
            let mut job = LayoutJob::single_section(text.clone(), format);
            job.halign = Align::Center;
            painter.layout_job(job)
        };
        let fits = |size: Vec2| size.x <= room.width() && size.y <= room.height();
        let mut sizes = SIZES.into_iter().map(laid_out);
        if let Some(label) = sizes.find(|label| fits(label.size())) {
            let top = room.center() - vec2(0.0, label.size().y / 2.0);
            painter.galley(top, label, look.text());
        }
    }
}

/// A rectangle around the middle of a Block's top.
fn room_on(block: &Block, scene: &Scene, camera: &Camera) -> Rect {
    let z = elevation(scene, block) + block.height;
    let (x, y) = (block.x + block.width / 2.0, block.y + block.depth / 2.0);
    let middle = camera.project([x, y, z]);
    let [left, right] = [block.x, block.x + block.width].map(|x| camera.project([x, y, z]).x);
    let [back, front] = [block.y, block.y + block.depth].map(|y| camera.project([x, y, z]).y);
    Rect::from_center_size(middle, vec2(right - left, front - back))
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
