//! What stands on a floor, whatever it is.

use service::api::inside::{ComparedWith, InnerPath};
use service::api::queries::Side;
use service::open::{CameFrom, Origins};
use service::world::{BlockId, File, Function, Group, Place, Presence, Thing, World};

use super::parts::{Floor, Insides, Part};

/// What a floor is in: the System, a thing, or a step inside a Function.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct On {
    pub(super) thing: BlockId,
    /// The step in that Function.
    pub(super) step: Option<InnerPath>,
}

impl From<BlockId> for On {
    fn from(thing: BlockId) -> Self {
        Self { thing, step: None }
    }
}

/// All that the map can show: the World, and the steps inside the Functions that were opened.
#[derive(Debug, Clone, Copy)]
pub(super) struct Map<'a> {
    pub(super) world: &'a World,
    pub(super) insides: &'a Insides,
    /// Where the new Functions came from.
    pub(super) origins: &'a Origins,
    /// The Commit that is shown.
    pub(super) side: Side,
    /// The Function that the map is of, if it isn't of the System (D-199).
    pub(super) only: Option<&'a BlockId>,
}

/// Something with a floor that you can be on.
#[derive(Debug, Clone, Copy)]
pub(super) enum Holds<'a> {
    Thing(Stands<'a>),
    /// A step, and the floor in it.
    Step(&'a Part, &'a Floor),
}

impl<'a> Holds<'a> {
    pub(super) fn place(self) -> Place {
        match self {
            Self::Thing(stands) => stands.thing().place,
            Self::Step(part, _) => part.place,
        }
    }

    pub(super) fn on(self) -> On {
        match self {
            Self::Thing(stands) => stands.thing().id.clone().into(),
            Self::Step(_, floor) => floor.on.clone(),
        }
    }

    pub(super) fn thing(self) -> Option<Stands<'a>> {
        match self {
            Self::Thing(stands) => Some(stands),
            Self::Step(..) => None,
        }
    }
}

impl<'a> Map<'a> {
    /// Whether the shown Commit lacks this.
    pub(super) fn is_lacking(&self, holds: Holds<'_>) -> bool {
        match holds {
            Holds::Thing(stands) => self.lacks(stands),
            Holds::Step(part, _) => part.is_lacking(self.side),
        }
    }

    /// The same of a thing. The base doesn't lack a Function whose steps there are those of the one
    /// that it came from.
    pub(super) fn lacks(&self, stands: Stands<'_>) -> bool {
        let lacking = match self.side {
            Side::Base => Presence::OnlyHead,
            Side::Head => Presence::OnlyBase,
        };
        stands.thing().presence == lacking && self.compared_with(stands).is_none()
    }

