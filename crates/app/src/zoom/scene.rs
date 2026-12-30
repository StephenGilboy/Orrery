//! What is drawn, as a list in the order it is drawn in (D-147). It knows nothing of how it gets to
//! the screen: that is [`super::paint`] alone.

mod inside;

use egui::text::LayoutJob;
use egui::{Color32, Pos2, Rect, Vec2};
use service::api::StepNumber;
use service::api::queries::Side;
use service::world::{Area, BlockId, Changed, Place};

use super::camera::{Lie, Pane, Point, SYSTEM, openness, rounded};
use super::following::Following;
use super::here::Way;
use super::names::{Named, Of};
use super::parts::{Floor, Spot};
use super::pins::{Pin, Pins};
use super::things::{Holds, Map, Stands, back_to_front, on_the_system};
use super::words::Also;
use super::{looks, outline, words};
use crate::look;
use crate::look::pictures::Picture;

/// The line around a floor, and around one in a thing whose code changed.
const FLOOR_EDGE: f32 = 1.2;
const CHANGED_FLOOR_EDGE: f32 = 2.0;
/// The line around a top, and around one whose code changed.
const TOP_EDGE: f32 = 0.8;
const CHANGED_TOP_EDGE: f32 = 2.5;
/// The dashed line around what the shown Commit lacks.
const LACKING: f32 = 1.5;
/// The line around the selected thing, and how far from it that runs: a sheet is as pale as it.
const SELECTED_EDGE: f32 = 2.0;
const AROUND_SELECTED: f64 = 3.0;
/// A top narrower than this has no edge, unless its code changed.
const EDGE_FROM: f64 = 14.0;
/// A sheet narrower than this has no fold.
const FOLD_FROM: f64 = 16.0;
/// A top narrower than this has no sign.
const SIGN_FROM: f64 = 16.0;
/// How large the square is that a sign is drawn in, as a part of its top's depth, and how far down
/// in it the sign has its middle, which lies on that of the top: for a File, and for a Function.
const SIGN_OF_FILE: [f64; 2] = [1.3, 0.61];
const SIGN_OF_FUNCTION: [f64; 2] = [1.1, 0.5];
/// What is narrower isn't drawn.
const LEAST: f64 = 1.0;
/// What is so far outside the pane is cut off. It is more than any line is wide.
const BEYOND: f32 = 8.0;

/// One thing after another, each over those before it. All colours have been faded.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Piece {
    /// A flat area without dents.
    Flat { outline: Vec<Pos2>, fill: Color32 },
    /// The sides and the top of a solid, which touch each other and have no gap between them.
    Solid {
        faces: Vec<Face>,
        /// Around all of them.
        silhouette: Vec<Pos2>,
        /// The colour of the silhouette's edge.
        edge: Color32,
    },
    /// Lines from point to point.
    Line {
        points: Vec<[Pos2; 2]>,
        width: f32,
        colour: Color32,
        is_dashed: bool,
    },
    /// A line around an area.
    Around {
        points: Vec<Pos2>,
        width: f32,
        colour: Color32,
    },
    /// The sign of a File or a Function, in a square that lies on its top.
    Sign {
        of: Picture,
        corner: Pos2,
        right: Vec2,
        down: Vec2,
        colour: Color32,
    },
    /// A pin, and how much of it is there.
    Pin { pin: Pin, there: f32 },
    /// What the name of the selected thing stands on.
    Ground(Rect),
    /// One row of a name from its upper left corner, or all of the line on an empty floor from the
    /// middle of its upper edge.
    Text { at: Pos2, job: LayoutJob },
}

/// One face of a solid.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Face {
    pub(super) outline: Vec<Pos2>,
    pub(super) fill: Color32,
}

/// What is drawn, but for the names.
pub(super) struct Scene<'a> {
    /// Of what it is.
    pub(super) map: Map<'a>,
    pub(super) pieces: Vec<Piece>,
    /// What can have a name, from the back to the front.
    pub(super) named: Vec<Named<'a>>,
    /// The selected thing or part, if any of it is there.
    pub(super) selected: Option<Named<'a>>,
    /// The outlines of the solids that a name keeps off: those that are more there than not.
    pub(super) solids: Vec<Vec<Point>>,
    /// The open floors with nothing on them.
    pub(super) empty: Vec<Empty>,
    /// What the bands of the open diamonds are for.
    pub(super) answers: Vec<Answer>,
    /// What can be clicked, in the order it is drawn in.
    pub(super) hits: Vec<Hit>,
}

