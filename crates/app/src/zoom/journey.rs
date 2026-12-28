//! The way from one place to another: out far enough to see both, and then in. It is the path that
//! van Wijk and Nuij worked out in 2003 for moving and zooming at once (D-138, D-150).

use service::world::{BlockId, FLOOR_DEPTH, FLOOR_WIDTH, Place};

use super::camera::{Camera, Point};
use super::things::{Holds, Map};

/// How much it goes out on the way: ρ in the paper.
const CURVE: f64 = 1.3;
/// How many seconds a move takes for each unit of the path's length, at least and at most.
const PACE: f64 = 0.42;
const SHORTEST: f64 = 0.35;
const LONGEST: f64 = 2.2;
/// Two ends that are closer than this part of what fills the pane are one place.
const ONE_PLACE: f64 = 1e-6;

/// A move from one camera to another.
#[derive(Debug, Clone)]
pub(super) struct Journey {
    from: End,
    to: End,
    path: Path,
}

/// One end of it.
#[derive(Debug, Clone)]
struct End {
    camera: Camera,
    /// The way to the other end, on the floor that this one is on.
    away: Point,
}

impl Journey {
    /// None if there is no way to one of the two.
    pub(super) fn new(map: Map<'_>, from: Camera, to: Camera) -> Option<Self> {
        let ways = [map.way_to(&from.on())?, map.way_to(&to.on())?];
        let both = ways[0].iter().zip(&ways[1]);
        let shared = both.take_while(|(one, other)| one.on() == other.on());
        let shared = shared.count();
        // Two ends deep in one thing are too close to tell them apart on the System's floor.
        let [first, last] = ways.map(|way| {
            let inside = way.into_iter().skip(shared);
            inside.map(Holds::place).collect::<Vec<_>>()
        });
        Some(Self::between(&first, &last, from, to))
    }

    /// `first` and `last` are the places of the things that each end is in, the outermost first,
    /// without those that both are in.
    fn between(first: &[Place], last: &[Place], from: Camera, to: Camera) -> Self {
        let ends = [(first, &from), (last, &to)].map(|(places, camera)| {
            let (at, scale) = outwards(places, [camera.x, camera.y]);
            (at, scale, fills(&camera.on) * scale / camera.size)
        });
        let [
            (start, start_scale, start_width),
            (end, end_scale, end_width),
        ] = ends;
        let way = [end[0] - start[0], end[1] - start[1]];
        let path = Path::new(start_width, end_width, way[0].hypot(way[1]));
        Self {
            from: End {
                camera: from,
                away: way.map(|it| it / start_scale),
            },
            to: End {
                camera: to,
                away: way.map(|it| -it / end_scale),
            },
            path,
        }
    }

    /// Where it ends.
    pub(super) fn end(&self) -> &Camera {
        &self.to.camera
    }

    /// How many seconds it takes.
    pub(super) fn time(&self) -> f64 {
        (PACE * self.path.length).clamp(SHORTEST, LONGEST)
    }

    /// Where the camera is after so many seconds, slowly at both ends.
    pub(super) fn at(&self, seconds: f64) -> Camera {
        let part = seconds / self.time();
        if part >= 1.0 {
            return self.to.camera.clone();
        }
        let part = part.max(0.0);
        let on_path = self.path.at(part * part * (3.0 - 2.0 * part));
        // From the nearer end, where the numbers are exact.
        let (end, gone, nearer) = if on_path.gone <= on_path.left {
            (&self.from, on_path.gone, on_path.than_first)
        } else {
            (&self.to, on_path.left, on_path.than_last)
        };
        let camera = &end.camera;
        Camera {
            on: camera.on.clone(),
            step: camera.step.clone(),
            x: camera.x + end.away[0] * gone,
            y: camera.y + end.away[1] * gone,
            size: camera.size * nearer,
        }
    }
}

/// How many units of its floor are as wide as the pane when this thing fills it, or the System. A
/// floor is a little smaller than its thing.
fn fills(on: &BlockId) -> f64 {
    if *on == BlockId::system() {
        return FLOOR_WIDTH;
    }
    let thing = Place {
        x: 0.0,
        y: 0.0,
        width: FLOOR_WIDTH,
        depth: FLOOR_DEPTH,
        height: 0.0,
    };
    thing.width / thing.floor().scale
}

/// Where a point of the innermost floor is on the outermost, and how long a unit of it is there.
fn outwards(places: &[Place], at: Point) -> (Point, f64) {
    places.iter().rev().fold((at, 1.0), |(at, scale), place| {
        let floor = place.floor();
        let at = [floor.x + at[0] * floor.scale, floor.y + at[1] * floor.scale];
        (at, scale * floor.scale)
    })
}

/// The paper's path. A width is that of what fills the pane.
#[derive(Debug, Clone)]
struct Path {
    /// The two widths, and how far it is from one middle to the other.
    first: f64,
    last: f64,
    far: f64,
    /// Where on the curve it begins and ends. None if both ends are one place.
    turn: Option<[f64; 2]>,
    /// How long it is as it is felt: S in the paper.
    length: f64,
}

/// One point of it.
struct OnPath {
    /// How many times as near it is there as at both ends.
    than_first: f64,
    than_last: f64,
    /// How much of the way is behind it, and how much before it, as parts of all.
    gone: f64,
    left: f64,
}

impl Path {
    fn new(first: f64, last: f64, far: f64) -> Self {
        let turn = (far > ONE_PLACE * first.min(last)).then(|| {
            let bent = (CURVE * CURVE * far).powi(2);
            let grows = (last - first) * (last + first);
            let begin = (grows + bent) / (2.0 * first * CURVE * CURVE * far);
            let end = (grows - bent) / (2.0 * last * CURVE * CURVE * far);
            // The paper's ln(√(b² + 1) − b), which loses all its digits where b is large.
            [-begin.asinh(), -end.asinh()]
        });
        let length = match turn {
            Some([begin, end]) => end - begin,
            None => (last / first).ln().abs(),
        };
        Self {
            first,
            last,
            far,
            turn,
            length: length / CURVE,
        }
    }

    /// The point after this part of its length.
    fn at(&self, part: f64) -> OnPath {
        let Some([begin, end]) = self.turn else {
            let grown = (self.last / self.first).powf(part);
            // Which end is the nearer one, and nothing more.
            let is_behind = part > 0.5;
            return OnPath {
                than_first: 1.0 / grown,
                than_last: self.last / self.first / grown,
                gone: if is_behind { 1.0 } else { 0.0 },
                left: 0.0,
            };
        };
        let along = CURVE * self.length * part;
        let here = (begin + along).cosh();
        // The paper's tanh and sinh, put together so that nothing is taken away from its like.
        let far = |width: f64, along: f64| width * along.sinh() / (CURVE * CURVE * here * self.far);
        OnPath {
            than_first: here / begin.cosh(),
            than_last: here / end.cosh(),
            gone: far(self.first, along),
            left: far(self.last, CURVE * self.length * (1.0 - part)),
        }
    }
}

#[cfg(test)]
mod tests;
