//! The names on the map.

use std::cell::LazyCell;
use std::sync::Arc;

use egui::emath::Rot2;
use egui::epaint::TextShape;
use egui::text::{LayoutJob, TextFormat};
use egui::{Align, Align2, Color32, Galley, Painter, Pos2, Rect, Shape, Stroke, Vec2, vec2};
use service::map::{Block, BlockId, Plate, Scene, Sheet};

use super::camera::{Camera, contains};
use super::front::Front;
use super::looks::{Look, NARROWER};
use super::picture::RING;
use super::step::InStep;
use super::{marks, words};
use crate::look;

/// The sizes a label can have. They are few, since egui draws each letter once for every size
/// and keeps it (D-71).
const SIZES: [f32; 7] = [22.0, 18.0, 14.0, 11.0, 10.0, 9.0, SMALLEST];
const SMALLEST: f32 = 8.0;
/// The largest that a label has while all of the map is in the pane. Zoomed in, it grows with the
/// map.
const LARGEST: f32 = 11.0;
/// How high a line of a label is, in sizes of its letters.
const LINE: f32 = 1.1;
/// No label is smaller. Where this has no room none is laid out, and most Blocks of a large map are
/// so small.
const LEAST: Vec2 = vec2(0.0, SMALLEST);

/// At how many points of each edge of the selected Block's top it is asked what is in front.
const EDGE: usize = 16;

/// Up to how many degrees to the side all names stay level. Turned letters are a little rougher.
const LEVEL: f64 = 5.0;

/// The sizes that the name of a Plate can have.
const PLATE_SIZES: [f32; 3] = [10.0, 9.0, 8.0];

/// The name of each Plate, under the near end of its sheet's left edge, or of the right one if
/// that is the lower one on screen. Where it would stand on a Block or on a higher Plate it goes
/// to the other end, and where it would there too it is left out (D-112).
pub(super) fn of_plates(
    painter: &Painter,
    scene: &Scene,
    camera: &Camera,
    front: &Front<'_>,
    zoom: f32,
) {
    // Zoomed in, a name that is partly out of the pane would change its size as the map moves.
    let sizes = if zoom > 1.0 {
        &PLATE_SIZES[..1]
    } else {
        &PLATE_SIZES[..]
    };
    let mut there: Vec<Rect> = Vec::new();
    for plate in &scene.plates {
        let is_empty = scene.blocks.iter().all(|block| block.plate != plate.name);
        let name = words::plate(plate.name, is_empty).to_uppercase();
        let is_right_lower = camera.turn() > LEVEL;
        let mut names = [is_right_lower, !is_right_lower]
            .into_iter()
            .map(|is_right| of_plate_at(painter, &name, sizes, &plate.sheet, camera, is_right));
        let free = names.find(|(place, _)| {
            !front.is_taken(plate, *place) && !there.iter().any(|other| other.intersects(*place))
        });
        if let Some((place, name)) = free {
            there.push(place);
            painter.galley(place.min, name, look::ON_MAP);
        }
    }
}

