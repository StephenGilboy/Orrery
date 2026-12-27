//! What a File and a Function look like: a page with the sign of its Kind, and a block with an *f*
//! (D-129, D-146). They are drawn from points, so that they can lie on a slanted floor too.

use egui::{Color32, Pos2, Shape, Stroke, Vec2, pos2};
use service::api::FileStatus;
use service::map::{FunctionEdit, Kind};

use super::{FILE, FILE_CORNER, FUNCTION, SECONDARY_TEXT};

/// How wide and high a picture is in the numbers below, and beside a name in points too.
pub const SIZE: f32 = 16.0;

/// The page, from its first corner clockwise. The second and the third are the ends of the fold.
const PAGE: [[f32; 2]; 5] = [
    [2.5, 0.5],
    [9.5, 0.5],
    [13.5, 4.5],
    [13.5, 15.5],
    [2.5, 15.5],
];
/// The corner that is folded over.
const FOLD: [[f32; 2]; 3] = [[9.5, 0.5], [13.5, 4.5], [9.5, 4.5]];
/// How round the corners of the block are.
const ROUND: f32 = 3.0;
/// How long a dash of the outline is, and what is free after it.
const DASH: [f32; 2] = [3.0, 2.0];

/// The picture of one File or Function.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Picture {
    /// Of a File.
    Page {
        /// Which sign it has.
        kind: Kind,
        /// Whether the File is deleted.
        is_gone: bool,
    },
    /// Of a Function.
    Block {
        /// Whether the Function is removed.
        is_gone: bool,
    },
}

impl Picture {
    /// That of a File of this Kind to which this happened.
    pub fn of_file(kind: Kind, status: &FileStatus) -> Self {
        let is_gone = *status == FileStatus::Deleted;
        Self::Page { kind, is_gone }
    }

    /// That of a Function to which this happened.
    pub fn of_function(edit: FunctionEdit) -> Self {
        let is_gone = edit == FunctionEdit::Removed;
        Self::Block { is_gone }
    }

    /// What it is a picture of, for whoever can't see it.
    pub fn name(self) -> &'static str {
        match self {
            Self::Page { .. } => "file",
            Self::Block { .. } => "function",
        }
    }

    /// The sign in the picture alone, in this colour and in the same place: lines, a tick, `¶` or
    /// *f*. For something that has a body of its own.
    pub fn sign(self, corner: Pos2, right: Vec2, down: Vec2, color: Color32) -> Vec<Shape> {
        let on = Square::new(corner, right, down);
        match self {
            Self::Page { kind, .. } => on.sign(kind, color),
            Self::Block { .. } => on.letter(color).into(),
        }
    }

    /// The shapes of the picture with its first corner here, its upper edge along `right` and its
    /// left one along `down`. Lines are as thick as its upper edge is long for its size.
    pub fn shapes(self, corner: Pos2, right: Vec2, down: Vec2) -> Vec<Shape> {
        let on = Square::new(corner, right, down);
        match self {
            Self::Page { is_gone, .. } => {
                let mut shapes = on.body(&PAGE, FILE, Some(SECONDARY_TEXT), is_gone);
                let fold = if is_gone {
                    Color32::TRANSPARENT
                } else {
                    FILE_CORNER
                };
                let edge = on.stroke(1.0, SECONDARY_TEXT);
                shapes.push(Shape::convex_polygon(on.all(&FOLD), fold, edge));
                shapes.extend(self.sign(corner, right, down, SECONDARY_TEXT));
                shapes
            }
            Self::Block { is_gone } => {
                let (inset, letter) = if is_gone {
                    (0.5, FUNCTION)
                } else {
                    (0.0, Color32::WHITE)
                };
                let mut shapes = on.body(&rounded(inset), FUNCTION, None, is_gone);
                shapes.extend(self.sign(corner, right, down, letter));
                shapes
            }
        }
    }
}

/// Where a picture lies.
struct Square {
    corner: Pos2,
    /// One to the right in it, and one down.
    right: Vec2,
    down: Vec2,
}

impl Square {
    fn new(corner: Pos2, right: Vec2, down: Vec2) -> Self {
        Self {
            corner,
            right: right / SIZE,
            down: down / SIZE,
        }
    }

    fn all(&self, points: &[[f32; 2]]) -> Vec<Pos2> {
        let at = |[x, y]: &[f32; 2]| self.corner + *x * self.right + *y * self.down;
        points.iter().map(at).collect()
    }

