//! What is drawn on the floor in a Function: the arrows, the symbols over them, and over those the
//! lines of what is used (D-138, D-174).

use std::f64::consts::TAU;

use egui::{Rect, vec2};
use service::api::inside::{CanEnd, Change};
use service::world::{Place, Presence, Rectangle};

use super::super::camera::{Lie, Point, openness, rounded};
use super::super::names::{Named, NamedPart, Of, Top};
use super::super::parts::{Band, Floor, MOST_LINES, Part, Shape, Spot, Used};
use super::super::things::{Holds, Stands};
use super::super::{looks, outline, words};
use super::{
    AROUND_SELECTED, Answer, CHANGED_FLOOR_EDGE, CHANGED_TOP_EDGE, Drawing, EDGE_FROM, Edge,
    FLOOR_EDGE, Hit, LACKING, LEAST, Piece, SELECTED_EDGE, TOP_EDGE, There, corners, face, faded,
    sides,
};
use crate::look;

/// How much is there of what has nothing to do with the value that is followed.
const FAINT: f64 = 0.22;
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
/// How large half of the sign of an end is, as a part of the step's depth, from how many points of
/// width on it is there, and of how many corners it is made.
const END: f64 = 0.27;
const LEAST_END: f64 = 5.0;
const CORNERS_OF_END: u32 = 24;
/// How wide the line of the ring is, and with what is dark at both sides of it. On the light tops of
/// loops and decisions it couldn't be seen alone.
const RING: f32 = 1.6;
const AROUND_RING: f32 = 4.0;
/// Half of its bar, in halves of the sign.
const BAR: [f64; 2] = [0.62, 0.2];
/// How far it goes straight up at both ends, as a part of the way between them, and in how many
/// pieces it is drawn.
const BOW: f64 = 0.4;
const PIECES: usize = 24;
/// What stays free around a band, in units of the floor.
const BETWEEN_BANDS: f64 = 0.6;
/// What stays free beside what a band is for.
const IN_BAND: f32 = 1.0;

/// Where a floor is that parts stand on.
#[derive(Clone, Copy)]
struct Around<'a> {
    lie: Lie,
    /// How many things it is in, if it is on the way to the camera.
    depth: Option<usize>,
    function: Stands<'a>,
    floor: &'a Floor,
}

impl<'a> Drawing<'a> {
    /// What is inside a Function or a step, on its floor that lies so.
    pub(super) fn inside(
        &mut self,
        lie: Lie,
        depth: Option<usize>,
        function: Stands<'a>,
        floor: &'a Floor,
        there: There,
    ) {
        let around = Around {
            lie,
            depth,
            function,
            floor,
        };
        let open = floor.parts.iter().filter(|part| part.opens.is_some());
        let open = open.map(|part| openness(lie.size(self.pane, part.place)));
        let calm = 1.0 - 0.7 * open.fold(0.0, f64::max);
        // In a decision a step reaches over the front of the one behind it, and would lie over all
        // that you see further in there.
        let covers = |part: &Part| part.opens.is_some() && lie.covers(self.pane, part.place);
        if let Some(number) = floor.parts.iter().position(covers) {
            return self.part(around, number, there, calm);
        }
        let beside = There {
            things: there.things * calm,
            names: there.names * calm,
        };
        for band in &floor.bands {
            self.band(lie, floor, band, beside);
        }
        for [from, to] in floor.arrows(self.side) {
            let there = there.things * calm * self.lit(floor, from).min(self.lit(floor, to));
            if let (Some(from), Some(to)) = (floor.parts.get(from), floor.parts.get(to)) {
                self.arrow(lie, from, to, there);
            }
        }
        // They come from the back to the front, as D-147 wants it. Of many sheets each hides some of
        // the one behind it.
        for number in 0..floor.parts.len() {
            self.part(around, number, there, calm);
        }
        self.uses(lie, floor, there.things * calm);
    }

