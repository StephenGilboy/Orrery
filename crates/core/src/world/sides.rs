use crate::inside::Sides;
use crate::map::BlockId;
use crate::model::{Function, RepoPath, Snapshot};
use crate::steps::Steps;

/// The Function with this id as each of the two Commits has it, at the path that its File has
/// there (D-164). None for any other id, and for a Function that neither has.
///
/// The id is the one it has in the [`World`](super::World), whether it is drawn there or not. So
/// the old path of a renamed File leads nowhere, unless another File has come to it.
///
/// Which File goes with which is the same as in `pairs`, here for one File alone.
pub fn function_in_commits<'a>(
    id: &BlockId,
    base: &'a Snapshot,
    head: &'a Snapshot,
    steps: &Steps,
) -> Option<Sides<&'a Function>> {
    let (path, name) = id.as_function()?;
    let of = |snapshot: &'a Snapshot, path: &RepoPath| {
        let mut functions = snapshot.functions_in(path).iter();
        functions.find(|function| function.id.name == *name)
    };
    let files = || steps.as_slice().iter().flat_map(|step| step.files());
    let mut changes = files().map(|file| file.change());
    if let Some(change) = changes.find(|change| change.path() == path) {
        let old = change.base_path().and_then(|old| of(base, old));
        // A deleted File is not in the head.
        return Sides::of(old, of(head, path));
    }
    if files().any(|file| file.change().old_path() == Some(path)) {
        return None;
    }
    // Its bytes are the same in both, so what one of them could read is in both (D-140).
    let function = of(head, path).or_else(|| of(base, path))?;
    let of_file = |snapshot: &Snapshot| snapshot.file(path).map(|_| function);
    Sides::of(of_file(base), of_file(head))
}
