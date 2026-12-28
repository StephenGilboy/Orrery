//! Moving the map by hand: where the camera is after a drag or the wheel, and how far each of them
//! goes (D-150).

use egui::Vec2;
use service::world::{BlockId, FLOOR_DEPTH, FLOOR_WIDTH, Place, World};

use super::camera::{Camera, Lie, Pane, Point, rounded};
use super::here::{Here, Way, is_open};
use super::outline;
use super::things::{Stands, way_to};

/// The System gets no smaller than this part of its size when all of it fills the pane.
const FARTHEST: f64 = 0.7;
/// The narrowest thing on the floor you are on gets no larger than this, and a thing with nothing
/// on its floor no larger than that.
const NEAREST: f64 = 1.0;
const NEAREST_ON_EMPTY: f64 = 4.0;
/// Some of the System's floor stays this far from each side of the pane, or a quarter of that
/// side if that is less.
const MARGIN: f32 = 40.0;
/// What stays free around a thing that an arrow brings into the pane.
const AROUND: f64 = 8.0;
/// How often the way back into the pane is halved to find how much of it is needed.
const HALVINGS: usize = 40;

/// The camera after everything on screen went this way.
pub(super) fn moved(world: &World, camera: &Camera, pane: &Pane, by: Point) -> Camera {
    let changed = change(world, camera, pane, |lie| lie.moved(by));
    kept_in(world, changed, pane)
}

/// The camera after everything got as many times as large, or as far as that may go. This point of
/// the screen stays where it is, given from the middle of the pane. `on` gives where everything on a
/// floor stands.
pub(super) fn nearer(
    world: &World,
    camera: &Camera,
    pane: &Pane,
    on: impl FnOnce(&Here<'_>) -> Vec<Place>,
    times: f64,
    around: Point,
) -> Camera {
    let Some(way) = Way::to(world, camera, pane) else {
        return camera.clone();
    };
    let here = way.here(world, pane);
    let sizes = on(&here).into_iter();
    let sizes = sizes.map(|place| here.lie.size(pane, place));
    let nearest = match sizes.reduce(f64::min) {
        Some(narrowest) => NEAREST / narrowest,
        None => NEAREST_ON_EMPTY / here.lie.camera(pane, here.thing().map(Stands::thing)).size,
    };
    let farthest = FARTHEST / way.system().camera(pane, None).size;
    // Who is past a limit already can only go the other way.
    let times = times.clamp(farthest.min(1.0), nearest.max(1.0));
    let changed = change(world, camera, pane, |lie| lie.enlarged(times, around));
    kept_in(world, changed, pane)
}

/// Where the middle of this thing's ground is, or of that of a part of it which stands here on its
/// floor, from the middle of the pane. None if it isn't in the pane.
pub(super) fn middle_of(
    world: &World,
    camera: &Camera,
    pane: &Pane,
    id: &BlockId,
    part: Option<Place>,
) -> Option<Point> {
    let way = Way::to(world, camera, pane)?;
    let to = way_to(world, id)?;
    let (thing, around) = to.split_last()?;
    let floor = if part.is_some() { &to[..] } else { around }.iter();
    let (lie, _) = floor.fold((way.system(), Some(0)), |(lie, depth), it| {
        Way::into(&way, lie, depth, *it)
    });
    let place = part.unwrap_or(thing.thing().place);
    let at = lie.on_thing(pane, place, [0.5, 0.5], 0.0);
    pane.rect.contains(rounded(at)).then(|| pane.off_middle(at))
}

/// The camera with what stands here on this floor in the pane, moved no further than that takes.
pub(super) fn showing(
    world: &World,
    camera: &Camera,
    pane: &Pane,
    lie: Lie,
    place: Place,
) -> Camera {
    let corners = [0.0, place.height].map(|up| {
        [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]
            .map(|part| pane.off_middle(lie.on_thing(pane, place, part, up)))
    });
    let corners = corners.concat();
    let half = pane.rect.size() / 2.0;
    let room = [half.x, half.y].map(|half| f64::from(half) - AROUND);
    // How far it goes to have the solid in the middle, and how much of that way is needed.
    let mut way = [0.0; 2];
    let mut part = 0.0_f64;
    let mut fits = !is_open(lie, pane, place);
    for axis in [0, 1] {
        let all = || corners.iter().map(|at| at[axis]);
        let (least, most) = (
            all().fold(f64::MAX, f64::min),
            all().fold(f64::MIN, f64::max),
        );
        way[axis] = -(least + most) / 2.0;
        fits &= most - least <= 2.0 * room[axis];
        let missing = (-room[axis] - least).max(most - room[axis]);
        if missing > 0.0 {
            part = part.max((missing / way[axis].abs()).min(1.0));
        }
    }
    if !fits {
        // You are in it then, or see its middle at least.
        let ground = lie.on_thing(pane, place, [0.5, 0.5], 0.0);
        way = pane.off_middle(ground).map(|it| -it);
        part = 1.0;
    }
    moved(world, camera, pane, way.map(|it| it * part))
}

/// The camera with some of the System in the pane. If there is none, the middle of the pane goes
/// straight back towards the nearest point of the System's floor, only as far as it takes.
pub(super) fn kept_in(world: &World, camera: Camera, pane: &Pane) -> Camera {
    let Some(way) = Way::to(world, &camera, pane) else {
        return camera;
    };
    let lie = way.system();
    let sides = pane.rect.size();
    let room = pane.rect.shrink2((sides / 4.0).min(Vec2::splat(MARGIN)));
    let corners = [
        [0.0, 0.0],
        [FLOOR_WIDTH, 0.0],
        [FLOOR_WIDTH, FLOOR_DEPTH],
        [0.0, FLOOR_DEPTH],
    ];
    let floor = corners.map(|[x, y]| lie.at(pane, [x, y, 0.0]));
    let is_in = |by: Point| {
        let moved = floor.map(|[x, y]| [x + by[0], y + by[1]]);
        !outline::cut(moved.into(), room).is_empty()
    };
    if is_in([0.0; 2]) {
        return camera;
    }
    let nearest = floor.map(|at| pane.off_middle(at));
    let nearest = outline::nearest(&nearest, [0.0; 2]);
    let back = |part: f64| nearest.map(|it| -it * part);
    let (mut too_little, mut enough) = (0.0, 1.0);
    for _ in 0..HALVINGS {
        let half = f64::midpoint(too_little, enough);
        if is_in(back(half)) {
            enough = half;
        } else {
            too_little = half;
        }
    }
    change(world, &camera, pane, |lie| lie.moved(back(enough)))
}

/// Changes how the floor lies that you are on, and puts the camera on that one: its numbers stay
/// small there, and exact.
fn change(world: &World, camera: &Camera, pane: &Pane, to: impl Fn(Lie) -> Lie) -> Camera {
    let Some(way) = Way::to(world, camera, pane) else {
        return camera.clone();
    };
    let here = way.here(world, pane);
    to(here.lie).camera(pane, here.thing().map(Stands::thing))
}
