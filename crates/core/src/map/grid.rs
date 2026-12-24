use super::{Block, BlockId, BlockState, Label, Plate, PlateName, Sheet, Slot};

/// How far every sheet reaches along a row (D-70).
const SHEET_WIDTH: f64 = 800.0;

/// How far a sheet starts before its first Block (D-68). Its far edge is not moved for it.
const MARGIN: f64 = 10.0;

/// How much of a row no Block covers (D-70).
const ROW_GAP: f64 = 16.0;

/// The tangent of 50 degrees, the angle of the first camera. Written out, so that a sheet lies
/// at the same height on every machine.
const STEEPNESS: f64 = 1.191_753_592_594_21;

/// How far a sheet lies above the next, besides what its depth asks for (D-70).
const CLEARANCE: f64 = 70.0;

const LOWEST: f64 = 0.75;
const TALLEST: f64 = 30.0;

/// How the Blocks of one Plate stand (D-70).
struct Grid {
    columns: u32,
    row: f64,
    /// How much of a column no Block covers.
    column_gap: f64,
    /// How many lines make a Block one unit taller.
    lines_per_unit: f64,
}

impl Grid {
    fn of(plate: PlateName) -> Self {
        match plate {
            PlateName::Packages => Self {
                columns: 5,
                row: 90.0,
                column_gap: 10.0,
                lines_per_unit: 1000.0,
            },
            PlateName::Files => Self {
                columns: 3,
                row: 90.0,
                column_gap: 12.0,
                lines_per_unit: 40.0,
            },
            PlateName::Functions => Self {
                columns: 3,
                row: 122.0,
                column_gap: 12.0,
                lines_per_unit: 4.0,
            },
        }
    }

    fn column(&self) -> f64 {
        SHEET_WIDTH / f64::from(self.columns)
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
    let grid = Grid::of(on);
    let (column, row) = (slot.get() % grid.columns, slot.get() / grid.columns);
    Block {
        id: thing.id,
        parent: thing.parent,
        plate: on,
        x: f64::from(column) * grid.column(),
        y: f64::from(row) * grid.row,
        width: grid.column() - grid.column_gap,
        depth: grid.row - ROW_GAP,
        height: (thing.lines as f64 / grid.lines_per_unit).clamp(LOWEST, TALLEST),
        label: thing.label,
        state: thing.state,
    }
}

/// Fills the grid of a Plate in this order, and says how many rows that takes.
pub(super) fn fill(on: PlateName, things: Vec<Unplaced>) -> (Vec<Block>, u32) {
    let slots: Vec<Slot> = (0..).map(Slot::new).take(things.len()).collect();
    let rows = rows(on, slots.last());
    let placed = slots.into_iter().zip(things);
    (
        placed.map(|(slot, thing)| place(on, slot, thing)).collect(),
        rows,
    )
}

/// How many rows a Plate has down to its last slot. One that holds no Block has a row too.
pub(super) fn rows(on: PlateName, last: Option<&Slot>) -> u32 {
    last.map_or(1, |slot| slot.get() / Grid::of(on).columns + 1)
}

/// The three Plates with this many rows, from top to bottom. Each lies so far above the next that
/// it does not cover it for one who looks down at 50 degrees.
pub(super) fn plates(packages: u32, files: u32, functions: u32) -> Vec<Plate> {
    let depth = |of: PlateName, rows: u32| f64::from(rows) * Grid::of(of).row;
    let step = |depth: f64| depth * STEEPNESS + CLEARANCE;
    let plate = |name, depth, elevation| Plate {
        name,
        sheet: Sheet {
            x: -MARGIN,
            y: -MARGIN,
            width: SHEET_WIDTH,
            depth,
            elevation,
        },
    };

    let packages = depth(PlateName::Packages, packages);
    let files = depth(PlateName::Files, files);
    let functions = depth(PlateName::Functions, functions);
    let above_functions = step(files);
    let above_files = above_functions + step(packages);
    vec![
        plate(PlateName::Packages, packages, above_files),
        plate(PlateName::Files, files, above_functions),
        plate(PlateName::Functions, functions, 0.0),
    ]
}
