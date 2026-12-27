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

/// What the areas of a group share.
const SHARED: Rectangle = Rectangle {
    x: 1.0,
    y: 1.0,
    width: 98.0,
    depth: 58.0,
};
/// An area weighs at least one part in this many of all of them.
const LEAST_PART: u64 = 10;
/// A step to the front is this much of one to the right on screen (D-138).
const FLATTER: f64 = 0.8;
/// How far an area lies in from the edges of its share.
const AROUND_AREA: f64 = 0.3;
/// How far the Files lie in from the edges of their share, and at the back, for its name.
const AROUND_FILES: f64 = 1.0;
const FOR_NAME: f64 = 4.0;
/// The most that any of these takes of a side.
const MOST_OF_SIDE: f64 = 0.2;

/// How wide a thing in a row is, as a part of the largest square that all of them have room for.
const THING: f64 = 0.78;
/// How deep it is, as a part of its width.
const DEEP: f64 = 0.6;
/// The most that a cell in a row is wider than its thing.
const WIDEST_CELL: f64 = 1.6;
const WIDEST_FILE: f64 = 20.0;
/// How high a File is, as a part of its width.
const FILE_HEIGHT: f64 = 0.03;

/// Where the Functions of a File stand on its floor.
const FUNCTIONS: Rectangle = Rectangle {
    x: 1.0,
    y: 2.0,
    width: 98.0,
    depth: 56.0,
};
const WIDEST_FUNCTION: f64 = 17.0;
/// How high a Function is, as a part of its width, and how much is added to that for a long one.
const LOWEST_FUNCTION: f64 = 0.06;
const LONGER: f64 = 0.14;
/// With so many lines a Function is as high as one gets.
const LONG: f64 = 80.0;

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

/// A flat piece of a floor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rectangle {
    /// Its left edge.
    pub x: f64,
    /// Its back edge.
    pub y: f64,
    /// How far it reaches to the right.
    pub width: f64,
    /// How far it reaches to the front.
    pub depth: f64,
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

/// What one Package has of the floor of its group.
pub(super) struct Room {
    /// The ground with its name. None if it is the only Package.
    pub(super) area: Option<Rectangle>,
    /// Where its Files stand.
    pub(super) files: Rectangle,
}

/// Shares the floor of a group among its Packages, by how many Files of each are drawn.
pub(super) fn areas(files: &[usize]) -> Vec<Room> {
    if files.len() < 2 {
        let room = |_| Room {
            area: None,
            files: inside(SHARED, AROUND_FILES, AROUND_FILES),
        };
        return files.iter().map(room).collect();
    }
    let numbers: Vec<u64> = files.iter().map(|count| *count as u64 + 1).collect();
    let all: u64 = numbers.iter().sum();
    // Ten times what it is, so that the least is a whole number too.
    let weigh = |number: &u64| (number * LEAST_PART).max(all);
    let weights: Vec<u64> = numbers.iter().map(weigh).collect();
    let mut shares = Vec::with_capacity(files.len());
    share(&weights, SHARED, &mut shares);
    let room = |share| Room {
        area: Some(inside(share, AROUND_AREA, AROUND_AREA)),
        files: inside(share, AROUND_FILES, FOR_NAME),
    };
    shares.into_iter().map(room).collect()
}

/// What is left of a share after so much at its left, right and front edge, and at the back.
fn inside(share: Rectangle, around: f64, behind: f64) -> Rectangle {
    let beside = around.min(share.width * MOST_OF_SIDE);
    let in_front = around.min(share.depth * MOST_OF_SIDE);
    let behind = behind.min(share.depth * MOST_OF_SIDE);
    Rectangle {
        x: share.x + beside,
        y: share.y + behind,
        width: share.width - 2.0 * beside,
        depth: share.depth - behind - in_front,
    }
}

/// Cuts a rectangle in two where the halves of the list weigh most alike, and each of them again,
/// until every one has its own.
///
/// No weight is less than a tenth of all, so this goes about as deep as the list has digits in
/// base two.
fn share(weights: &[u64], on: Rectangle, shares: &mut Vec<Rectangle>) {
    if weights.len() < 2 {
        shares.extend(weights.iter().map(|_| on));
        return;
    }
    let all: u64 = weights.iter().sum();
    let mut before = 0;
    let halves = weights.iter().zip(1..weights.len()).map(|(weight, end)| {
        before += weight;
        (before.abs_diff(all - before), end, before)
    });
    // The first of two that are equally near.
    let Some((_, end, before)) = halves.min_by_key(|(apart, ..)| *apart) else {
        return;
    };
    let part = before as f64 / all as f64;
    let (mut one, mut other) = (on, on);
    if on.width * FLATTER > on.depth {
        one.width = on.width * part;
        other.x += one.width;
        other.width -= one.width;
    } else {
        one.depth = on.depth * part;
        other.y += one.depth;
        other.depth -= one.depth;
    }
    let (first, rest) = weights.split_at(end);
    share(first, one, shares);
    share(rest, other, shares);
}

/// The places of the Files of one Package, in their order.
pub(super) fn file_places(count: usize, on: Rectangle) -> impl Iterator<Item = Place> {
    in_rows(count, on, WIDEST_FILE).map(|on| standing(on, FILE_HEIGHT))
}

/// The places of the Functions of a File, by how many lines each has, in their order.
pub(super) fn function_places(lines: &[u64]) -> impl Iterator<Item = Place> {
    let rectangles = in_rows(lines.len(), FUNCTIONS, WIDEST_FUNCTION);
    rectangles.zip(lines).map(|(on, lines)| {
        let long = (*lines as f64 / LONG).min(1.0);
        standing(on, LOWEST_FUNCTION + LONGER * long)
    })
}

/// A thing on this piece of a floor, so high as a part of its width.
fn standing(on: Rectangle, height: f64) -> Place {
    let Rectangle { x, y, width, depth } = on;
    Place {
        x,
        y,
        width,
        depth,
        height: height * width,
    }
}

/// Things of one size in rows, as large as they fit but no wider than this. Each stands in the
/// middle of its cell, at the back; the room in front of it is for its name.
fn in_rows(count: usize, on: Rectangle, widest: f64) -> impl Iterator<Item = Rectangle> {
    let square = |columns: usize| {
        let rows = count.div_ceil(columns);
        (on.width / columns as f64).min(on.depth / rows as f64)
    };
    let mut best = (1, square(1));
    for columns in 2..=count {
        let square = square(columns);
        // The smallest number of columns of several that are as good.
        if square > best.1 {
            best = (columns, square);
        }
    }
    let (columns, square) = best;
    let width = (THING * square).min(widest);
    let cell_width = (on.width / columns as f64).min(WIDEST_CELL * width);
    let cell_depth = on.depth / count.div_ceil(columns) as f64;
    (0..count).map(move |at| Rectangle {
        x: on.x + (at % columns) as f64 * cell_width + (cell_width - width) / 2.0,
        y: on.y + (at / columns) as f64 * cell_depth,
        width,
        depth: DEEP * width,
    })
}