    /// The Function of the base that this one was compared with, if it came from one.
    pub(super) fn compared_with(&self, stands: Stands<'_>) -> Option<&'a ComparedWith> {
        self.insides.get(&stands.thing().id)?.compared_with()
    }

    /// Where this one came from, whether its steps are known or not.
    pub(super) fn came_from(&self, stands: Stands<'_>) -> Option<&'a CameFrom> {
        self.origins.of(&stands.thing().id)
    }

    /// The Function that this one is shown as, under another name than its own: the one that it
    /// came from, while Before is shown (D-206).
    pub(super) fn shown_as(&self, stands: Stands<'_>) -> Option<&'a str> {
        let old = self.compared_with(stands)?;
        (self.side == Side::Base).then(|| old.function.name.as_str())
    }

    /// The whole name of a Function in the shown Commit.
    pub(super) fn name_of(&self, function: &'a Function) -> &'a str {
        let old = self.shown_as(Stands::Function(function));
        old.unwrap_or(function.name.as_str())
    }

    /// The way from the System's floor to the one in this, which is the last of it. It is empty for
    /// the System itself, and there is none for what the World lacks, and for a step in a Function
    /// whose steps aren't known. It is there whichever Commit is shown. On the map of one Function
    /// only that and its steps have one.
    pub(super) fn way_to(&self, on: &On) -> Option<Vec<Holds<'a>>> {
        if self.only.is_some_and(|only| *only != on.thing) {
            return None;
        }
        let things = way_to(self.world, &on.thing)?;
        let mut way: Vec<_> = things.into_iter().map(Holds::Thing).collect();
        if let Some(step) = &on.step {
            let inside = self.insides.get(&on.thing)?;
            for (part, floor) in inside.way_to(step)? {
                way.push(Holds::Step(part, floor));
            }
        }
        Some(way)
    }

    /// The steps with a floor that stand on the floor in this, if it is a Function or a step and the
    /// shown Commit has steps there.
    pub(super) fn steps_in(&self, holds: Holds<'a>) -> Vec<Holds<'a>> {
        let floor = self.floor_in(holds);
        let parts = floor.into_iter().flat_map(|floor| &floor.parts);
        let opened = parts.filter_map(|part| Some(Holds::Step(part, self.floor_of(part)?)));
        opened.collect()
    }

    /// What stands on the floor in this, if it is a step or a Function whose steps in the shown
    /// Commit are known.
    pub(super) fn floor_in(&self, holds: Holds<'a>) -> Option<&'a Floor> {
        match holds {
            Holds::Thing(stands) => {
                let inside = self.insides.get(&stands.thing().id)?;
                inside.floor(self.side, None)
            }
            Holds::Step(_, floor) => Some(floor),
        }
    }

    /// The floor in this part, if it has one.
    pub(super) fn floor_of(&self, part: &Part) -> Option<&'a Floor> {
        let on = part.opens.as_ref()?;
        let inside = self.insides.get(&on.thing)?;
        inside.floor(self.side, on.step.as_ref())
    }
}

/// A thing on a floor.
#[derive(Debug, Clone, Copy)]
pub(super) enum Stands<'a> {
    /// On the System's floor.
    Group(&'a Group),
    /// On the floor of a group.
    File(&'a File),
    /// On the floor of a File.
    Function(&'a Function),
}

impl<'a> Stands<'a> {
    /// What it has like all others.
    pub(super) fn thing(self) -> &'a Thing {
        match self {
            Self::Group(group) => &group.thing,
            Self::File(file) => &file.thing,
            Self::Function(function) => &function.thing,
        }
    }

    /// What stands on its floor, in the order of the World.
    pub(super) fn inside(self) -> Vec<Self> {
        match self {
            Self::Group(group) => group.files.iter().map(Self::File).collect(),
            Self::File(file) => file.functions.iter().map(Self::Function).collect(),
            Self::Function(_) => vec![],
        }
    }
}

/// What stands on the System's floor, in the order of the World.
pub(super) fn on_the_system(world: &World) -> Vec<Stands<'_>> {
    world.groups.iter().map(Stands::Group).collect()
}

/// Things by their front edge, so that each is drawn after what it hides (D-147). Those in a row
/// stand too far apart to hide each other.
pub(super) fn back_to_front(mut things: Vec<Stands<'_>>) -> Vec<Stands<'_>> {
    let front = |stands: &Stands<'_>| {
        let place = stands.thing().place;
        place.y + place.depth
    };
    things.sort_by(|one, other| front(one).total_cmp(&front(other)));
    things
}

/// The way from the System's floor to the thing with this id, which is the last of it. It is
/// empty for the System itself, and there is none for what this World lacks.
pub(super) fn way_to<'a>(world: &'a World, id: &BlockId) -> Option<Vec<Stands<'a>>> {
    if *id == BlockId::system() {
        return Some(vec![]);
    }
    let is_it = |thing: &Thing| thing.id == *id;
    for group in &world.groups {
        let to_group = Stands::Group(group);
        if is_it(&group.thing) {
            return Some(vec![to_group]);
        }
        for file in &group.files {
            let to_file = Stands::File(file);
            if is_it(&file.thing) {
                return Some(vec![to_group, to_file]);
            }
            let mut functions = file.functions.iter();
            if let Some(function) = functions.find(|function| is_it(&function.thing)) {
                return Some(vec![to_group, to_file, Stands::Function(function)]);
            }
        }
    }
    None
}