/// An area without dents in which you see something of a thing, or of the System.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Hit {
    pub(super) of: Spot,
    pub(super) outline: Vec<Point>,
}

/// A floor with nothing on it, which says so.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Empty {
    pub(super) words: String,
    pub(super) floor: Vec<Point>,
    /// How much of the words is there.
    pub(super) there: f64,
}

/// What a band of a diamond is for.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Answer {
    pub(super) name: String,
    /// What else there is to say of it.
    pub(super) more: Option<Also>,
    pub(super) place: Rect,
    pub(super) there: f64,
}

/// Everything there is on the way to the camera and beside it.
pub(super) fn scene<'a>(
    map: Map<'a>,
    way: &'a Way<'a>,
    [selected, hovered]: [Option<&'a Spot>; 2],
    pins: Pins<'a>,
    following: Option<&'a Following>,
    pane: &'a Pane,
) -> Scene<'a> {
    let mut drawing = Drawing {
        pane,
        map,
        side: map.side,
        way,
        spot: selected,
        hovered,
        pins,
        following,
        pieces: vec![],
        named: vec![],
        selected: None,
        solids: vec![],
        empty: vec![],
        answers: vec![],
        hits: vec![],
    };
    let there = There {
        things: 1.0,
        names: 1.0,
    };
    if let Some((only, [lie, _])) = way.only() {
        // It stands in a File in a group (D-199).
        drawing.floor(lie, Some(2), vec![only], &[], there);
    } else {
        drawing.system(there);
    }
    Scene {
        map,
        pieces: drawing.pieces,
        named: drawing.named,
        selected: drawing.selected,
        solids: drawing.solids,
        empty: drawing.empty,
        answers: drawing.answers,
        hits: drawing.hits,
    }
}

/// How much of what stands on a floor is there, and how much of its names.
#[derive(Clone, Copy)]
struct There {
    things: f64,
    names: f64,
}

/// The edge of a floor.
struct Edge {
    colour: Color32,
    width: f32,
    is_dashed: bool,
}

struct Drawing<'a> {
    pane: &'a Pane,
    map: Map<'a>,
    side: Side,
    /// The things that the camera is in, and how the floors on the way to it lie.
    way: &'a Way<'a>,
    /// What is selected.
    spot: Option<&'a Spot>,
    /// What is under the pointer.
    hovered: Option<&'a Spot>,
    pins: Pins<'a>,
    following: Option<&'a Following>,
    pieces: Vec<Piece>,
    named: Vec<Named<'a>>,
    selected: Option<Named<'a>>,
    solids: Vec<Vec<Point>>,
    empty: Vec<Empty>,
    answers: Vec<Answer>,
    hits: Vec<Hit>,
}

/// A thing with its outlines on screen.
struct Seen<'a> {
    stands: Stands<'a>,
    /// The outline of its top in parts of its sides.
    parts: Vec<[f64; 2]>,
    top: Vec<Point>,
    low: Vec<Point>,
    silhouette: Vec<Point>,
    width: f64,
    openness: f64,
}

impl<'a> Drawing<'a> {
    /// The System's floor and all that is on it.
    fn system(&mut self, there: There) {
        let lie = self.way.system();
        let edge = Edge {
            colour: look::SHEET_EDGE,
            width: FLOOR_EDGE,
            is_dashed: false,
        };
        self.ground(lie, SYSTEM, Some(look::SHEET), &edge, 1.0);
        self.floor_hit(lie, SYSTEM, &BlockId::system());
        let on = back_to_front(on_the_system(self.map.world));
        self.say_if_empty(lie, SYSTEM, &on, None, there);
        self.floor(lie, Some(0), on, &[], there);
        self.pin_at_floor(lie, SYSTEM, &BlockId::system(), &self.map.world.steps, 1.0);
    }

    fn pane(&self) -> Rect {
        self.pane.rect.expand(BEYOND)
    }

