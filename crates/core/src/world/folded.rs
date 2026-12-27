use std::collections::BTreeSet;

use super::World;
use crate::change::lines::changes_in;
use crate::map::BlockId;
use crate::steps::Step;

/// The things of a World in which this Step changed something and all of that is folded, by the
/// changes that are (D-158): Functions, Files, groups and the System.
///
/// `folded` has the ids that [`changes_in`] gives. The lines outside every Function of a File have
/// that of the File, but fold it only together with every Function that changed in it. A File
/// without a change, such as one that was only renamed, has nothing to fold, so neither it nor what
/// holds it is among them.
pub fn folded_things(world: &World, step: &Step, folded: &BTreeSet<BlockId>) -> BTreeSet<BlockId> {
    let mut all = BTreeSet::new();
    let (mut open, mut closed) = (BTreeSet::new(), BTreeSet::new());
    for file in step.files() {
        let id = BlockId::file(file.change().path());
        let mut changes: Vec<_> = changes_in(file).into_iter().map(|it| it.id).collect();
        let is_folded = !changes.is_empty() && changes.iter().all(|it| folded.contains(it));
        changes.retain(|it| *it != id && folded.contains(it));
        all.extend(changes);
        if is_folded { &mut closed } else { &mut open }.insert(id);
    }
    let is_of = |files: &BTreeSet<BlockId>, group: &super::Group| {
        let mut its = group.files.iter();
        its.any(|file| files.contains(&file.thing.id))
    };
    let groups = world.groups.iter();
    let groups = groups.filter(|group| is_of(&closed, group) && !is_of(&open, group));
    all.extend(groups.map(|group| group.thing.id.clone()));
    if open.is_empty() && !closed.is_empty() {
        all.insert(BlockId::system());
    }
    all.append(&mut closed);
    all
}
