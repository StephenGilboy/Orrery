//! What is drawn on the floor in a Function: the arrows, the symbols over them, and over those the
//! lines of what is used (D-138, D-174).

use service::api::inside::Change;
use service::world::{Place, Presence};

use super::super::camera::{Lie, Point, rounded};
use super::super::names::{Named, NamedPart, Of};
use super::super::parts::{Inside, MOST_LINES, Part, Shape, Spot, Used};
use super::super::things::Stands;
use super::super::{looks, outline};
use super::{
    AROUND_SELECTED, CHANGED_TOP_EDGE, Drawing, EDGE_FROM, Edge, Hit, LACKING, LEAST, Piece,
    SELECTED_EDGE, TOP_EDGE, There, face, faded, sides,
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
/// How wide a line of what is used is, and how long its head is and how wide on each side.
const LINE: f32 = 2.0;
const HEAD_OF_LINE: [f64; 2] = [9.0, 4.0];
/// How far it goes straight up at both ends, as a part of the way between them, and in how many
/// pieces it is drawn.
const BOW: f64 = 0.4;
const PIECES: usize = 24;

impl<'a> Drawing<'a> {
    /// What is inside a Function, on its floor that lies so.
    pub(super) fn inside(&mut self, lie: Lie, of: Stands<'a>, inside: &'a Inside, there: There) {
        let flow: Vec<_> = inside.flow(self.side).collect();
        for (from, to) in flow.iter().zip(flow.iter().skip(1)) {
            self.arrow(lie, from, to, there.things);
        }
        // They come from the back to the front, as D-147 wants it. Of many sheets each hides some of
        // the one behind it.
        for (number, part) in inside.parts(self.side).iter().enumerate() {
            self.part(lie, of, (number, part), there);
        }
        self.uses(lie, of, inside, there.things);
    }

    /// Whether what stands at this place is large enough on screen to be seen. Every part is wider
    /// there than it is deep.
    fn is_large_enough(&self, lie: Lie, place: Place) -> bool {
        let at = |part| lie.on_thing(self.pane, place, part, 0.0);
        at([0.0, 1.0])[1] - at([0.0, 0.0])[1] >= LEAST
    }

    fn part(&mut self, lie: Lie, of: Stands<'a>, (number, part): (usize, &'a Part), there: There) {
        let There {
            things: there,
            names,
        } = there;
        let (shape, place) = (part.kind.shape(), part.place);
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
        let is_lacking = part.is_lacking(self.side);
        if is_lacking {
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
        let seen = if is_lacking { top } else { silhouette };
        let spot = Spot::Part(of.thing().id.clone(), number);
        if self.spot == Some(&spot) {
            let edge = Edge {
                colour: look::SELECTED,
                width: SELECTED_EDGE,
                is_dashed: false,
            };
            self.around(&outline::grown(&seen, AROUND_SELECTED), &edge, there);
        }
        self.name(Named {
            of: Of::Part(NamedPart {
                function: &of.thing().id,
                number,
                part,
                side: self.side,
            }),
            at: on(&[[0.5, 1.0]], 0.0).first().copied().unwrap_or_default(),
            width: place.width * lie.scale,
            there: names,
        });
        self.solids.push(seen.clone());
        self.hits.push(Hit {
            of: spot.clone(),
            outline: seen,
        });
        if part.has_pin() {
            self.pin_on_part(lie, of, (spot, part), there);
        }
    }

    fn pin_on_part(&mut self, lie: Lie, of: Stands<'_>, (spot, part): (Spot, &Part), there: f64) {
        let (thing, place) = (of.thing(), part.place);
        let on_top = |at| lie.on_thing(self.pane, place, at, place.height);
        let size = [
            place.width * lie.scale,
            on_top([0.0, 1.0])[1] - on_top([0.0, 0.0])[1],
        ];
        let foot = on_top(outline::foot_of_pin(part.kind.shape()));
        let pin = self.pins.on_part(&thing.id, &thing.steps, foot, size);
        self.pin(spot, pin, there);
    }

    /// The lines to and from the selected part, and then those of the one under the pointer.
    fn uses(&mut self, lie: Lie, of: Stands<'_>, inside: &Inside, there: f64) {
        let number = |spot: Option<&Spot>| match spot {
            Some(Spot::Part(function, number)) if *function == of.thing().id => Some(*number),
            _ => None,
        };
        let (selected, hovered) = (number(self.spot), number(self.hovered));
        let uses = |part: Option<usize>| {
            let part = part.into_iter();
            part.flat_map(|part| inside.uses(self.side, part))
        };
        let others = uses(hovered).filter(|it| selected.is_none_or(|part| !it.touches(part)));
        let shown: Vec<_> = uses(selected).chain(others).take(MOST_LINES).collect();
        let parts = inside.parts(self.side);
        for used in shown {
            if let (Some(from), Some(to)) = (parts.get(used.from), parts.get(used.to)) {
                self.used(lie, used, [from.place, to.place], there);
            }
        }
    }

    /// One of them, from the top of one part to that of the other, over all that is between.
    fn used(&mut self, lie: Lie, used: Used, ends: [Place; 2], there: f64) {
        let colour = match used.presence {
            Presence::InBoth => look::SELECTED,
            Presence::OnlyBase | Presence::OnlyHead => look::CHANGED_EDGE,
        };
        let [from, to] = ends.map(|at| lie.on_thing(self.pane, at, [0.5, 0.5], at.height));
        let up = BOW * (to[0] - from[0]).hypot(to[1] - from[1]);
        let above = |[x, y]: Point| [x, y - up];
        let [long, wide] = HEAD_OF_LINE;
        // It comes from straight above.
        let Some((neck, head)) = head([above(to), to], long, wide) else {
            return;
        };
        let points: Vec<_> = (0..=PIECES)
            .map(|piece| {
                let part = piece as f64 / PIECES as f64;
                bow([from, above(from), above(to), neck], part)
            })
            .collect();
        let pane = self.pane();
        let pieces = points.iter().zip(points.iter().skip(1));
        let pieces = pieces.filter_map(|(from, to)| outline::cut_line([*from, *to], pane));
        self.pieces.push(Piece::Line {
            points: pieces.map(|piece| piece.map(rounded)).collect(),
            width: LINE,
            colour: faded(colour, there),
            is_dashed: false,
        });
        self.flat(head.into(), colour, there);
    }

    /// An arrow on the floor from a step to what comes after it. In a row it leads from side to
    /// side, and to the next one from the front to the back.
    fn arrow(&mut self, lie: Lie, from: &Part, to: &Part, there: f64) {
        if !self.is_large_enough(lie, from.place) {
            return;
        }
        let at = |place, part| lie.on_thing(self.pane, place, part, 0.0);
        let is_next_row =
            to.kind.shape() != Shape::Sheet && to.place.y >= from.place.y + from.place.depth;
        let (ends, there) = if is_next_row {
            let ends = [at(from.place, [0.5, 1.0]), at(to.place, [0.5, 0.0])];
            (ends, there * TO_NEXT_ROW)
        } else {
            let start = outline::arrow_from(from.kind.shape());
            let end = outline::arrow_to(to.kind.shape());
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
/// is never longer than the arrow. None for one too short to be seen.
fn head([from, to]: [Point; 2], long: f64, wide: f64) -> Option<(Point, [Point; 3])> {
    let way = [to[0] - from[0], to[1] - from[1]];
    let length = way[0].hypot(way[1]);
    if length < LEAST {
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

/// The point at this part of the way along the curve that leaves the first point towards the second
/// and comes to the last from the third (Bézier).
fn bow([a, b, c, d]: [Point; 4], part: f64) -> Point {
    let left = 1.0 - part;
    [0, 1].map(|axis| {
        left.powi(3) * a[axis]
            + 3.0 * left.powi(2) * part * b[axis]
            + 3.0 * left * part.powi(2) * c[axis]
            + part.powi(3) * d[axis]
    })
}
