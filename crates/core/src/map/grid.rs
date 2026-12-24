use super::{Block, BlockId, BlockState, Label, PlateName, Sheet, Slot};

// The grid of D-51.
const COLUMNS: u32 = 8;
const COLUMN: f64 = 160.0;
const ROW: f64 = 100.0;
const WIDTH: f64 = 140.0;
const DEPTH: f64 = 80.0;

/// How far a sheet reaches beyond the Blocks at its edge: half the gap between two (D-68).
const MARGIN: f64 = 10.0;

const LOWEST: f64 = 3.0;
const TALLEST: f64 = 120.0;

impl PlateName {
    /// How high its sheet lies (D-51).
    fn elevation(self) -> f64 {
        match self {
            Self::Packages => 400.0,
            Self::Files => 200.0,
            Self::Functions => 0.0,
        }
    }

    /// How many lines make a Block one unit taller (D-34).
    fn lines_per_unit(self) -> f64 {
        match self {
            Self::Packages => 250.0,
            Self::Files => 10.0,
            Self::Functions => 1.0,
        }
    }
}

/// A thing that is drawn, before it has a place.
pub(super) struct Unplaced {
    pub(super) id: BlockId,
    pub(super) parent: Option<BlockId>,
    pub(super) lines: u64,
    pub(super) label: Label,
    pub(super) state: BlockState,
}

/// Stands it in a slot of a Plate.
pub(super) fn place(on: PlateName, slot: Slot, thing: Unplaced) -> Block {
    let column = slot.get() % COLUMNS;
    Block {
        id: thing.id,
        parent: thing.parent,
        plate: on,
        x: f64::from(column) * COLUMN,
        y: f64::from(row(slot)) * ROW,
        width: WIDTH,
        depth: DEPTH,
        height: (thing.lines as f64 / on.lines_per_unit()).clamp(LOWEST, TALLEST),
        label: thing.label,
        state: thing.state,
    }
}

/// Fills the grid of a Plate in this order, and says how many rows that takes.
pub(super) fn fill(on: PlateName, things: Vec<Unplaced>) -> (Vec<Block>, u32) {
    let slots: Vec<Slot> = (0..).map(Slot::new).take(things.len()).collect();
    let rows = rows(slots.last());
    let placed = slots.into_iter().zip(things);
    (
        placed.map(|(slot, thing)| place(on, slot, thing)).collect(),
        rows,
    )
}

/// How many rows there are down to the last slot.
pub(super) fn rows(last: Option<&Slot>) -> u32 {
    last.map_or(0, |slot| row(*slot) + 1)
}

fn row(slot: Slot) -> u32 {
    slot.get() / COLUMNS
}

/// The sheet of a Plate with this many rows.
pub(super) fn sheet(of: PlateName, rows: u32) -> Sheet {
    Sheet {
        x: -MARGIN,
        y: -MARGIN,
        width: f64::from(COLUMNS) * COLUMN,
        depth: f64::from(rows) * ROW,
        elevation: of.elevation(),
    }
}
