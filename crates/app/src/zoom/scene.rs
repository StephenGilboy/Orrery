//! What is drawn, as a list in the order it is drawn in (D-147). It knows nothing of how it gets to
//! the screen: that is [`super::paint`] alone.

use egui::text::LayoutJob;
use egui::{Color32, Pos2, Rect};
use service::api::queries::Side;
use service::world::{Area, BlockId, Changed, FLOOR_DEPTH, FLOOR_WIDTH, Place, Presence, World};

use super::camera::{Camera, Lie, Pane, Point, openness, rounded};
use super::names::{Named, Of};
use super::things::{Stands, on_the_system, way_to};
use super::{looks, outline};
use crate::look;

/// The line around a floor, and around one in a thing whose code changed.
const FLOOR_EDGE: f32 = 1.2;
const CHANGED_FLOOR_EDGE: f32 = 2.0;
/// The line around a top, and around one whose code changed.
const TOP_EDGE: f32 = 0.8;
const CHANGED_TOP_EDGE: f32 = 2.5;
/// The dashed line around what the shown Commit lacks.
const LACKING: f32 = 1.5;
/// A top narrower than this has no edge, unless its code changed.
const EDGE_FROM: f64 = 14.0;
/// A sheet narrower than this has no fold.
const FOLD_FROM: f64 = 16.0;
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
    /// What the name of the selected thing stands on.
    Ground(Rect),
    /// One row of a name, from its upper left corner.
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
    pub(super) pieces: Vec<Piece>,
    /// What can have a name, from the back to the front.
    pub(super) named: Vec<Named<'a>>,
    /// The selected thing, if any of it is there.
    pub(super) selected: Option<Named<'a>>,
    /// The outlines of the solids that a name keeps off: those that are more there than not.
    pub(super) solids: Vec<Vec<Point>>,
}

