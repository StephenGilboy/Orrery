use std::collections::BTreeSet;

use crate::model::{Diff, RepoPath, Snapshot};

/// Takes the Functions of a File out of both Snapshots if one of the two lacks them though there
/// may be some. Else all those of the other would read as added or removed.
///
/// Each Snapshot comes with the Files whose Functions it lacks. A renamed File is one File.
pub fn leave_out_unread(
    diff: &Diff,
    (base, unread_in_base): (Snapshot, &BTreeSet<RepoPath>),
    (head, unread_in_head): (Snapshot, &BTreeSet<RepoPath>),
) -> (Snapshot, Snapshot) {
    let (mut from_base, mut from_head) = (BTreeSet::new(), BTreeSet::new());
    for file in diff.files() {
        let old = file.base_path();
        if old.is_some_and(|path| unread_in_base.contains(path))
            || unread_in_head.contains(file.path())
        {
            from_base.extend(old);
            from_head.insert(file.path());
        }
    }
    (
        base.without_functions_of(&from_base),
        head.without_functions_of(&from_head),
    )
}
