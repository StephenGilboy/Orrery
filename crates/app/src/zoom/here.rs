//! Where you are: the way to the camera, and the floor that the middle of the pane is on (D-149).

use service::world::{BlockId, Place, World};

use super::camera::{Camera, Lie, Pane, openness};
use super::things::{Stands, on_the_system, way_to};

/// From how open a thing is on you are in it. The names inside come there too (D-147).
const IN_IT: f64 = 0.5;

/// The things that the camera is in, the outermost first, and how the floors on the way to it lie:
/// the System's, and then the one in each of them.
pub(super) struct Way<'a> {
    things: Vec<Stands<'a>>,
    lies: Vec<Lie>,
}

/// The floor you are on.
pub(super) struct Here<'a> {
    /// The things that it is in, the outermost first. None for the System's.
    pub(super) way: Vec<Stands<'a>>,
    /// How it lies.
    pub(super) lie: Lie,
}

impl<'a> Way<'a> {
    /// None if the World lacks what the camera is on.
    pub(super) fn to(world: &'a World, camera: &Camera, pane: &Pane) -> Option<Self> {
        let things = way_to(world, &camera.on)?;
        let places: Vec<_> = things.iter().map(|stands| stands.thing().place).collect();
        let lies = Lie::all(pane, &places, camera);
        Some(Self { things, lies })
    }

    /// How the System's floor lies.
    pub(super) fn system(&self) -> Lie {
        self.lies[0]
    }

    /// How the floor in a thing lies that stands on one which lies so, and how many things it is in
    /// if it is on the way. `depth` is how many the one around it is in, if that is on the way. On
    /// the way the floors are worked out from the camera's own, and exact.
    pub(super) fn into(
        &self,
        lie: Lie,
        depth: Option<usize>,
        thing: Stands<'_>,
    ) -> (Lie, Option<usize>) {
        let is_next = |depth: &usize| {
            let next = self.things.get(*depth);
            next.is_some_and(|next| next.thing().id == thing.thing().id)
        };
        let next = depth.filter(is_next).map(|depth| depth + 1);
        let known = next.and_then(|depth| self.lies.get(depth).copied());
        let lie = known.unwrap_or_else(|| lie.inside(thing.thing().place.floor()));
        (lie, next)
    }

    /// The floor of the deepest thing that has the middle of the pane on its ground and is more
    /// than half open, as all things around it are.
    pub(super) fn here(&self, world: &'a World, pane: &Pane) -> Here<'a> {
        self.within(world, |lie, place| is_open(lie, pane, place))
    }

    /// The same, but in things that have only begun to open.
    pub(super) fn coming(&self, world: &'a World, pane: &Pane) -> Here<'a> {
        self.within(world, |lie, place| openness(lie.size(pane, place)) > 0.0)
    }

    fn within(&self, world: &'a World, is_in: impl Fn(Lie, Place) -> bool) -> Here<'a> {
        let is_it = |lie: Lie, stands: &Stands<'_>| {
            let place = stands.thing().place;
            lie.is_over(place) && is_in(lie, place)
        };
        let (mut lie, mut depth) = (self.system(), Some(0));
        let mut way: Vec<Stands<'a>> = vec![];
        let mut on = on_the_system(world);
        while let Some(next) = on.into_iter().find(|stands| is_it(lie, stands)) {
            (lie, depth) = self.into(lie, depth, next);
            on = next.inside();
            way.push(next);
        }
        Here { way, lie }
    }
}

impl<'a> Here<'a> {
    /// What stands on it, in the order of the World.
    pub(super) fn on(&self, world: &'a World) -> Vec<Stands<'a>> {
        self.way
            .last()
            .map_or_else(|| on_the_system(world), |it| it.inside())
    }

    /// The id of what the floor is in.
    pub(super) fn id(&self) -> BlockId {
        let thing = self.thing().map(|stands| stands.thing().id.clone());
        thing.unwrap_or_else(BlockId::system)
    }

    /// The thing that the floor is in, or None for the System's.
    pub(super) fn thing(&self) -> Option<Stands<'_>> {
        self.way.last().copied()
    }
}

/// Whether a thing on a floor that lies so is more than half open.
pub(super) fn is_open(lie: Lie, pane: &Pane, place: Place) -> bool {
    openness(lie.size(pane, place)) > IN_IT
}

/// What is around the thing with this id: the System, if it stands on that one's floor. None for
/// the System itself, and for what this World lacks.
pub(super) fn around(world: &World, id: &BlockId) -> Option<BlockId> {
    let way = way_to(world, id)?;
    let (_, around) = way.split_last()?;
    let around = around.last().map(|stands| stands.thing().id.clone());
    Some(around.unwrap_or_else(BlockId::system))
}