    /// What stands on a floor, and what is inside of what is open. `depth` is how many things the
    /// floor is in, if it is on the way to the camera.
    fn floor(
        &mut self,
        lie: Lie,
        depth: Option<usize>,
        on: Vec<Stands<'a>>,
        areas: &'a [Area],
        there: There,
    ) {
        // Then the name of an area would be too far away to be placed.
        let mut places = on.iter().map(|it| it.thing().place);
        let is_covered = places.any(|place| lie.covers(self.pane, place));
        let seen: Vec<_> = on.into_iter().filter_map(|it| self.seen(lie, it)).collect();
        let most_open = seen.iter().map(|it| it.openness).fold(0.0, f64::max);
        let calm = 1.0 - 0.7 * most_open;
        for area in areas.iter().filter(|_| !is_covered) {
            let at = area.rectangle;
            let corners = corners(at.x, at.y, at.width, at.depth);
            let outline = corners.map(|[x, y]| lie.at(self.pane, [x, y, 0.0]));
            self.flat(outline.into(), looks::AREA, there.things * calm);
            self.name(Named {
                of: Of::Area(area),
                at: outline[2],
                width: at.width * lie.scale,
                there: there.names * calm,
                top: None,
                is_faint: false,
            });
        }
        for it in seen {
            let open = it.openness;
            let beside = if open > 0.0 { 1.0 } else { calm };
            let front = self.on_thing(lie, it.stands.thing().place, [0.5, 1.0], 0.0);
            self.name(Named {
                of: Of::Thing(it.stands),
                at: front,
                width: it.width,
                there: there.names * beside * (1.0 - 2.0 * open).max(0.0),
                top: None,
                is_faint: false,
            });
            // Until it is half open you see its solid, and then its floor (D-150).
            let is_solid = open < 0.5;
            let place = it.stands.thing().place;
            if !is_solid {
                self.floor_hit(lie, place, &it.stands.thing().id);
            }
            let hits = self.hits.len();
            if open > 0.0 {
                self.open(lie, depth, &it, there);
            }
            if is_solid {
                self.hits.truncate(hits);
                let is_flat = self.map.lacks(it.stands);
                let outline = if is_flat { &it.top } else { &it.silhouette };
                self.hit(&it.stands.thing().id, outline.clone());
            }
            if open < 1.0 {
                self.solid(lie, &it, there.things * (1.0 - open) * beside);
                self.pin_on_top(lie, &it, there.things * (1.0 - 2.0 * open) * beside);
            }
            if self.is_selected(it.stands) {
                self.mark(lie, &it, is_solid);
            }
            if is_solid {
                self.solids.push(it.silhouette);
            }
        }
    }

    fn is_selected(&self, stands: Stands<'_>) -> bool {
        matches!(self.spot, Some(Spot::Thing(id)) if *id == stands.thing().id)
    }

    /// The line around the selected thing: its solid, or its floor once it is open.
    fn mark(&mut self, lie: Lie, it: &Seen<'_>, is_solid: bool) {
        let edge = Edge {
            colour: look::SELECTED,
            width: SELECTED_EDGE,
            is_dashed: false,
        };
        let place = it.stands.thing().place;
        let outline = match (is_solid, self.map.lacks(it.stands)) {
            (true, false) => &it.silhouette,
            (true, true) => &it.top,
            (false, _) => &self.on_ground(lie, place),
        };
        self.around(&outline::grown(outline, AROUND_SELECTED), &edge, 1.0);
    }

    fn hit(&mut self, of: &BlockId, outline: Vec<Point>) {
        let of = Spot::Thing(of.clone());
        self.hits.push(Hit { of, outline });
    }

    /// The floor in the thing at this place.
    fn floor_hit(&mut self, lie: Lie, at: Place, of: &BlockId) {
        self.hit(of, self.on_ground(lie, at));
    }

    /// The outline of the ground at this place, or that of the pane if it covers it.
    fn on_ground(&self, lie: Lie, at: Place) -> Vec<Point> {
        if lie.covers(self.pane, at) {
            return corners_of(self.pane()).into();
        }
        let corners = corners(0.0, 0.0, 1.0, 1.0);
        corners.map(|part| self.on_thing(lie, at, part, 0.0)).into()
    }

