//! Where you are: the way to the camera, and the floor that the middle of the pane is on (D-149).

use service::api::inside::InnerPath;
use service::world::{BlockId, Place, World};

use super::camera::{Camera, Lie, Pane, openness};
use super::parts::Floor;
use super::things::{Holds, Map, On, Stands, on_the_system, way_to};

/// From how open a thing is on you are in it. The names inside come there too (D-147).
const IN_IT: f64 = 0.5;

/// What the camera is in, the outermost first, and how the floors on the way to it lie: the
/// System's, and then the one in each of them.
pub(super) struct Way<'a> {
    map: Map<'a>,
    holds: Vec<Holds<'a>>,
    lies: Vec<Lie>,
}

/// The floor you are on.
pub(super) struct Here<'a> {
    map: Map<'a>,
    /// What it is in, the outermost first. None for the System's.
    pub(super) way: Vec<Holds<'a>>,
    /// How it lies.
    pub(super) lie: Lie,
}

impl<'a> Way<'a> {
    /// None if there is no way to what the camera is on.
    pub(super) fn to(map: Map<'a>, camera: &Camera, pane: &Pane) -> Option<Self> {
        let holds = map.way_to(&camera.on())?;
        let places: Vec<_> = holds.iter().map(|it| it.place()).collect();
        let lies = Lie::all(pane, &places, camera);
        Some(Self { map, holds, lies })
    }

    /// How the System's floor lies.
    pub(super) fn system(&self) -> Lie {
        self.lies[0]
    }

    /// The Function that the map is of, and how the floor that it stands on lies and the one in it.
    /// None on the map of the System.
    pub(super) fn only(&self) -> Option<(Stands<'a>, [Lie; 2])> {
        self.map.only?;
        let at = self
            .holds
            .iter()
            .rposition(|it| matches!(it, Holds::Thing(_)))?;
        let lies = [*self.lies.get(at)?, *self.lies.get(at + 1)?];
        Some((self.holds.get(at)?.thing()?, lies))
    }

    /// How the floor in this lies, which stands on one that lies so, and how many things it is in if
    /// it is on the way. `depth` is how many the one around it is in, if that is on the way. On the
    /// way the floors are worked out from the camera's own, and exact.
    pub(super) fn into(
        &self,
        lie: Lie,
        depth: Option<usize>,
        it: Holds<'_>,
    ) -> (Lie, Option<usize>) {
        let is_next = |depth: &usize| {
            let next = self.holds.get(*depth);
            next.is_some_and(|next| match (next, it) {
                (Holds::Thing(next), Holds::Thing(it)) => next.thing().id == it.thing().id,
                (Holds::Step(_, next), Holds::Step(_, it)) => next.on == it.on,
                _ => false,
            })
        };
        let next = depth.filter(is_next).map(|depth| depth + 1);
        let known = next.and_then(|depth| self.lies.get(depth).copied());
        let lie = known.unwrap_or_else(|| lie.inside(it.place().floor()));
        (lie, next)
    }

    /// The floor of the deepest thing that has the middle of the pane on its ground and is more
    /// than half open, as all things around it are.
    pub(super) fn here(&self, pane: &Pane) -> Here<'a> {
        self.within(|lie, place| is_open(lie, pane, place))
    }

    /// The same, but in what has only begun to open.
    pub(super) fn coming(&self, pane: &Pane) -> Here<'a> {
        self.within(|lie, place| openness(lie.size(pane, place)) > 0.0)
    }

    fn within(&self, is_in: impl Fn(Lie, Place) -> bool) -> Here<'a> {
        let map = self.map;
        let is_it = |lie: Lie, holds: &Holds<'_>| {
            let place = holds.place();
            lie.is_over(place) && is_in(lie, place)
        };
        let things = |on: Vec<Stands<'a>>| on.into_iter().map(Holds::Thing).collect::<Vec<_>>();
        let (mut lie, mut depth) = (self.system(), Some(0));
        let mut way: Vec<Holds<'a>> = vec![];
        let mut on = things(on_the_system(map.world));
        while let Some(next) = on.into_iter().find(|it| is_it(lie, it)) {
            (lie, depth) = self.into(lie, depth, next);
            on = next
                .thing()
                .map(|it| things(it.inside()))
                .unwrap_or_default();
            on.extend(map.steps_in(next));
            way.push(next);
        }
        Here { map, way, lie }
    }
}

impl<'a> Here<'a> {
    /// The things that stand on it, in the order of the World.
    pub(super) fn things(&self) -> Vec<Stands<'a>> {
        match self.way.last() {
            None => on_the_system(self.map.world),
            Some(it) => it.thing().map(Stands::inside).unwrap_or_default(),
        }
    }

    /// What it is in, from the first that the map is of: the Function on the map of one, and else
    /// all but the System.
    pub(super) fn on_the_map(&self) -> &[Holds<'a>] {
        let is_only = |it: &Holds<'_>| {
            let thing = it.thing().map(|it| &it.thing().id);
            thing.is_some_and(|id| self.map.only.is_none_or(|only| only == id))
        };
        let first = self.way.iter().position(is_only).unwrap_or_default();
        &self.way[first..]
    }

    /// The steps and what else stands on it, if it is in a Function and they are known.
    pub(super) fn floor(&self) -> Option<&'a Floor> {
        self.map.floor_in(*self.way.last()?)
    }

    /// What the floor is in.
    pub(super) fn on(&self) -> On {
        let last = self.way.last().map(|it| it.on());
        last.unwrap_or_else(|| BlockId::system().into())
    }

    /// The same, or None for the System's.
    pub(super) fn last(&self) -> Option<Holds<'a>> {
        self.way.last().copied()
    }

    /// The innermost thing that the floor is in, or None for the System's.
    pub(super) fn thing(&self) -> Option<Stands<'a>> {
        self.way.iter().rev().find_map(|it| it.thing())
    }
}

/// Whether a thing on a floor that lies so is more than half open.
pub(super) fn is_open(lie: Lie, pane: &Pane, place: Place) -> bool {
    openness(lie.size(pane, place)) > IN_IT
}

/// What is around this: the step or Function that a step is in, or what a thing stands on. None for
/// the System itself, and for what this World lacks.
pub(super) fn around(world: &World, on: &On) -> Option<On> {
    if let Some(step) = &on.step {
        let (_, around) = step.numbers().split_last()?;
        return Some(On {
            thing: on.thing.clone(),
            step: InnerPath::new(around.to_vec()).ok(),
        });
    }
    let way = way_to(world, &on.thing)?;
    let (_, around) = way.split_last()?;
    let around = around.last().map(|stands| stands.thing().id.clone());
    Some(around.unwrap_or_else(BlockId::system).into())
}