/// Everything there is at this place of the camera. Nothing if the World lacks what it is in.
pub(super) fn scene<'a>(
    world: &'a World,
    camera: &Camera,
    side: Side,
    selected: Option<&'a BlockId>,
    pane: &'a Pane,
) -> Option<Scene<'a>> {
    let way = way_to(world, &camera.on)?;
    let places: Vec<_> = way.iter().map(|stands| stands.thing().place).collect();
    let mut drawing = Drawing {
        pane,
        side,
        lies: Lie::all(pane, &places, camera),
        way,
        id: selected,
        pieces: vec![],
        named: vec![],
        selected: None,
        solids: vec![],
    };
    let lie = drawing.lies[0];
    let all = Place {
        x: 0.0,
        y: 0.0,
        width: FLOOR_WIDTH,
        depth: FLOOR_DEPTH,
        height: 0.0,
    };
    let edge = Edge {
        colour: look::SHEET_EDGE,
        width: FLOOR_EDGE,
        is_dashed: false,
    };
    drawing.ground(lie, all, Some(look::SHEET), &edge, 1.0);
    let there = There {
        things: 1.0,
        names: 1.0,
    };
    drawing.floor(lie, Some(0), on_the_system(world), &[], there);
    Some(Scene {
        pieces: drawing.pieces,
        named: drawing.named,
        selected: drawing.selected,
        solids: drawing.solids,
    })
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
    side: Side,
    /// The things that the camera is in, and how the floors on the way to it lie.
    way: Vec<Stands<'a>>,
    lies: Vec<Lie>,
    /// Of the selected thing.
    id: Option<&'a BlockId>,
    pieces: Vec<Piece>,
    named: Vec<Named<'a>>,
    selected: Option<Named<'a>>,
    solids: Vec<Vec<Point>>,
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
        let seen: Vec<_> = on.into_iter().filter_map(|it| self.seen(lie, it)).collect();
        let most_open = seen.iter().map(|it| it.openness).fold(0.0, f64::max);
        let calm = 1.0 - 0.7 * most_open;
        for area in areas {
            let at = area.rectangle;
            let corners = corners(at.x, at.y, at.width, at.depth);
            let outline = corners.map(|[x, y]| lie.at(self.pane, [x, y, 0.0]));
            self.flat(outline.into(), looks::AREA, there.things * calm);
            self.name(Named {
                of: Of::Area(area),
                at: outline[2],
                width: at.width * lie.scale,
                there: there.names * calm,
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
            });
            if open > 0.0 {
                self.open(lie, depth, &it, there);
            }
            if open < 1.0 {
                self.solid(lie, &it, there.things * (1.0 - open) * beside);
            }
            if open < 0.5 {
                self.solids.push(it.silhouette);
            }
        }
    }

    /// Keeps what has a name now, and the selected thing whatever it has.
    fn name(&mut self, named: Named<'a>) {
        let is_it = |stands: Stands<'_>| self.id == Some(&stands.thing().id);
        if matches!(named.of, Of::Thing(stands) if is_it(stands)) {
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
        let floor = corners(0.0, 0.0, 1.0, 1.0);
        let floor = floor.map(|part| self.on_thing(lie, place, part, 0.0));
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
    fn on_thing(&self, lie: Lie, at: Place, [x, y]: [f64; 2], up: f64) -> Point {
        lie.at(self.pane, [at.x + x * at.width, at.y + y * at.depth, up])
    }

    /// The floor in a thing and what stands on it.
    fn open(&mut self, lie: Lie, depth: Option<usize>, it: &Seen<'a>, there: There) {
        let (stands, open) = (it.stands, it.openness);
        let thing = stands.thing();
        let is_lacking = self.is_lacking(thing.presence);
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
        let there = There {
            things: there.things * (1.7 * open - 0.3).clamp(0.0, 1.0),
            names: there.names * (2.0 * open - 1.0).max(0.0),
        };
        if there.things <= 0.0 {
            return;
        }
        // On the way to the camera the floors are worked out from its own, and exact.
        let on_the_way = depth.and_then(|depth| Some((depth, self.way.get(depth)?)));
        let on_the_way = on_the_way.filter(|(_, way)| way.thing().id == thing.id);
        let next = on_the_way.map(|(depth, _)| depth + 1);
        let known = next.and_then(|depth| self.lies.get(depth).copied());
        let inside = known.unwrap_or_else(|| lie.inside(thing.place.floor()));
        let areas = match stands {
            Stands::Group(group) => group.areas.as_slice(),
            Stands::File(_) | Stands::Function(_) => &[],
        };
        self.floor(inside, next, stands.inside(), areas, there);
    }

    /// Whether the shown Commit lacks it.
    fn is_lacking(&self, presence: Presence) -> bool {
        match self.side {
            Side::Base => presence == Presence::OnlyHead,
            Side::Head => presence == Presence::OnlyBase,
        }
    }

    fn solid(&mut self, lie: Lie, it: &Seen<'_>, there: f64) {
        let (thing, fill) = (it.stands.thing(), looks::top(it.stands));
        let is_changed = thing.changed == Changed::Code;
        if self.is_lacking(thing.presence) {
            let edge = Edge {
                colour: if is_changed { look::CHANGED_EDGE } else { fill },
                width: LACKING,
                is_dashed: true,
            };
            return self.around(&it.top, &edge, there);
        }
        let mut faces = vec![];
        for (i, to) in it.top.iter().enumerate() {
            let before = (i + it.top.len() - 1) % it.top.len();
            let (from, below, below_from) = (it.top[before], it.low[i], it.low[before]);
            // The outline runs clockwise, so a side that faces us runs to the left under its top.
            let is_seen = outline::turn(below_from, from, *to) < 0.0;
            if is_seen {
                let front = facing_front(thing.place, it.parts[before], it.parts[i]);
                faces.push(self.face(
                    &[below_from, from, *to, below],
                    looks::side(fill, front),
                    there,
                ));
            }
        }
        faces.push(self.face(&it.top, fill, there));
        if matches!(it.stands, Stands::File(_)) && it.width > FOLD_FROM {
            let place = thing.place;
            let fold = outline::fold().map(|part| self.on_thing(lie, place, part, place.height));
            faces.push(self.face(&fold, look::FILE_CORNER, there));
        }
        self.pieces.push(Piece::Solid {
            faces,
            silhouette: it.silhouette.iter().copied().map(rounded).collect(),
            edge: faded(looks::side(fill, 1.0), there),
        });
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

    fn face(&self, outline: &[Point], fill: Color32, there: f64) -> Face {
        Face {
            outline: outline.iter().copied().map(rounded).collect(),
            fill: faded(fill, there),
        }
    }

    /// The ground at this place of a floor.
    fn ground(&mut self, lie: Lie, at: Place, fill: Option<Color32>, edge: &Edge, there: f64) {
        let corners = corners(at.x, at.y, at.width, at.depth);
        let corners = corners.map(|[x, y]| lie.at(self.pane, [x, y, 0.0]));
        if let Some(fill) = fill {
            self.flat(corners.into(), fill, there);
        }
        self.around(&corners, edge, there);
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