    fn stroke(&self, width: f32, color: Color32) -> Stroke {
        Stroke::new(width * self.right.length(), color)
    }

    fn line(&self, points: &[[f32; 2]], width: f32, color: Color32) -> Shape {
        Shape::line(self.all(points), self.stroke(width, color))
    }

    /// What the picture stands on. If it is gone it has dashes in the colour of its edge, or of
    /// its fill if it has no other, and nothing in it.
    fn body(
        &self,
        outline: &[[f32; 2]],
        fill: Color32,
        edge: Option<Color32>,
        is_gone: bool,
    ) -> Vec<Shape> {
        let mut points = self.all(outline);
        if !is_gone {
            let edge = edge.map_or(Stroke::NONE, |color| self.stroke(1.0, color));
            return vec![Shape::convex_polygon(points, fill, edge)];
        }
        points.extend(points.first().copied());
        let [dash, free] = DASH.map(|length| length * self.right.length());
        let edge = self.stroke(1.0, edge.unwrap_or(fill));
        Shape::dashed_line(&points, edge, dash, free)
    }

    /// Lines for code, a tick for tests and `¶` for paper trail.
    fn sign(&self, kind: Kind, color: Color32) -> Vec<Shape> {
        let line = |points: &[[f32; 2]], width| self.line(points, width, color);
        match kind {
            Kind::Code => [(7.5, 11.0), (10.0, 11.0), (12.5, 9.0)]
                .map(|(y, end)| line(&[[5.0, y], [end, y]], 1.0))
                .into(),
            Kind::Tests => vec![line(&[[4.8, 9.8], [7.0, 12.2], [11.2, 7.2]], 1.6)],
            Kind::PaperTrail => {
                let bowl = curved([[8.0, 11.3], [4.6, 11.3], [4.6, 6.5], [8.0, 6.5]]);
                let bowl = self.all(&bowl);
                vec![
                    Shape::convex_polygon(bowl, color, Stroke::NONE),
                    line(&[[7.5, 7.0], [11.5, 7.0]], 1.1),
                    line(&[[8.0, 6.5], [8.0, 13.5]], 1.1),
                    line(&[[10.5, 6.5], [10.5, 13.5]], 1.1),
                ]
            }
        }
    }

    /// The *f*. It is no letter of a font, since the window has none in italics.
    fn letter(&self, color: Color32) -> [Shape; 2] {
        let hook = curved([[11.3, 3.9], [10.2, 3.0], [9.0, 3.4], [8.7, 4.9]]);
        let foot = curved([[7.3, 11.2], [7.0, 12.7], [5.9, 13.1], [4.8, 12.4]]);
        [
            self.line(&[hook, foot].concat(), 1.5, color),
            self.line(&[[5.9, 7.0], [10.6, 7.0]], 1.5, color),
        ]
    }
}

/// Points on the curve of Bézier from the first of these to the last.
fn curved([a, b, c, d]: [[f32; 2]; 4]) -> Vec<[f32; 2]> {
    let [a, b, c, d] = [a, b, c, d].map(|[x, y]| pos2(x, y));
    let at = |i: u8| {
        let t = f32::from(i) / 8.0;
        let [ab, bc, cd] = [a.lerp(b, t), b.lerp(c, t), c.lerp(d, t)];
        ab.lerp(bc, t).lerp(bc.lerp(cd, t), t).into()
    };
    (0..=8).map(at).collect()
}

/// The outline of the block, clockwise and so far from the edges of its square.
fn rounded(inset: f32) -> Vec<[f32; 2]> {
    let [near, far] = [inset, SIZE - inset];
    // How far the middle ones of the four points of a curve are from its corner.
    let bend = ROUND * 0.45;
    let corners = [
        [[near, near], [0.0, 1.0], [1.0, 0.0]],
        [[far, near], [-1.0, 0.0], [0.0, 1.0]],
        [[far, far], [0.0, -1.0], [-1.0, 0.0]],
        [[near, far], [1.0, 0.0], [0.0, -1.0]],
    ];
    let corner = |[[x, y], from, to]: [[f32; 2]; 3]| {
        let on = |[dx, dy]: [f32; 2], by: f32| [x + dx * by, y + dy * by];
        curved([on(from, ROUND), on(from, bend), on(to, bend), on(to, ROUND)])
    };
    corners.into_iter().flat_map(corner).collect()
}

#[cfg(test)]
mod tests;
