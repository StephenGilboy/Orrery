//! What is drawn on the floor in a Function: the arrows, and the symbols over them (D-138, D-174).

use service::api::inside::Change;
use service::world::Place;

use super::super::camera::{Lie, Point, rounded};
use super::super::parts::{Inside, Part, Shape};
use super::super::{looks, outline};
use super::{
    CHANGED_TOP_EDGE, Drawing, EDGE_FROM, Edge, LACKING, LEAST, Piece, TOP_EDGE, face, faded, sides,
};
use crate::look;

/// How wide an arrow is in units of the floor, and at least and at most in points.
const ARROW: f64 = 0.65;
const ARROWS: [f64; 2] = [1.5, 9.0];
/// How long its head is and how wide on each side, in widths of the arrow.
const HEAD: [f64; 2] = [2.4, 1.5];
/// How much of an arrow is there that leads to the next row.
const TO_NEXT_ROW: f64 = 0.45;
/// How far before a step an arrow ends: by this part of the step's depth, since its front corner
/// stands further to the left on screen, and by so many units of the floor. But never by more than
/// this part of the way there, or an arrow between many small steps would point backwards.
const BEFORE: [f64; 2] = [0.12, 0.3];
const MOST_BEFORE: f64 = 0.5;

impl Drawing<'_> {
    /// What is inside a Function, on its floor that lies so.
    pub(super) fn inside(&mut self, lie: Lie, inside: &Inside, there: f64) {
        let flow: Vec<_> = inside.flow(self.side).collect();
        for (from, to) in flow.iter().zip(flow.iter().skip(1)) {
            self.arrow(lie, from, to, there);
        }
        // They come from the back to the front, as D-147 wants it. Of many sheets each hides some of
        // the one behind it.
        for part in inside.parts(self.side) {
            self.part(lie, part, there);
        }
    }

    /// Whether what stands at this place is large enough on screen to be seen. Every part is wider
    /// there than it is deep.
    fn is_large_enough(&self, lie: Lie, place: Place) -> bool {
        let at = |part| lie.on_thing(self.pane, place, part, 0.0);
        at([0.0, 1.0])[1] - at([0.0, 0.0])[1] >= LEAST
    }

    fn part(&mut self, lie: Lie, part: &Part, there: f64) {
        let (shape, place) = (part.shape, part.place);
        if !self.is_large_enough(lie, place) {
            return;
        }
        let on = |corners: &[[f64; 2]], up| -> Vec<Point> {
            let corners = corners.iter();
            corners
                .map(|corner| lie.on_thing(self.pane, place, *corner, up))
                .collect()
        };
        let corners = outline::of_symbol(shape);
        let foot = corners.iter().map(|it| outline::at_foot(shape, *it));
        let foot: Vec<_> = foot.collect();
        let (low, top) = (on(&foot, 0.0), on(&corners, place.height));
        let silhouette = outline::around([low.clone(), top.clone()].concat());
        if outline::cut(silhouette.clone(), self.pane()).is_empty() {
            return;
        }
        let opening = (shape == Shape::Funnel).then(|| on(&outline::opening(), place.height));
        if part.is_lacking(self.side) {
            let edge = Edge {
                colour: look::CHANGED_EDGE,
                width: LACKING,
                is_dashed: true,
            };
            self.around(&top, &edge, there);
            if let Some(opening) = opening {
                self.around(&opening, &edge, there);
            }
        } else {
            let fill = looks::symbol(shape);
            let mut faces = sides(place, &corners, [&low, &top], fill, there);
            faces.push(face(&top, fill, there));
            if let Some(opening) = opening {
                faces.push(face(&opening, looks::opening(fill), there));
            }
            self.pieces.push(Piece::Solid {
                faces,
                silhouette: silhouette.iter().copied().map(rounded).collect(),
                edge: faded(looks::side(fill, 1.0), there),
            });
            let is_changed = part.change != Change::Same;
            let (colour, width) = if is_changed {
                (look::CHANGED_EDGE, CHANGED_TOP_EDGE)
            } else {
                (looks::edge(fill), TOP_EDGE)
            };
            if is_changed || place.width * lie.scale > EDGE_FROM {
                let edge = Edge {
                    colour,
                    width,
                    is_dashed: false,
                };
                self.around(&top, &edge, there);
            }
        }
    }

    /// An arrow on the floor from a step to what comes after it. In a row it leads from side to
    /// side, and to the next one from the front to the back.
    fn arrow(&mut self, lie: Lie, from: &Part, to: &Part, there: f64) {
        if !self.is_large_enough(lie, from.place) {
            return;
        }
        let at = |place, part| lie.on_thing(self.pane, place, part, 0.0);
        let is_next_row = to.shape != Shape::Sheet && to.place.y >= from.place.y + from.place.depth;
        let (ends, there) = if is_next_row {
            let ends = [at(from.place, [0.5, 1.0]), at(to.place, [0.5, 0.0])];
            (ends, there * TO_NEXT_ROW)
        } else {
            let start = outline::arrow_from(from.shape);
            let end = outline::arrow_to(to.shape);
            let [by_depth, always] = BEFORE;
            let way = to.place.x + end * to.place.width - from.place.x - start * from.place.width;
            let mut before = to.place;
            before.x -= (by_depth * before.depth + always).min(MOST_BEFORE * way);
            let ends = [at(from.place, [start, 0.5]), at(before, [end, 0.5])];
            (ends, there)
        };
        let [least, most] = ARROWS;
        let width = (ARROW * lie.scale).clamp(least, most);
        let [long, wide] = HEAD.map(|part| part * width);
        let Some((neck, head)) = head(ends, long, wide) else {
            return;
        };
        if let Some(line) = outline::cut_line([ends[0], neck], self.pane()) {
            self.pieces.push(Piece::Line {
                points: vec![line.map(rounded)],
                width: width as f32,
                colour: faded(looks::ARROW, there),
                is_dashed: false,
            });
        }
        self.flat(head.into(), looks::ARROW, there);
    }
}

/// Where the line of an arrow ends, and the corners of its head, clockwise from its point. The head
/// is never longer than the arrow. None for one without a length.
fn head([from, to]: [Point; 2], long: f64, wide: f64) -> Option<(Point, [Point; 3])> {
    let way = [to[0] - from[0], to[1] - from[1]];
    let length = way[0].hypot(way[1]);
    if length <= 0.0 {
        return None;
    }
    let part = (length / long).min(1.0);
    let [right, down] = way.map(|it| it / length * part);
    let neck = [to[0] - right * long, to[1] - down * long];
    let corners = [
        to,
        [neck[0] - down * wide, neck[1] + right * wide],
        [neck[0] + down * wide, neck[1] - right * wide],
    ];
    Some((neck, corners))
}
