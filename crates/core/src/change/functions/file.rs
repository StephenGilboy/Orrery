use std::collections::BTreeMap;

use super::FunctionsError;
use super::holders::{Part, holders};
use crate::model::{
    CommitId, Diff, FileChange, FileStatus, Function, FunctionChange, FunctionEdit, FunctionLines,
    Hunk, LineCount, LineNumber, QualifiedName, RepoPath, Snapshot,
};

/// What happened to the Functions of one File of a Diff, and its changed lines outside them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileFunctions {
    path: RepoPath,
    changes: Vec<FunctionChange>,
    added: Vec<Run<usize>>,
    removed: Vec<Run<usize>>,
    added_outside: LineCount,
    removed_outside: LineCount,
}

/// Changed lines that follow each other on one side and are all of one Function: its name, and
/// later the place of its change in the list. The runs of a side go down the File.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Run<T> {
    first: u32,
    last: u32,
    of: T,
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

    /// The change that a line of the base counts for. None if it is in no Function, or wasn't
    /// removed.
    pub fn of_removed_line(&self, line: LineNumber) -> Option<&FunctionChange> {
        self.change_at(&self.removed, line)
    }

    /// The change that a line of the head counts for. None if it is in no Function, or wasn't
    /// added.
    pub fn of_added_line(&self, line: LineNumber) -> Option<&FunctionChange> {
        self.change_at(&self.added, line)
    }

    fn change_at(&self, runs: &[Run<usize>], line: LineNumber) -> Option<&FunctionChange> {
        let line = line.get();
        let run = runs.get(runs.partition_point(|run| run.last < line))?;
        if run.first > line {
            return None;
        }
        self.changes.get(run.of)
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
    let counted = count(file.hunks(), base, head);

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
        let changed = counted.by_name.get(&new.id.name);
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
        push(old, FunctionEdit::Removed, counted.by_name.get(name))?;
    }
    changes.sort_by(|(one_line, one), (other_line, other)| {
        (one_line, &one.id().name).cmp(&(other_line, &other.id().name))
    });

    let changes: Vec<_> = changes.into_iter().map(|(_, change)| change).collect();
    let places = changes.iter().enumerate();
    let places: BTreeMap<_, _> = places.map(|(at, change)| (&change.id().name, at)).collect();
    // Every Function with a changed line has a change in the list.
    let placed = |run: Run<&QualifiedName>| {
        let of = *places.get(run.of)?;
        Some(Run {
            first: run.first,
            last: run.last,
            of,
        })
    };
    let added = counted.added.into_iter().filter_map(placed).collect();
    let removed = counted.removed.into_iter().filter_map(placed).collect();
    Ok(FileFunctions {
        path: file.path().clone(),
        changes,
        added,
        removed,
        added_outside: LineCount::new(counted.outside.added),
        removed_outside: LineCount::new(counted.outside.removed),
    })
}

/// The changed lines of a File: how many each Function has, how many are in none, and the runs
/// of each side.
struct Counted<'a> {
    by_name: BTreeMap<&'a QualifiedName, Changed>,
    outside: Changed,
    added: Vec<Run<&'a QualifiedName>>,
    removed: Vec<Run<&'a QualifiedName>>,
}

fn count<'a>(hunks: &[Hunk], base: &'a [Function], head: &'a [Function]) -> Counted<'a> {
    let mut counted = Counted {
        by_name: BTreeMap::new(),
        outside: Changed::default(),
        added: Vec::new(),
        removed: Vec::new(),
    };
    for (line, holder) in holders(base, hunks.iter().filter_map(|hunk| hunk.old_range())) {
        counted.changed(holder).removed += 1;
        extend(&mut counted.removed, line, holder);
    }
    for (line, holder) in holders(head, hunks.iter().filter_map(|hunk| hunk.new_range())) {
        counted.changed(holder).added += 1;
        extend(&mut counted.added, line, holder);
    }
    counted
}

impl<'a> Counted<'a> {
    /// Where a line counts that this Function has in this part, or that is in none.
    fn changed(&mut self, holder: Option<(&'a Function, Part)>) -> &mut Changed {
        let Some((function, part)) = holder else {
            return &mut self.outside;
        };
        let changed = self.by_name.entry(&function.id.name).or_default();
        changed.part = changed.part.max(Some(part));
        changed
    }
}

/// Puts the next line of a side into its last run, or into a new one.
fn extend<'a>(
    runs: &mut Vec<Run<&'a QualifiedName>>,
    line: u32,
    holder: Option<(&'a Function, Part)>,
) {
    let Some((Function { id, .. }, _)) = holder else {
        return;
    };
    match runs.last_mut() {
        Some(run) if run.of == &id.name && run.last + 1 == line => run.last = line,
        _ => runs.push(Run {
            first: line,
            last: line,
            of: &id.name,
        }),
    }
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
