//! What a Pull request touched: every Package under its folder, with its changed Files by Step and
//! their Function changes.
#![cfg(test)]

mod any_pull_request;
mod happened;
mod listed;
mod packages;
mod refusals;

use core_rules::change::kinds::KindRules;
use core_rules::model::{
    BlobId, CommitId, Content, Diff, FileChange, FileEntry, FileStatus, Function, FunctionId,
    FunctionLines, Hunk, LineCount, LineRange, Package, PackageKind, Packages, PullRequestId,
    QualifiedName, RepoPath, Snapshot,
};
use core_rules::steps::{Steps, steps_of};
use core_rules::touched::{
    ChangedLines, PackageName, Touched, TouchedError, TouchedFile, TouchedPackage, touched,
};
use core_rules::world::Presence;

/// How many lines a File has in a Commit, if it isn't new or gone.
const LINES: u32 = 100;

fn path(text: &str) -> RepoPath {
    RepoPath::new(text).unwrap()
}

/// The first and last line of one side of a Hunk.
type Ends = Option<(u32, u32)>;

fn range(ends: Ends) -> Option<LineRange> {
    ends.map(|(first, last)| LineRange::new(first, last).unwrap())
}

/// A Function on lines of its own: its name, and its first and last line.
type Named<'a> = (&'a str, u32, u32);

/// A File of the Diff, with the Functions it has in each Commit.
#[derive(Debug, Clone)]
struct AFile {
    change: FileChange,
    base: Vec<(String, FunctionLines)>,
    head: Vec<(String, FunctionLines)>,
}

impl AFile {
    fn new(at: &str, status: FileStatus, content: Content, hunks: &[(Ends, Ends)]) -> Self {
        let hunk = |(old, new): &(Ends, Ends)| Hunk::new(range(*old), range(*new)).unwrap();
        let hunks = hunks.iter().map(hunk).collect();
        Self {
            change: FileChange::new(path(at), status, content, hunks).unwrap(),
            base: vec![],
            head: vec![],
        }
    }

    /// The same with these Functions, which are all body.
    fn with(self, base: &[Named<'_>], head: &[Named<'_>]) -> Self {
        let lines = |(name, first, last): &Named<'_>| {
            let body = range(Some((*first, *last)));
            let lines = FunctionLines::new(None, None, body).unwrap();
            ((*name).to_owned(), lines)
        };
        Self {
            base: base.iter().map(lines).collect(),
            head: head.iter().map(lines).collect(),
            ..self
        }
    }
}

/// One line becomes two.
const ONE_TO_TWO: (Ends, Ends) = (Some((3, 3)), Some((3, 4)));

/// A File with one line that became two.
fn changed(at: &str) -> AFile {
    changed_at(at, &[ONE_TO_TWO])
}

fn changed_at(at: &str, hunks: &[(Ends, Ends)]) -> AFile {
    AFile::new(at, FileStatus::Modified, Content::Text, hunks)
}

/// A new File of so many lines.
fn added(at: &str, lines: u32) -> AFile {
    let all = (None, Some((1, lines)));
    AFile::new(at, FileStatus::Added, Content::Text, &[all])
}

/// A File of so many lines that is gone.
fn deleted(at: &str, lines: u32) -> AFile {
    let all = (Some((1, lines)), None);
    AFile::new(at, FileStatus::Deleted, Content::Text, &[all])
}

fn moved(from: &str, to: &str, hunks: &[(Ends, Ends)]) -> AFile {
    let status = FileStatus::Renamed { from: path(from) };
    AFile::new(to, status, Content::Text, hunks)
}

/// The Packages of a Commit, by folder and the name in the manifest.
type Members<'a> = &'a [(&'a str, &'a str)];

/// A Pull request, with the Steps that the app makes.
#[derive(Debug)]
struct PullRequest {
    base: Snapshot,
    head: Snapshot,
    diff: Diff,
    steps: Steps,
}