/// The name of a Plate at one near corner of its sheet, and its place. The letters are as large as
/// the pane has room for all of it there, or the first of these sizes (D-113).
fn of_plate_at(
    painter: &Painter,
    name: &str,
    sizes: &[f32],
    sheet: &Sheet,
    camera: &Camera,
    is_right: bool,
) -> (Rect, Arc<Galley>) {
    let (x, aside, align) = if is_right {
        (sheet.x + sheet.width, -2.0, Align2::RIGHT_TOP)
    } else {
        (sheet.x, 2.0, Align2::LEFT_TOP)
    };
    let corner = camera.project([x, sheet.y + sheet.depth, sheet.elevation]);
    let of_size = |size| {
        let name = painter.layout_no_wrap(name.to_owned(), look::text(size), look::ON_MAP);
        let place = align.anchor_size(corner + vec2(aside, 3.0), name.size());
        (place, name)
    };
    let pane = painter.clip_rect().x_range();
    let is_whole =
        |(place, _): &(Rect, _)| pane.contains(place.min.x) && pane.contains(place.max.x);
    let mut sizes = sizes.iter().map(|size| of_size(*size));
    sizes
        .find(is_whole)
        .unwrap_or_else(|| of_size(PLATE_SIZES[0]))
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

/// How wide the outline of each Block is, in the order of the Scene. That of changed code is
/// narrower where its name fits only then, or the word above it does (D-111). What stands in front of
/// the Block changes nothing (D-112).
pub(super) fn outlines(
    painter: &Painter,
    scene: &Scene,
    camera: &Camera,
    looks: &[Look],
) -> Vec<f32> {
    let width = |(block, look): (&Block, &Look)| {
        let width = look.outline().width;
        let top = Top::new(scene, camera, block);
        if !matches!(look, Look::Changed { .. })
            || !top.is_in(painter.clip_rect())
            || !top.has_room_for(LEAST, NARROWER)
        {
            return width;
        }
        // Where any size fits, the smallest does.
        let smallest = look
            .words()
            .flat_map(|word| labels(painter, block, word, look.text(), [SMALLEST]));
        let mut fitting = smallest.filter_map(|label| {
            let mut widths = [width, NARROWER].into_iter();
            widths.find(|border| top.has_room_for(label.size(), *border))
        });
        fitting.next().unwrap_or(width)
    };
    scene.blocks.iter().zip(looks).map(width).collect()
}

/// The label of each Block in the middle of its top, along its row, as large as it fits there
/// beside its outline. One that doesn't fit at the smallest size, or has something in front of
/// it, is left out.
pub(super) fn of_blocks(
    painter: &Painter,
    scene: &Scene,
    camera: &Camera,
    front: &Front<'_>,
    looks: &[Look],
    outlines: &[f32],
    zoom: f32,
) {
    for ((block, look), border) in scene.blocks.iter().zip(looks).zip(outlines) {
        let top = Top::new(scene, camera, block);
        if !top.is_in(painter.clip_rect()) || !top.has_room_for(LEAST, *border) {
            continue;
        }
        // Where the smallest letters have no room none have.
        let has_room = |word: &Option<&str>| {
            let mut smallest = labels(painter, block, *word, look.text(), [SMALLEST]);
            smallest.any(|label| top.has_room_for(label.size(), *border))
        };
        let nearby = LazyCell::new(|| front.within(Rect::from_points(&top.corners)));
        let is_seen = |size: Vec2| {
            // The end of a level name can be beside the top.
            let corners = top.around(size).into_iter();
            let mut corners = corners.filter(|corner| contains(&top.corners, *corner));
            corners.all(|corner| {
                let seen = nearby.block_at(corner);
                seen.is_some_and(|seen| seen.id == block.id)
            })
        };
        let sizes = SIZES.into_iter().filter(|size| *size <= LARGEST * zoom);
        let mut labels = look
            .words()
            .filter(has_room)
            .flat_map(|word| labels(painter, block, word, look.text(), sizes.clone()));
        let fits =
            |label: &Arc<Galley>| top.has_room_for(label.size(), *border) && is_seen(label.size());
        if let Some(label) = labels.find(fits) {
            let start = top.middle - top.along * vec2(0.0, label.size().y / 2.0);
            painter.add(TextShape::new(start, label, look.text()).with_angle(top.along.angle()));
        }
    }
}

/// The label of a Block in each of these sizes, with this word above its name.
fn labels(
    painter: &Painter,
    block: &Block,
    word: Option<&str>,
    colour: Color32,
    sizes: impl IntoIterator<Item = f32>,
) -> impl Iterator<Item = Arc<Galley>> {
    let word = word.map(str::to_owned);
    let lines = word
        .into_iter()
        .chain(block.label.lines().map(marks::as_signs));
    let text = lines.collect::<Vec<_>>().join("\n");
    sizes.into_iter().map(move |size| {
        let format = TextFormat {
            line_height: Some(size * LINE),
            ..TextFormat::simple(look::code(size), colour)
        };
        let mut job = LayoutJob::single_section(text.clone(), format);
        job.halign = Align::Center;
        painter.layout_job(job)
    })
}

/// The top of a Block on screen, as the place for its label.
struct Top {
    corners: [Pos2; 4],
    middle: Pos2,
    /// The way along its row.
    along: Rot2,
    is_level: bool,
}

impl Top {
    fn new(scene: &Scene, camera: &Camera, block: &Block) -> Self {
        let [corners, ..] = camera.faces(scene, block);
        let [_, right, _, left] = middles(&corners);
        let is_level = camera.turn().abs() <= LEVEL;
        Self {
            corners,
            middle: camera.middle_of(scene, block),
            along: if is_level {
                Rot2::IDENTITY
            } else {
                Rot2::from_angle((right - left).angle())
            },
            is_level,
        }
    }

    fn is_in(&self, pane: Rect) -> bool {
        pane.intersects(Rect::from_points(&self.corners))
    }

    /// The corners of a label of this size.
    fn around(&self, size: Vec2) -> [Pos2; 4] {
        [[-0.5, -0.5], [0.5, -0.5], [0.5, 0.5], [-0.5, 0.5]]
            .map(|[x, y]| self.middle + self.along * (size * vec2(x, y)))
    }

    /// Whether a label of this size fits inside an outline so wide.
    fn has_room_for(&self, size: Vec2, border: f32) -> bool {
        let size = size + Vec2::splat(2.0 * border);
        if self.is_level {
            // On the slanted top the ends of a long name can touch the outline.
            let [far, right, near, left] = middles(&self.corners);
            size.x <= right.x - left.x && size.y <= near.y - far.y
        } else {
            let mut corners = self.around(size).into_iter();
            corners.all(|corner| contains(&self.corners, corner))
        }
    }
}

/// The middles of the far, the right, the near and the left edge of a top.
fn middles(top: &[Pos2; 4]) -> [Pos2; 4] {
    [0, 1, 2, 3].map(|i| top[i] + (top[(i + 1) % 4] - top[i]) / 2.0)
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

/// How high the number of the Step is with its ground, and how wide at least.
const NUMBER: f32 = 14.0;

/// For how many Blocks at a time it is asked what is near them.
const TOGETHER: usize = 64;

/// What stands on a Block of the current Step, and where.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Mark {
    Number(Rect),
    Dot(Rect),
}

/// The number of the current Step on the corner of each of its Blocks, as the list of the Steps has
/// it, or a dot on a small one. That of the selected Block is drawn over the others.
pub(super) fn of_the_step(
    painter: &Painter,
    scene: &Scene,
    camera: &Camera,
    front: &Front<'_>,
    step: &InStep,
    selected: Option<&BlockId>,
) {
    let number =
        painter.layout_no_wrap(step.number.get().to_string(), look::text(10.0), look::PANE);
    let size = vec2((number.size().x + 7.0).max(NUMBER), NUMBER);
    let is_selected = |block: &Block| selected == Some(&block.id);
    let draw = |mark| match mark {
        Mark::Number(ground) => {
            painter.rect_filled(ground, NUMBER / 2.0, look::MAIN_BUTTON);
            let start = ground.center() - number.size() / 2.0;
            painter.galley(start, number.clone(), look::PANE);
        }
        Mark::Dot(ground) => {
            painter.rect_filled(ground, ground.width() / 2.0, look::MAIN_BUTTON);
        }
    };
    let blocks = scene.blocks.iter().filter(|block| step.has(block));
    let others: Vec<_> = blocks
        .clone()
        .filter(|block| !is_selected(block))
        .map(|block| (block, camera.outline_of(scene, block).expand(size.x)))
        .filter(|(_, around)| painter.clip_rect().intersects(*around))
        .collect();
    // Blocks that follow each other are near each other, so what can be in front of so many is
    // looked for once.
    for some in others.chunks(TOGETHER) {
        let around = some.iter().map(|(_, around)| *around);
        let nearby = front.within(around.fold(Rect::NOTHING, Rect::union));
        let marks = some
            .iter()
            .filter_map(|(block, _)| mark(scene, camera, &nearby, block, size, false));
        marks.for_each(draw);
    }
    for block in blocks.filter(|block| is_selected(block)) {
        mark(scene, camera, front, block, size, true).map(draw);
    }
}

/// The number of this size on the far left corner of a Block, or a dot on its top where an edge of
/// that is shorter than the number is high, or else the numbers of small Blocks would hide them.
/// There is none where that corner is behind something or it would stand on a higher Plate. The
/// selected Block always has its number (D-116).
fn mark(
    scene: &Scene,
    camera: &Camera,
    front: &Front<'_>,
    block: &Block,
    size: Vec2,
    is_selected: bool,
) -> Option<Mark> {
    let [top, ..] = camera.faces(scene, block);
    let corner = top[0];
    let number = Rect::from_min_size(corner - vec2(3.0, 5.0), size);
    if is_selected {
        return Some(Mark::Number(number));
    }
    let edges = [top[1] - corner, top[3] - corner];
    let shorter = edges[0].length().min(edges[1].length());
    let mark = if shorter < NUMBER {
        // Along the edges, since right and down of the corner can be beside a turned top.
        let way = (edges[0].normalized() + edges[1].normalized()) * shorter / 2.0;
        let place = Rect::from_center_size(corner + way, Vec2::splat(shorter));
        Mark::Dot(place)
    } else {
        Mark::Number(number)
    };
    let (Mark::Number(place) | Mark::Dot(place)) = mark;
    let nearby = front.within(place.union(Rect::from_min_max(corner, corner)));
    // A little inside, since on its edge a top can't be told from what is beside it.
    let seen = nearby.block_at(corner + 0.02 * (camera.middle_of(scene, block) - corner));
    let mut plates = scene.plates.iter();
    let plate = plates.find(|plate| plate.name == block.plate)?;
    let is_there =
        seen.is_some_and(|seen| seen.id == block.id) && !is_on_a_higher_one(&nearby, plate, place);
    is_there.then_some(mark)
}

#[cfg(test)]
mod tests;
