use std::collections::BTreeMap;

use super::FunctionsError;
use super::holders::{Part, holders};
use crate::model::{
    CommitId, Diff, FileChange, FileStatus, Function, FunctionChange, FunctionEdit, FunctionLines,
    Hunk, LineCount, QualifiedName, RepoPath, Snapshot,
};

/// What happened to the Functions of one File of a Diff, and its changed lines outside them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileFunctions {
    path: RepoPath,
    changes: Vec<FunctionChange>,
    added_outside: LineCount,
    removed_outside: LineCount,
}

impl FileFunctions {
    /// The path its File has in the Diff: the one in the head, or in the base if it is deleted.
    pub fn path(&self) -> &RepoPath {
        &self.path
    }

    /// Its Function changes, by the first line of each Function in its own Commit, then by name.
    pub fn changes(&self) -> &[FunctionChange] {
        &self.changes
    }

    /// How many added lines are in no Function.
    pub fn added_outside(&self) -> LineCount {
        self.added_outside
    }

    /// How many removed lines are in no Function.
    pub fn removed_outside(&self) -> LineCount {
        self.removed_outside
    }
}

/// What happened to the Functions of each File of the Diff, in the Diff's order.
///
/// Functions are matched by name within a File, a renamed one included (D-47). Every changed line
/// counts once, for one Function or for its File (D-75).
///
/// Refuses a Snapshot of another Commit than the Diff's, and a File of the Diff that its
/// Snapshot lacks.
pub fn function_changes(
    base: &Snapshot,
    head: &Snapshot,
    diff: &Diff,
) -> Result<Vec<FileFunctions>, FunctionsError> {
    let ends = diff.pull_request();
    refuse_other_commit(&ends.base, base)?;
    refuse_other_commit(&ends.head, head)?;
    let of_file = |file: &FileChange| {
        let old = functions_at(base, file.base_path())?;
        let head_path = (*file.status() != FileStatus::Deleted).then(|| file.path());
        let new = functions_at(head, head_path)?;
        of_file(file, old, new)
    };
    diff.files().iter().map(of_file).collect()
}

fn refuse_other_commit(expected: &CommitId, snapshot: &Snapshot) -> Result<(), FunctionsError> {
    if expected == snapshot.commit() {
        return Ok(());
    }
    Err(FunctionsError::OtherCommit {
        expected: expected.clone(),
        found: snapshot.commit().clone(),
    })
}

/// The Functions of the File at a path, and none if this side has no File.
fn functions_at<'a>(
    snapshot: &'a Snapshot,
    path: Option<&RepoPath>,
) -> Result<&'a [Function], FunctionsError> {
    let Some(path) = path else {
        return Ok(&[]);
    };
    if snapshot.file(path).is_none() {
        return Err(FunctionsError::FileMissing(path.clone()));
    }
    Ok(snapshot.functions_in(path))
}

/// The changed lines of one Function, or those outside every Function.
#[derive(Default)]
struct Changed {
    /// The strongest part that one of them is in.
    part: Option<Part>,
    added: u64,
    removed: u64,
}

fn of_file(
    file: &FileChange,
    base: &[Function],
    head: &[Function],
) -> Result<FileFunctions, FunctionsError> {
    // With no Hunks the bytes are the same or one side is not text, so nothing is known to have
    // happened to a Function, whatever Functions the two sides have (D-75).
    let (base, head) = match file.hunks() {
        [] => (&[][..], &[][..]),
        _ => (base, head),
    };
    let (lines, outside) = count(file.hunks(), base, head);

    let mut changes = Vec::new();
    let mut push = |function: &Function, edit, changed: Option<&Changed>| {
        let (added, removed) = changed.map_or((0, 0), |lines| (lines.added, lines.removed));
        let (added, removed) = (LineCount::new(added), LineCount::new(removed));
        let id = function.id.clone();
        let change = FunctionChange::new(id, edit, function.is_test, added, removed)?;
        changes.push((function.lines.first(), change));
        Ok::<_, FunctionsError>(())
    };
    let mut only_in_base: BTreeMap<_, _> = base.iter().map(|f| (&f.id.name, f)).collect();
    for new in head {
        let changed = lines.get(&new.id.name);
        match only_in_base.remove(&new.id.name) {
            None => push(new, FunctionEdit::Added, changed)?,
            Some(old) => {
                if let Some(part) = changed.and_then(|lines| lines.part) {
                    push(new, edit(part, old.lines, new.lines), changed)?;
                }
            }
        }
    }
    for (name, old) in only_in_base {
        push(old, FunctionEdit::Removed, lines.get(name))?;
    }
    changes.sort_by(|(one_line, one), (other_line, other)| {
        (one_line, &one.id().name).cmp(&(other_line, &other.id().name))
    });

    Ok(FileFunctions {
        path: file.path().clone(),
        changes: changes.into_iter().map(|(_, change)| change).collect(),
        added_outside: LineCount::new(outside.added),
        removed_outside: LineCount::new(outside.removed),
    })
}

/// The changed lines of each Function, by name, and those outside every Function.
fn count<'a>(
    hunks: &[Hunk],
    base: &'a [Function],
    head: &'a [Function],
) -> (BTreeMap<&'a QualifiedName, Changed>, Changed) {
    let removed = holders(base, hunks.iter().filter_map(|hunk| hunk.old_range()));
    let added = holders(head, hunks.iter().filter_map(|hunk| hunk.new_range()));
    let lines = removed.map(|holder| (holder, 0, 1));
    let lines = lines.chain(added.map(|holder| (holder, 1, 0)));

    let mut by_name: BTreeMap<_, Changed> = BTreeMap::new();
    let mut outside = Changed::default();
    for (holder, added, removed) in lines {
        let part = holder.map(|(_, part)| part);
        let changed = match holder {
            Some((function, _)) => by_name.entry(&function.id.name).or_default(),
            None => &mut outside,
        };
        changed.part = changed.part.max(part);
        changed.added += added;
        changed.removed += removed;
    }
    (by_name, outside)
}

/// What happened to a Function of both Commits, from the strongest part that changed.
fn edit(part: Part, old: FunctionLines, new: FunctionLines) -> FunctionEdit {
    // On one line the signature can't be told from the body, and body is right more often (D-47).
    let on_one_line = old.signature().is_none() || new.signature().is_none();
    match part {
        Part::Doc => FunctionEdit::DocOnly,
        Part::Signature if !on_one_line => FunctionEdit::Signature,
        Part::Signature | Part::Body => FunctionEdit::Body,
    }
}