    /// A piece of a diamond's floor, and what it is for.
    fn band(&mut self, lie: Lie, floor: &Floor, band: &Band, there: There) {
        let on_screen = |at: Rectangle| {
            let corners = corners(at.x, at.y, at.width, at.depth);
            corners.map(|[x, y]| lie.at(self.pane, [x, y, 0.0]))
        };
        let Rectangle { x, y, width, depth } = band.rectangle;
        let ground = on_screen(Rectangle {
            x: x + BETWEEN_BANDS,
            y: y + BETWEEN_BANDS,
            width: width - 2.0 * BETWEEN_BANDS,
            depth: depth - 2.0 * BETWEEN_BANDS,
        });
        let is_lacking = band.is_lacking(self.side);
        if !is_lacking {
            self.flat(ground.into(), looks::BAND, there.things);
        }
        if band.is_changed() {
            let edge = Edge {
                colour: look::CHANGED_EDGE,
                width: if is_lacking {
                    LACKING
                } else {
                    CHANGED_FLOOR_EDGE
                },
                is_dashed: is_lacking,
            };
            self.around(&ground, &edge, there.things);
        }
        // It has all the ground before the first step, or the whole band if there is none. The floor
        // leans, so the upright part of that begins at the back.
        let [back_left, _, front_right, _] = ground;
        let steps = floor.parts.get(band.parts.clone()).unwrap_or_default();
        let begins = steps
            .iter()
            .map(|part| lie.on_thing(self.pane, part.place, [0.0, 1.0], 0.0)[0]);
        let end = begins.fold(front_right[0], f64::min);
        let place = Rect::from_min_max(rounded(back_left), rounded([end, front_right[1]]));
        let place = place.shrink2(vec2(IN_BAND, 0.0)).intersect(self.pane.rect);
        if there.names > 0.0 && place.is_positive() {
            let (name, more) = words::band(band, self.side);
            self.answers.push(Answer {
                name,
                more,
                place,
                there: there.names,
            });
        }
    }

    /// Whether what stands at this place is large enough on screen to be seen. Every part is wider
    /// there than it is deep.
    fn is_large_enough(&self, lie: Lie, place: Place) -> bool {
        let at = |part| lie.on_thing(self.pane, place, part, 0.0);
        at([0.0, 1.0])[1] - at([0.0, 0.0])[1] >= LEAST
    }

    /// Whether a part is a step that has nothing to do with the value that is followed (D-184).
    fn is_faint(&self, floor: &Floor, number: usize) -> bool {
        let following = self.following.filter(|it| it.function == floor.on.thing);
        let step = following.and_then(|it| Some((it, floor.step_at(number)?)));
        step.is_some_and(|(following, step)| following.faint.contains(&step))
    }

    /// How much is there of a part while a value is followed.
    fn lit(&self, floor: &Floor, number: usize) -> f64 {
        if self.is_faint(floor, number) {
            FAINT
        } else {
            1.0
        }
    }

