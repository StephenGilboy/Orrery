//! What stands on a floor, whatever it is.

use service::api::queries::Side;
use service::world::{BlockId, File, Function, Group, Presence, Thing, World};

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

    /// Whether the Commit on this side lacks it.
    pub(super) fn is_lacking(self, side: Side) -> bool {
        match side {
            Side::Base => self.thing().presence == Presence::OnlyHead,
            Side::Head => self.thing().presence == Presence::OnlyBase,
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