    /// Keeps what has a name now, and what is selected whatever it has.
    fn name(&mut self, named: Named<'a>) {
        let is_selected = match named.of {
            Of::Thing(stands) => self.is_selected(stands),
            Of::Part(part) => self.spot == Some(&part.spot()),
            Of::Area(_) => false,
        };
        if is_selected {
            self.selected = Some(named);
        } else if named.there > 0.0 {
            self.named.push(named);
        }
    }

    /// Where a thing is on screen. None if it is outside the pane or too small to be seen.
    fn seen(&self, lie: Lie, stands: Stands<'a>) -> Option<Seen<'a>> {
        let place = stands.thing().place;
        let width = place.width * lie.scale;
        if width < LEAST {
            return None;
        }
        let parts = outline::of_top(stands);
        let level = |up: f64| {
            let at = |part: &[f64; 2]| self.on_thing(lie, place, *part, up);
            parts.iter().map(at).collect::<Vec<_>>()
        };
        let (low, top) = (level(0.0), level(place.height));
        let silhouette = outline::around([low.clone(), top.clone()].concat());
        // The corners of its floor are neither cut nor round.
        let floor = self.on_ground(lie, place);
        let is_in_pane = |of: &[Point]| !outline::cut(of.to_vec(), self.pane()).is_empty();
        (is_in_pane(&silhouette) || is_in_pane(&floor)).then(|| Seen {
            stands,
            parts,
            top,
            low,
            silhouette,
            width,
            openness: openness(lie.size(self.pane, place)),
        })
    }

    /// A point of a thing, given in parts of its sides, at this height.
    fn on_thing(&self, lie: Lie, at: Place, part: [f64; 2], up: f64) -> Point {
        lie.on_thing(self.pane, at, part, up)
    }

    /// The floor in a thing and what stands on it.
    fn open(&mut self, lie: Lie, depth: Option<usize>, it: &Seen<'a>, there: There) {
        let (stands, open) = (it.stands, it.openness);
        let thing = stands.thing();
        let is_lacking = self.map.lacks(stands);
        let is_changed = thing.changed == Changed::Code;
        let edge = Edge {
            colour: match (is_changed, is_lacking) {
                (true, _) => look::CHANGED_EDGE,
                (false, true) => looks::top(stands),
                (false, false) => look::SHEET_EDGE,
            },
            width: if is_changed {
                CHANGED_FLOOR_EDGE
            } else {
                FLOOR_EDGE
            },
            is_dashed: is_lacking,
        };
        let fill = (!is_lacking).then(|| looks::floor(stands));
        self.ground(
            lie,
            thing.place,
            fill,
            &edge,
            there.things * (3.0 * open).min(1.0),
        );
        let pin = there.things * (2.0 * open - 1.0);
        let there = There {
            things: there.things * (1.7 * open - 0.3).clamp(0.0, 1.0),
            names: there.names * (2.0 * open - 1.0).max(0.0),
        };
        if there.things <= 0.0 {
            return;
        }
        let (inside, next) = self.way.into(lie, depth, Holds::Thing(stands));
        let areas = match stands {
            Stands::Group(group) => group.areas.as_slice(),
            Stands::File(_) | Stands::Function(_) => &[],
        };
        let on = back_to_front(stands.inside());
        self.say_if_empty(lie, thing.place, &on, Some(stands), there);
        self.floor(inside, next, on, areas, there);
        if let Some(floor) = self.map.floor_in(Holds::Thing(stands)) {
            self.inside(inside, next, stands, floor, there);
        }
        self.pin_at_floor(lie, thing.place, &thing.id, &thing.steps, pin);
    }

    /// Keeps the floor in this thing, or that of the System, if nothing stands on it.
    fn say_if_empty(
        &mut self,
        lie: Lie,
        at: Place,
        on: &[Stands<'_>],
        of: Option<Stands<'_>>,
        there: There,
    ) {
        let id = of.map(|of| &of.thing().id);
        let floor = of.and_then(|of| self.map.floor_in(Holds::Thing(of)));
        let is_empty = on.is_empty() && floor.is_none_or(Floor::is_empty);
        if is_empty && there.names > 0.0 {
            let corners = corners(0.0, 0.0, 1.0, 1.0);
            self.empty.push(Empty {
                words: words::on_empty(of, id.and_then(|id| self.map.insides.steps(id)), self.side),
                floor: corners.map(|part| self.on_thing(lie, at, part, 0.0)).into(),
                there: there.names,
            });
        }
    }

    fn pin_on_top(&mut self, lie: Lie, it: &Seen<'_>, there: f64) {
        let thing = it.stands.thing();
        let foot = self.on_thing(lie, thing.place, outline::PIN, thing.place.height);
        let height = self.on_thing(lie, thing.place, [0.0, 1.0], 0.0)[1]
            - self.on_thing(lie, thing.place, [0.0, 0.0], 0.0)[1];
        let pin = self
            .pins
            .on_top(&thing.id, &thing.steps, foot, [it.width, height]);
        self.pin(Spot::Thing(thing.id.clone()), pin, there);
    }

    /// At the front left corner of the floor in this place.
    fn pin_at_floor(
        &mut self,
        lie: Lie,
        at: Place,
        id: &BlockId,
        steps: &[StepNumber],
        there: f64,
    ) {
        let foot = self.on_thing(lie, at, [0.0, 1.0], 0.0);
        let pin = self.pins.at_floor(id, steps, foot);
        self.pin(Spot::Thing(id.clone()), pin, there);
    }

    /// Draws it, if any of it is there and in the pane. Names keep off it.
    fn pin(&mut self, of: Spot, pin: Option<Pin>, there: f64) {
        let Some(pin) = pin.filter(|_| there > 0.0) else {
            return;
        };
        if !self
            .pane()
            .intersects(pin.head.union(Rect::from_min_max(pin.foot, pin.foot)))
        {
            return;
        }
        let head = pin.head;
        self.hits.push(Hit {
            of,
            outline: corners_of(head).into(),
        });
        let outline = [
            head.left_top(),
            head.right_top(),
            head.right_bottom(),
            pin.foot,
            head.left_bottom(),
        ];
        let outline = outline.map(|at| [at.x.into(), at.y.into()]);
        self.solids.push(outline.into());
        let there = there as f32;
        self.pieces.push(Piece::Pin { pin, there });
    }

    /// The sign on the top of a File or a Function.
    fn sign(&mut self, lie: Lie, it: &Seen<'_>, colour: Color32) {
        let is_gone = false;
        let (of, [part, down]) = match it.stands {
            Stands::Group(_) => return,
            Stands::File(file) => {
                let kind = file.kind;
                (Picture::Page { kind, is_gone }, SIGN_OF_FILE)
            }
            Stands::Function(_) => (Picture::Block { is_gone }, SIGN_OF_FUNCTION),
        };
        if it.width < SIGN_FROM {
            return;
        }
        let place = it.stands.thing().place;
        let side = part * place.depth;
        let at = |x: f64, y: f64| {
            let x = place.x + place.width / 2.0 + (x - 0.5) * side;
            let y = place.y + place.depth / 2.0 + (y - down) * side;
            rounded(lie.at(self.pane, [x, y, place.height]))
        };
        let corner = at(0.0, 0.0);
        let piece = Piece::Sign {
            of,
            corner,
            right: at(1.0, 0.0) - corner,
            down: at(0.0, 1.0) - corner,
            colour,
        };
        self.pieces.push(piece);
    }

    fn solid(&mut self, lie: Lie, it: &Seen<'_>, there: f64) {
        let (thing, fill) = (it.stands.thing(), looks::top(it.stands));
        let is_changed = thing.changed == Changed::Code;
        if self.map.lacks(it.stands) {
            let edge = Edge {
                colour: if is_changed { look::CHANGED_EDGE } else { fill },
                width: LACKING,
                is_dashed: true,
            };
            self.sign(lie, it, faded(edge.colour, there));
            return self.around(&it.top, &edge, there);
        }
        let mut faces = sides(thing.place, &it.parts, [&it.low, &it.top], fill, there);
        faces.push(face(&it.top, fill, there));
        if matches!(it.stands, Stands::File(_)) && it.width > FOLD_FROM {
            let place = thing.place;
            let fold = outline::fold().map(|part| self.on_thing(lie, place, part, place.height));
            faces.push(face(&fold, look::FILE_CORNER, there));
        }
        self.pieces.push(Piece::Solid {
            faces,
            silhouette: it.silhouette.iter().copied().map(rounded).collect(),
            edge: faded(looks::side(fill, 1.0), there),
        });
        self.sign(lie, it, faded(looks::sign(it.stands), there));
        let (colour, width) = if is_changed {
            (look::CHANGED_EDGE, CHANGED_TOP_EDGE)
        } else if it.width > EDGE_FROM {
            (looks::edge(fill), TOP_EDGE)
        } else {
            return;
        };
        let edge = Edge {
            colour,
            width,
            is_dashed: false,
        };
        self.around(&it.top, &edge, there);
    }

    /// The ground at this place of a floor.
    fn ground(&mut self, lie: Lie, at: Place, fill: Option<Color32>, edge: &Edge, there: f64) {
        let outline = self.on_ground(lie, at);
        if let Some(fill) = fill {
            self.flat(outline.clone(), fill, there);
        }
        self.around(&outline, edge, there);
    }

    fn flat(&mut self, outline: Vec<Point>, fill: Color32, there: f64) {
        let outline = outline::cut(outline, self.pane());
        if outline.len() > 2 {
            self.pieces.push(Piece::Flat {
                outline: outline.into_iter().map(rounded).collect(),
                fill: faded(fill, there),
            });
        }
    }

    /// A line around an area. What of it is far outside the pane is left out, or a dashed one could
    /// have dashes without end.
    fn around(&mut self, outline: &[Point], edge: &Edge, there: f64) {
        let colour = faded(edge.colour, there);
        let width = edge.width;
        let rect = self.pane();
        let is_whole = outline.iter().all(|point| rect.contains(rounded(*point)));
        if is_whole && !edge.is_dashed {
            let points = outline.iter().copied().map(rounded).collect();
            self.pieces.push(Piece::Around {
                points,
                width,
                colour,
            });
            return;
        }
        let sides = outline.iter().enumerate();
        let sides = sides.map(|(i, from)| [*from, outline[(i + 1) % outline.len()]]);
        let points = sides.filter_map(|side| outline::cut_line(side, rect));
        self.pieces.push(Piece::Line {
            points: points.map(|line| line.map(rounded)).collect(),
            width,
            colour,
            is_dashed: edge.is_dashed,
        });
    }
}

/// The sides that face us of a solid at this place. Its corners are given in parts of its sides,
/// and `low` and `top` say where each of them is on screen, at the foot and at the top.
fn sides(
    at: Place,
    corners: &[[f64; 2]],
    [low, top]: [&[Point]; 2],
    fill: Color32,
    there: f64,
) -> Vec<Face> {
    let mut faces = vec![];
    for (i, to) in top.iter().enumerate() {
        let before = (i + top.len() - 1) % top.len();
        let (from, below, below_from) = (top[before], low[i], low[before]);
        // The outline runs clockwise, so a side that faces us runs to the left under its top.
        if outline::turn(below_from, from, *to) < 0.0 {
            let front = facing_front(at, corners[before], corners[i]);
            let outline = [below_from, from, *to, below];
            faces.push(face(&outline, looks::side(fill, front), there));
        }
    }
    faces
}

fn face(outline: &[Point], fill: Color32, there: f64) -> Face {
    Face {
        outline: outline.iter().copied().map(rounded).collect(),
        fill: faded(fill, there),
    }
}

/// How far a side between these two corners of an outline looks to the front, and not to the
/// right: from 1 to 0.
fn facing_front(at: Place, from: [f64; 2], to: [f64; 2]) -> f32 {
    let along = (to[0] - from[0]) * at.width;
    let across = (to[1] - from[1]) * at.depth;
    (along * along / (along * along + across * across)) as f32
}

fn faded(colour: Color32, there: f64) -> Color32 {
    colour.gamma_multiply(there as f32)
}

/// Those of a rectangle, clockwise.
fn corners(x: f64, y: f64, width: f64, depth: f64) -> [[f64; 2]; 4] {
    [
        [x, y],
        [x + width, y],
        [x + width, y + depth],
        [x, y + depth],
    ]
}

/// The corners of a rectangle on screen, clockwise.
pub(super) fn corners_of(place: Rect) -> [Point; 4] {
    let corners = [
        place.left_top(),
        place.right_top(),
        place.right_bottom(),
        place.left_bottom(),
    ];
    corners.map(|at| [at.x.into(), at.y.into()])
}
