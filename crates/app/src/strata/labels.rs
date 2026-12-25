//! The names on the map.

use std::cell::LazyCell;
use std::collections::BTreeSet;

use egui::emath::Rot2;
use egui::epaint::TextShape;
use egui::text::{LayoutJob, TextFormat};
use egui::{Align, Align2, Painter, Rect, Shape, Stroke, Vec2, vec2};
use service::map::{Block, BlockId, Plate, Scene};

use super::CurrentStep;
use super::camera::{Camera, contains};
use super::front::Front;
use super::looks::Look;
use super::marks;
use super::picture::RING;
use crate::look;

/// The sizes a label can have. They are few, since egui draws each letter once for every size
/// and keeps it (D-71).
const SIZES: [f32; 7] = [22.0, 18.0, 14.0, 11.0, 10.0, 9.0, 8.0];
/// The largest that a label has while all of the map is in the pane. Zoomed in, it grows with the
/// map.
const LARGEST: f32 = 11.0;
/// How high a line of a label is, in sizes of its letters.
const LINE: f32 = 1.1;

/// At how many points of each edge of the selected Block's top it is asked what is in front.
const EDGE: usize = 16;

/// Up to how many degrees to the side all names stay level. Turned letters are a little rougher.
const LEVEL: f64 = 5.0;

/// The name of each Plate, under the near end of its sheet's left edge. Under the right one, if
/// that is the lower one on screen.
pub(super) fn of_plates(painter: &Painter, scene: &Scene, camera: &Camera, front: &Front<'_>) {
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
        let name = if is_empty {
            format!("{name}: NONE")
        } else {
            name
        };
        let name = painter.layout_no_wrap(name, look::text(10.0), look::ON_MAP);
        let place = align.anchor_size(corner + vec2(aside, 3.0), name.size());
        if !is_on_a_higher_one(front, plate, place) {
            painter.galley(place.min, name, look::ON_MAP);
        }
    }
}

/// Whether any end of what is written for this Plate would stand on a Plate that is in front of it.
fn is_on_a_higher_one(front: &Front<'_>, plate: &Plate, place: Rect) -> bool {
    let ends = [
        place.left_top(),
        place.right_top(),
        place.right_bottom(),
        place.left_bottom(),
    ];
    ends.iter().any(|at| front.is_a_higher_plate_at(plate, *at))
}

/// The label of each Block in the middle of its top, along its row, as large as it fits there. One
/// that doesn't fit at the smallest size, or has something in front of it, is left out.
pub(super) fn of_blocks(
    painter: &Painter,
    scene: &Scene,
    camera: &Camera,
    front: &Front<'_>,
    hidden: &BTreeSet<BlockId>,
    zoom: f32,
) {
    let sizes = SIZES.into_iter().filter(|size| *size <= LARGEST * zoom);
    for block in &scene.blocks {
        let [top, ..] = camera.faces(scene, block);
        if !painter.clip_rect().intersects(Rect::from_points(&top)) {
            continue;
        }
        let look = Look::of(block, hidden);
        let word = look.word().map(str::to_owned);
        let lines = word
            .into_iter()
            .chain(block.label.lines().map(marks::as_signs));
        let text = lines.collect::<Vec<_>>().join("\n");
        let border = look.outline().width;
        let [far, right, near, left] =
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
        let corners = |size: Vec2| {
            [[-0.5, -0.5], [0.5, -0.5], [0.5, 0.5], [-0.5, 0.5]]
                .map(|[x, y]| middle + along * (size * vec2(x, y)))
        };
        let fits = |size: Vec2| {
            let size = size + Vec2::splat(2.0 * border);
            if is_level {
                // On the slanted top the ends of a long name can touch the outline.
                size.x <= right.x - left.x && size.y <= near.y - far.y
            } else {
                corners(size).iter().all(|corner| contains(&top, *corner))
            }
        };
        let nearby = LazyCell::new(|| front.within(Rect::from_points(&top)));
        let is_seen = |size: Vec2| {
            // The end of a level name can be beside the top.
            let corners = corners(size)
                .into_iter()
                .filter(|corner| contains(&top, *corner));
            let mut seen = corners.map(|corner| nearby.block_at(corner));
            seen.all(|seen| seen.is_some_and(|seen| seen.id == block.id))
        };
        let mut sizes = sizes.clone().map(laid_out);
        if let Some(label) = sizes.find(|label| fits(label.size()) && is_seen(label.size())) {
            let start = middle - along * vec2(0.0, label.size().y / 2.0);
            painter.add(TextShape::new(start, label, look.text()).with_angle(along.angle()));
        }
    }
}

/// The line around the selected Block once more, where something in front of the Block hides a part
/// of its top.
pub(super) fn of_the_selected(
    painter: &Painter,
    scene: &Scene,
    camera: &Camera,
    front: &Front<'_>,
    block: &Block,
) {
    let [top, ..] = camera.faces(scene, block);
    let middle = camera.middle_of(scene, block);
    // A little inside, since on its edge a top can't be told from what is beside it.
    let inside = top.map(|corner| corner + 0.02 * (middle - corner));
    // What is in front can hide the middle of an edge and none of its ends.
    let mut edges = (0..4).flat_map(|i| {
        let way = inside[(i + 1) % 4] - inside[i];
        (0..EDGE).map(move |step| inside[i] + way * (step as f32 / EDGE as f32))
    });
    let nearby = front.within(Rect::from_points(&top));
    let is_hidden = |at| nearby.block_at(at).is_none_or(|seen| seen.id != block.id);
    if edges.any(is_hidden) {
        painter.add(Shape::closed_line(
            top.to_vec(),
            Stroke::new(RING, look::SELECTED),
        ));
    }
}

/// The number of the current Step on the corner of each of its Files Blocks, as the list of the
/// Steps has it. It is left out where it would stand on a higher Plate, unless the File is the
/// selected one.
pub(super) fn of_the_step(
    painter: &Painter,
    scene: &Scene,
    camera: &Camera,
    front: &Front<'_>,
    step: &CurrentStep,
    selected: Option<&BlockId>,
) {
    let blocks = scene.blocks.iter();
    for block in blocks.filter(|block| step.files.contains(&block.id)) {
        let [top, ..] = camera.faces(scene, block);
        let number =
            painter.layout_no_wrap(step.number.get().to_string(), look::text(10.0), look::PANE);
        let size = vec2(number.size().x + 7.0, 14.0).max(vec2(14.0, 14.0));
        let chip = Rect::from_min_size(top[0] - vec2(3.0, 5.0), size);
        let is_selected = selected == Some(&block.id);
        let plate = scene.plates.iter().find(|plate| plate.name == block.plate);
        if !is_selected && plate.is_some_and(|plate| is_on_a_higher_one(front, plate, chip)) {
            continue;
        }
        painter.rect_filled(chip, 7, look::MAIN_BUTTON);
        painter.galley(chip.center() - number.size() / 2.0, number, look::PANE);
    }
}

#[cfg(test)]
mod tests;
