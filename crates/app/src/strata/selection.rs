//! Which Block is selected, and which one a key takes it to (D-54, D-85).

use std::cmp::Ordering;

use service::map::{Block, BlockId, BlockState, PackageState, PlateName, Scene};

/// Where a key takes the selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Way {
    Left,
    Right,
    Up,
    Down,
    PlateAbove,
    PlateBelow,
}

/// The selected Block, by its id, and the one last selected on each Plate.
#[derive(Debug, Default)]
pub(super) struct Selection {
    selected: Option<BlockId>,
    last: Vec<(PlateName, BlockId)>,
}

impl Selection {
    pub(super) fn id(&self) -> Option<&BlockId> {
        self.selected.as_ref()
    }

    pub(super) fn select(&mut self, block: &Block) {
        self.last.retain(|(plate, _)| *plate != block.plate);
        self.last.push((block.plate, block.id.clone()));
        self.selected = Some(block.id.clone());
    }

    /// To the first of these Files Blocks, which are the ones of the current Step in the order of
    /// the diff, or to the first Packages Block if none of them is on the map. It stays if it is
    /// on one of them or on a Function of one.
    pub(super) fn start(&mut self, scene: &Scene, of_the_step: &[BlockId]) {
        let find = |id: &BlockId| scene.blocks.iter().find(|block| block.id == *id);
        let selected = self.id().and_then(find);
        if selected.is_some_and(|block| {
            let its = [Some(&block.id), block.parent.as_ref()];
            its.into_iter().flatten().any(|id| of_the_step.contains(id))
        }) {
            return;
        }
        let mut blocks = scene.blocks.iter();
        let first = of_the_step.iter().find_map(find);
        let first = first.or_else(|| blocks.find(|block| block.plate == PlateName::Packages));
        match first {
            Some(block) => self.select(block),
            None => self.selected = None,
        }
    }

    /// Goes there, and gives whether it did. It stays where it is if there is no Block that way.
    pub(super) fn go(&mut self, scene: &Scene, way: Way) -> bool {
        let from = scene
            .blocks
            .iter()
            .find(|block| Some(&block.id) == self.id());
        let to = from.and_then(|from| match way {
            Way::PlateAbove | Way::PlateBelow => self.on_the_next_plate(scene, from, way),
            _ => beside(scene, from, way),
        });
        if let Some(block) = to {
            self.select(block);
        }
        to.is_some()
    }

    /// The Block last selected on the next Plate that has any, else its first Changed Block, else
    /// its first.
    fn on_the_next_plate<'a>(&self, scene: &'a Scene, from: &Block, way: Way) -> Option<&'a Block> {
        let mut names: Vec<_> = scene.plates.iter().map(|plate| plate.name).collect();
        if way == Way::PlateAbove {
            names.reverse();
        }
        let blocks_of = |name| scene.blocks.iter().filter(move |block| block.plate == name);
        let mut beyond = names.into_iter().skip_while(|name| *name != from.plate);
        let name = beyond
            .nth(0)
            .and_then(|_| beyond.find(|name| blocks_of(*name).next().is_some()))?;
        let last = self.last.iter().find(|(plate, _)| *plate == name);
        let last = last.and_then(|(_, id)| blocks_of(name).find(|block| block.id == *id));
        last.or_else(|| blocks_of(name).find(|block| is_changed(block)))
            .or_else(|| blocks_of(name).next())
    }
}

fn is_changed(block: &Block) -> bool {
    block.state != BlockState::Package(PackageState::Untouched)
}

/// The next Block of its row, or the nearest one of the nearest row that has any.
fn beside<'a>(scene: &'a Scene, from: &Block, way: Way) -> Option<&'a Block> {
    let along = |block: &Block| block.x - from.x;
    let across = |block: &Block| block.y - from.y;
    let blocks = scene
        .blocks
        .iter()
        .filter(|block| block.plate == from.plate);
    let nearest = |a: f64, b: f64| a.abs().total_cmp(&b.abs());
    match way {
        Way::Left | Way::Right => blocks
            .filter(|block| across(block) == 0.0)
            .filter(|block| (along(block) > 0.0) == (way == Way::Right) && along(block) != 0.0)
            .min_by(|a, b| nearest(along(a), along(b))),
        _ => blocks
            .filter(|block| (across(block) > 0.0) == (way == Way::Down) && across(block) != 0.0)
            .min_by(|a, b| {
                // The left one of two that are as near.
                nearest(across(a), across(b))
                    .then_with(|| nearly(along(a), along(b)))
                    .then_with(|| along(a).total_cmp(&along(b)))
            }),
    }
}

/// Compares how far away two are, with no difference where only the rounding makes one.
fn nearly(a: f64, b: f64) -> Ordering {
    let by = a.abs() - b.abs();
    if by.abs() < 1e-6 {
        Ordering::Equal
    } else {
        by.total_cmp(&0.0)
    }
}

#[cfg(test)]
mod tests;
