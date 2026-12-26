//! What is in front where one part of the map covers another (D-86).

use egui::{Pos2, Rect};
use service::map::{Block, Plate, Scene};

use super::camera::{Camera, Point, overlap};

/// The sheets and Blocks of a Scene as a camera sees them.
pub(super) struct Front<'a> {
    scene: &'a Scene,
    camera: &'a Camera,
    parts: Vec<Part<'a>>,
}

/// A sheet, or a Block on it.
#[derive(Clone, Copy)]
struct Part<'a> {
    plate: &'a Plate,
    block: Option<&'a Block>,
    corner: Point,
    size: Point,
    /// Around it on screen.
    outline: Rect,
}

impl<'a> Front<'a> {
    pub(super) fn new(scene: &'a Scene, camera: &'a Camera) -> Self {
        let part = |plate: &'a Plate, block: Option<&'a Block>| {
            let sheet = &plate.sheet;
            let (x, y, size) = match block {
                Some(block) => (block.x, block.y, [block.width, block.depth, block.height]),
                None => (sheet.x, sheet.y, [sheet.width, sheet.depth, 0.0]),
            };
            let corner = [x, y, sheet.elevation];
            Part {
                plate,
                block,
                corner,
                size,
                outline: camera.outline(corner, size),
            }
        };
        let blocks = scene.blocks.iter().filter_map(|block| {
            let plate = scene
                .plates
                .iter()
                .find(|plate| plate.name == block.plate)?;
            Some(part(plate, Some(block)))
        });
        let sheets = scene.plates.iter().map(|plate| part(plate, None));
        Self {
            scene,
            camera,
            parts: blocks.chain(sheets).collect(),
        }
    }

    /// The same, but only what can be in this part of the screen.
    pub(super) fn within(&self, area: Rect) -> Self {
        let parts = self
            .parts
            .iter()
            .filter(|part| part.outline.intersects(area));
        Self {
            scene: self.scene,
            camera: self.camera,
            parts: parts.copied().collect(),
        }
    }

    /// The Block that is seen at this point of the screen.
    pub(super) fn block_at(&self, at: Pos2) -> Option<&'a Block> {
        self.part_at(at)?.block
    }

    /// Whether a Plate that lies higher than this one, or a Block on it, is seen at this point.
    pub(super) fn is_a_higher_plate_at(&self, plate: &Plate, at: Pos2) -> bool {
        let seen = self.part_at(at);
        seen.is_some_and(|seen| seen.plate.sheet.elevation > plate.sheet.elevation)
    }

    /// Whether what is written here for this Plate would lie on a Block or on a higher Plate. That
    /// goes by their outlines, so also where a sheet hides the Block (D-113).
    pub(super) fn is_taken(&self, plate: &Plate, place: Rect) -> bool {
        let text = [
            place.left_top(),
            place.right_top(),
            place.right_bottom(),
            place.left_bottom(),
        ];
        let mut near = self
            .parts
            .iter()
            .filter(|part| part.outline.intersects(place));
        near.any(|part| match part.block {
            Some(block) => {
                let faces = self.camera.faces(self.scene, block);
                faces.iter().any(|face| overlap(&text, face))
            }
            None => {
                let sheet = &part.plate.sheet;
                sheet.elevation > plate.sheet.elevation && overlap(&text, &self.camera.sheet(sheet))
            }
        })
    }

    /// The first part that a line from the eye through this point meets.
    fn part_at(&self, at: Pos2) -> Option<&Part<'a>> {
        let (eye, way) = (self.camera.eye(), self.camera.way_to(at));
        let near = self.parts.iter().filter(|part| part.outline.contains(at));
        let met = near.filter_map(|part| Some((part.is_met_after(eye, way)?, part)));
        met.min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, part)| part)
    }
}

impl Part<'_> {
    /// How far along this way from the eye the part begins, if the way leads through it.
    fn is_met_after(&self, eye: Point, way: Point) -> Option<f64> {
        let ends = [0, 1, 2].map(|axis| {
            let end = |at: f64| (at - eye[axis]) / way[axis];
            let one = end(self.corner[axis]);
            let other = end(self.corner[axis] + self.size[axis]);
            [one.min(other), one.max(other)]
        });
        let comes_in = ends
            .iter()
            .fold(f64::NEG_INFINITY, |last, end| last.max(end[0]));
        let goes_out = ends
            .iter()
            .fold(f64::INFINITY, |first, end| first.min(end[1]));
        (comes_in <= goes_out).then_some(comes_in)
    }
}

#[cfg(test)]
mod tests;