    /// Until it is half open you see its solid, and then the floor in it, as with the things of the
    /// World (D-150).
    fn part(&mut self, around: Around<'a>, number: usize, all: There, calm: f64) {
        let Around {
            lie,
            function,
            floor,
            ..
        } = around;
        let Some(part) = floor.parts.get(number) else {
            return;
        };
        let inside = self.map.floor_of(part);
        let open = inside.map_or(0.0, |_| openness(lie.size(self.pane, part.place)));
        let beside = if open > 0.0 { 1.0 } else { calm };
        let is_faint = self.is_faint(floor, number);
        let lit = self.lit(floor, number);
        let There {
            things: there,
            names,
        } = There {
            things: all.things * lit * beside * (1.0 - open),
            names: all.names * lit * beside * (1.0 - 2.0 * open).max(0.0),
        };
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
        let ground = self.on_ground(lie, place);
        let is_in_pane = |of: &[Point]| !outline::cut(of.to_vec(), self.pane()).is_empty();
        if !is_in_pane(&silhouette) && !(open > 0.0 && is_in_pane(&ground)) {
            return;
        }
        let spot = Spot::Part(floor.on.clone(), number);
        let is_solid = open < 0.5;
        if let Some(inside) = inside.filter(|_| open > 0.0) {
            if !is_solid {
                self.hits.push(Hit {
                    of: spot.clone(),
                    outline: ground.clone(),
                });
            }
            let hits = self.hits.len();
            self.open_part(around, part, inside, open, all);
            if is_solid {
                self.hits.truncate(hits);
            }
        }
        if open >= 1.0 {
            self.mark_part(&spot, &ground);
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
            let fill = looks::symbol(part, self.side);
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
        if let Some(end) = part.ends(self.side) {
            self.end(lie, place, end, there);
        }
        let on_top = (shape == Shape::Sheet)
            .then(|| <[Point; 4]>::try_from(top.as_slice()).ok())
            .flatten();
        let on_top = on_top.map(|corners| Top {
            corners,
            colour: if is_lacking { look::ON_MAP } else { look::TEXT },
        });
        let seen = if is_lacking { top } else { silhouette };
        self.mark_part(&spot, if is_solid { &seen } else { &ground });
        self.name(Named {
            of: Of::Part(NamedPart {
                on: &floor.on,
                number,
                part,
                side: self.side,
            }),
            at: on(&[[0.5, 1.0]], 0.0).first().copied().unwrap_or_default(),
            width: place.width * lie.scale,
            there: names,
            top: on_top,
            is_faint,
        });
        if is_solid {
            // The name of a step that belongs to the value can stand over one that doesn't.
            if !is_faint {
                self.solids.push(seen.clone());
            }
            self.hits.push(Hit {
                of: spot.clone(),
                outline: seen,
            });
        }
        let there = all.things * lit * beside * (1.0 - 2.0 * open);
        if part.has_pin() && there > 0.0 {
            self.pin_on_part(lie, function, (spot, part), there);
        }
    }

    /// The sign on the top of a step in which the call can end: a disc with a bar. If that is so only
    /// further in, it is a ring (D-203).
    fn end(&mut self, lie: Lie, place: Place, end: CanEnd, there: f64) {
        let [wide, deep] = [place.width, place.depth].map(|side| END * place.depth / side);
        let on = |right: f64, down: f64| {
            let at = [0.5 + right * wide, 0.5 + down * deep];
            lie.on_thing(self.pane, place, at, place.height)
        };
        if on(1.0, 0.0)[0] - on(-1.0, 0.0)[0] < LEAST_END {
            return;
        }
        let round = (0..CORNERS_OF_END).map(|corner| {
            let turn = f64::from(corner) / f64::from(CORNERS_OF_END) * TAU;
            on(turn.cos(), turn.sin())
        });
        let round: Vec<_> = round.collect();
        match end {
            CanEnd::Here => {
                let [long, high] = BAR;
                let bar = [[-long, -high], [long, -high], [long, high], [-long, high]];
                let bar = bar.map(|[right, down]| on(right, down));
                self.flat(round, looks::END, there);
                self.flat(bar.into(), looks::BAR, there);
            }
            CanEnd::Inside => {
                for (colour, width) in [(looks::BAR, AROUND_RING), (looks::END, RING)] {
                    let edge = Edge {
                        colour,
                        width,
                        is_dashed: false,
                    };
                    self.around(&round, &edge, there);
                }
            }
        }
    }

    /// The line around the selected part.
    fn mark_part(&mut self, spot: &Spot, seen: &[Point]) {
        if self.spot == Some(spot) {
            let edge = Edge {
                colour: look::SELECTED,
                width: SELECTED_EDGE,
                is_dashed: false,
            };
            self.around(&outline::grown(seen, AROUND_SELECTED), &edge, 1.0);
        }
    }

    /// The floor in a step, which is so far open, and what stands on it.
    fn open_part(
        &mut self,
        around: Around<'a>,
        part: &'a Part,
        floor: &'a Floor,
        open: f64,
        there: There,
    ) {
        let Around {
            lie,
            depth,
            function,
            ..
        } = around;
        let is_lacking = part.is_lacking(self.side);
        let is_changed = part.change != Change::Same;
        let shown = there.things * (3.0 * open).min(1.0);
        let fill = (!is_lacking).then(|| looks::floor_in(part, self.side));
        let edge = Edge {
            colour: if is_changed {
                look::CHANGED_EDGE
            } else {
                look::SHEET_EDGE
            },
            width: if is_changed {
                CHANGED_FLOOR_EDGE
            } else {
                FLOOR_EDGE
            },
            is_dashed: is_lacking,
        };
        self.ground(lie, part.place, fill, &edge, shown);
        let there = There {
            things: there.things * (1.7 * open - 0.3).clamp(0.0, 1.0),
            names: there.names * (2.0 * open - 1.0).max(0.0),
        };
        if there.things > 0.0 {
            let (lie, depth) = self.way.into(lie, depth, Holds::Step(part, floor));
            self.inside(lie, depth, function, floor, there);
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
    fn uses(&mut self, lie: Lie, floor: &Floor, there: f64) {
        // Once you are in a step you see what is inside it, and no longer its top.
        let is_closed = |number: usize| {
            let part = floor.parts.get(number);
            part.is_some_and(|part| {
                part.opens.is_none() || openness(lie.size(self.pane, part.place)) < 0.5
            })
        };
        let number = |spot: Option<&Spot>| match spot {
            Some(Spot::Part(on, number)) if *on == floor.on && is_closed(*number) => Some(*number),
            _ => None,
        };
        let (selected, hovered) = (number(self.spot), number(self.hovered));
        let uses = |part: Option<usize>| {
            let part = part.into_iter();
            part.flat_map(|part| floor.uses(self.side, part))
        };
        let others = uses(hovered).filter(|it| selected.is_none_or(|part| !it.touches(part)));
        let shown: Vec<_> = uses(selected).chain(others).take(MOST_LINES).collect();
        let parts = &floor.parts;
        for used in shown {
            if let (Some(from), Some(to)) = (parts.get(used.from), parts.get(used.to)) {
                let there = there * self.lit(floor, used.from).min(self.lit(floor, used.to));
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