impl PullRequest {
    fn new(base: Members<'_>, head: Members<'_>, files: &[AFile]) -> Self {
        let on = |side: &AFile, at: Option<&RepoPath>, functions: &[(String, FunctionLines)]| {
            let Some(at) = at else {
                return (vec![], vec![]);
            };
            let content = side.change.content();
            let is_text = content == Content::Text;
            let lines = LineCount::new(if is_text { u64::from(LINES) } else { 0 });
            let blob = BlobId::new(&"c".repeat(40)).unwrap();
            let entry = FileEntry::new(at.clone(), blob, content, lines).unwrap();
            let function = |(name, lines): &(String, FunctionLines)| Function {
                id: FunctionId {
                    path: at.clone(),
                    name: QualifiedName::new(name).unwrap(),
                },
                lines: *lines,
                is_test: false,
            };
            (vec![entry], functions.iter().map(function).collect())
        };
        let in_base = files
            .iter()
            .map(|file| on(file, file.change.base_path(), &file.base));
        let in_head = files.iter().map(|file| {
            let is_there = *file.change.status() != FileStatus::Deleted;
            on(file, is_there.then(|| file.change.path()), &file.head)
        });
        let base = snapshot('b', base, in_base.collect());
        let head = snapshot('e', head, in_head.collect());
        let changes = files.iter().map(|file| file.change.clone()).collect();
        let diff = diff(changes);
        let steps = steps_of(&base, &head, &diff, &KindRules::default()).unwrap();
        Self {
            base,
            head,
            diff,
            steps,
        }
    }

    /// The same Packages in both Commits.
    fn of(packages: Members<'_>, files: &[AFile]) -> Self {
        Self::new(packages, packages, files)
    }

    fn touched(&self) -> Result<Touched, TouchedError> {
        touched(&self.base, &self.head, &self.diff, &self.steps)
    }

    fn told(&self) -> Vec<String> {
        tell(&self.touched().unwrap())
    }
}

fn commit(digit: char) -> CommitId {
    CommitId::new(&digit.to_string().repeat(40)).unwrap()
}

fn diff(files: Vec<FileChange>) -> Diff {
    let ends = PullRequestId {
        base: commit('b'),
        head: commit('e'),
    };
    Diff::new(ends, files, vec![]).unwrap()
}

fn snapshot(
    digit: char,
    packages: Members<'_>,
    files: Vec<(Vec<FileEntry>, Vec<Function>)>,
) -> Snapshot {
    let member = |(folder, name): &(&str, &str)| {
        Package::new(path(folder), name, PackageKind::Crate).unwrap()
    };
    let (entries, functions): (Vec<_>, Vec<_>) = files.into_iter().unzip();
    Snapshot::new(
        commit(digit),
        Packages::new(packages.iter().map(member).collect()).unwrap(),
        entries.concat(),
        functions.concat(),
        vec![],
    )
    .unwrap()
}

/// The list in words: a line for each folder, Package, Step, File and Function, and one for the
/// Packages of a folder that weren't touched.
fn tell(list: &Touched) -> Vec<String> {
    let mut told = vec![];
    for folder in &list.folders {
        let path = folder.path.as_ref().map_or("", RepoPath::as_str);
        told.push(format!("{path}/"));
        for package in &folder.touched {
            tell_package(package, &mut told);
        }
        if !folder.others.is_empty() {
            let names: Vec<_> = folder.others.iter().map(name).collect();
            told.push(format!("  not touched: {}", names.join(", ")));
        }
    }
    tell_package(&list.root, &mut told);
    told
}

fn name(package: &PackageName) -> String {
    let manifest = package.manifest.as_ref();
    let manifest = manifest.map_or(String::new(), |name| format!(" [{name}]"));
    format!("{}{manifest}", package.folder)
}

fn lines(lines: ChangedLines) -> String {
    format!("+{} -{}", lines.added.get(), lines.removed.get())
}

fn tell_package(package: &TouchedPackage, told: &mut Vec<String>) {
    let mut line = format!("  {} {}", name(&package.name), lines(package.lines));
    line += match package.presence {
        Presence::InBoth => "",
        Presence::OnlyBase => ", only in the base",
        Presence::OnlyHead => ", only in the head",
    };
    if !package.moved_out.is_empty() {
        let paths: Vec<_> = package.moved_out.iter().map(RepoPath::as_str).collect();
        line += &format!(", moved out: {}", paths.join(", "));
    }
    told.push(line);
    for step in &package.steps {
        let (number, kind) = (step.step, step.kind);
        told.push(format!(
            "    step {number}, {kind:?}, {}",
            lines(step.lines)
        ));
        for file in &step.files {
            tell_file(file, told);
        }
    }
}

fn tell_file(file: &TouchedFile, told: &mut Vec<String>) {
    let status = match &file.status {
        FileStatus::Added => "new".to_owned(),
        FileStatus::Deleted => "removed".to_owned(),
        FileStatus::Modified => "changed".to_owned(),
        FileStatus::Renamed { from } => format!("moved from {from}"),
    };
    told.push(format!(
        "      {} {status} {}",
        file.in_package,
        lines(file.lines)
    ));
    for function in &file.functions {
        let change = &function.change;
        let (added, removed) = (change.added(), change.removed());
        let lines = lines(ChangedLines { added, removed });
        told.push(format!(
            "        {} {:?} {lines}",
            change.id().name,
            change.edit()
        ));
    }
}
