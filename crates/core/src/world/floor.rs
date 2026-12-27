use crate::map::Slot;

/// How wide every floor is, in units of its own.
pub const FLOOR_WIDTH: f64 = 100.0;
/// How deep every floor is.
pub const FLOOR_DEPTH: f64 = 60.0;

/// How far a floor lies in from the left and the back edge of its thing, as a part of that side.
const INSET: f64 = 0.015;
/// How large a floor is, as a part of its thing.
const SIZE: f64 = 0.97;

/// The columns and rows of the System's floor while no slot is past them. A larger floor has the
/// same number of times as many of both.
const COLUMNS: u32 = 5;
const ROWS: u32 = 3;
const CELLS: u32 = COLUMNS * ROWS;
/// How wide and deep a cell is with that many.
const CELL: f64 = 20.0;
/// How far a cube stands from the left and the back of its cell, and how large it is.
const LEFT: f64 = 2.5;
const BEHIND: f64 = 6.0;
const CUBE_WIDTH: f64 = 15.0;
const CUBE_DEPTH: f64 = 9.0;
const LOWEST_CUBE: f64 = 1.2;
/// What the largest group is higher by.
const HIGHER: f64 = 3.3;

/// Where a thing stands on the floor of what it is in. `x` goes to the right from the left edge
/// and `y` to the front from the back edge.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place {
    /// Its left edge.
    pub x: f64,
    /// Its back edge.
    pub y: f64,
    /// How far it reaches to the right.
    pub width: f64,
    /// How far it reaches to the front.
    pub depth: f64,
    /// How high it is.
    pub height: f64,
}

/// Where the floor in a thing lies on the floor the thing stands on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Floor {
    /// Its left edge.
    pub x: f64,
    /// Its back edge.
    pub y: f64,
    /// How long one unit of it is there.
    pub scale: f64,
}

impl Place {
    /// The floor that shows when the thing is open.
    pub fn floor(self) -> Floor {
        Floor {
            x: self.x + INSET * self.width,
            y: self.y + INSET * self.depth,
            scale: SIZE * self.width / FLOOR_WIDTH,
        }
    }
}

/// How many times as many columns and rows the System's floor needs for this slot.
pub(super) fn times(slot: Slot) -> u32 {
    (slot.get() / CELLS).isqrt() + 1
}

/// The place of a group on the System's floor, which has `times` as many columns and rows. Its
/// lines are given as a share of those of the largest group.
pub(super) fn cube(slot: Slot, times: u32, share: f64) -> Place {
    let (column, row) = cell(slot);
    let smaller = |length: f64| length / f64::from(times);
    Place {
        x: smaller(f64::from(column) * CELL + LEFT),
        y: smaller(f64::from(row) * CELL + BEHIND),
        width: smaller(CUBE_WIDTH),
        depth: smaller(CUBE_DEPTH),
        height: smaller(LOWEST_CUBE + HIGHER * share),
    }
}

/// The column and row of a slot, the same on every floor that has it. The slots of the next
/// smaller floor are in the back left corner. Those after them fill the cells to its right, row
/// by row, and then the whole rows in front of it.
fn cell(slot: Slot) -> (u32, u32) {
    let smaller = times(slot) - 1;
    let after = slot.get() - CELLS * smaller * smaller;
    let to_the_right = CELLS * smaller;
    if after < to_the_right {
        return (COLUMNS * smaller + after % COLUMNS, after / COLUMNS);
    }
    let after = after - to_the_right;
    let columns = COLUMNS * (smaller + 1);
    (after % columns, ROWS * smaller + after / columns)
}
