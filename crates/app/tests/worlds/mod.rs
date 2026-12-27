//! Worlds to draw. The Core puts them in place, from Pull requests made up here, so that they can't
//! drift from what it does.

use core_rules::change::kinds::KindRules;
use core_rules::map::SlotTable;
use core_rules::model::{
    BlobId, CommitId, Content, Diff, FileChange, FileEntry, FileStatus, Function, FunctionId,
    FunctionLines, Hunk, LineCount, LineNumber, LineRange, Package, PackageKind, Packages,
    PullRequestId, QualifiedName, RepoPath, Snapshot,
};
use core_rules::steps::steps_of;
use core_rules::world::{Opened, World, place_world};

/// Each File of Polyphony at #565 that has a Function which isn't a test: its path, and then the
/// names of these Functions, or how many there are.
const FILES: &str = include_str!("files-of-565.txt");

/// The folder and the name of each Package, and its lines of code.
const PACKAGES: [(&str, &str, u64); 32] = [
    ("crates/antiphon-core", "antiphon-core", 10083),
    ("crates/antiphon-wasm", "antiphon-wasm", 4113),
    ("crates/arpeggio-core", "arpeggio-core", 5961),
    ("crates/arpeggio-wasm", "arpeggio-wasm", 1480),
    ("crates/counterpoint", "counterpoint", 29957),
    ("crates/counterpoint-wasm", "counterpoint-wasm", 4091),
    ("crates/fugue-core", "fugue-core", 22260),
    ("crates/fugue-wasm", "fugue-wasm", 7288),
    ("crates/repertoire-core", "repertoire-core", 12686),
    ("crates/repertoire-wasm", "repertoire-wasm", 7830),
    ("crates/subject-id", "subject-id", 480),
    (
        "edge/packages/a11y-testkit",
        "@polyphony/a11y-testkit",
        7614,
    ),
    ("edge/packages/antiphon", "@polyphony/antiphon", 3021),
    ("edge/packages/backup", "@polyphony/backup", 2409),
    (
        "edge/packages/counterpoint",
        "@polyphony/counterpoint",
        6642,
    ),
    ("edge/packages/fugue", "@polyphony/fugue", 7978),
    ("edge/packages/logging", "@polyphony/logging", 387),
    ("edge/packages/repertoire", "@polyphony/repertoire", 3113),
    ("edge/packages/site-shell", "@polyphony/site-shell", 36),
    ("edge/packages/testkit", "@polyphony/testkit", 1501),
    ("edge/packages/tonic", "@polyphony/tonic", 4695),
    ("edge/packages/wasm-runtime", "@polyphony/wasm-runtime", 390),
    ("edge/workers/backup", "@polyphony/backup-worker", 648),
    ("edge/workers/cadence", "@polyphony/cadence", 10522),
    ("edge/workers/fermata", "@polyphony/fermata", 20981),
    ("edge/workers/mail-capture", "@polyphony/mail-capture", 1473),
    (
        "edge/workers/motif-antiphon",
        "@polyphony/motif-antiphon",
        2439,
    ),
    ("edge/workers/motif-echo", "@polyphony/motif-echo", 1556),
    ("edge/workers/motif-fugue", "@polyphony/motif-fugue", 8565),
    (
        "edge/workers/motif-repertoire",
        "@polyphony/motif-repertoire",
        5886,
    ),
    ("edge/workers/motif-tonic", "@polyphony/motif-tonic", 3645),
    ("edge/workers/overture", "@polyphony/overture", 16289),
];
const LINES_OF_THE_ROOT: u64 = 1094;

pub const CALLS: &str = "crates/counterpoint/src/calls.rs";
const BEHAVIOUR: &str = "crates/counterpoint/tests/calls_behaviour.rs";

/// Which Commit has a Function or a File, and whether its code changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edit {
    /// Both, and nothing changed.
    Same,
    /// Both, and its lines changed.
    Changed,
    /// Both, and the comment above a Function changed, which is its first line.
    Comment,
    /// The head alone.
    Added,
    /// The base alone.
    Removed,
}

/// A File of a Pull request, with its Functions in the order of the code.
#[derive(Debug, Clone)]
pub struct MadeFile {
    pub path: String,
    pub edit: Edit,
    /// Those with a name that begins with `test_` are tests, in a File of code too.
    pub functions: Vec<(String, Edit)>,
}

impl MadeFile {
    pub fn new(path: &str, edit: Edit, functions: &[(&str, Edit)]) -> Self {
        let functions = functions
            .iter()
            .map(|(name, edit)| ((*name).to_owned(), *edit));
        Self {
            path: path.to_owned(),
            edit,
            functions: functions.collect(),
        }
    }
}

/// All of Polyphony's Files with code, and none changed.
fn files_of_565() -> Vec<MadeFile> {
    let file = |line: &str| {
        let mut words = line.split(' ');
        let path = words.next().unwrap();
        let names: Vec<_> = words.collect();
        let names = match names[..] {
            [count] if count.parse::<usize>().is_ok() => {
                let count = count.parse().unwrap();
                (1..=count).map(|i| format!("function_{i}")).collect()
            }
            _ => names.into_iter().map(str::to_owned).collect::<Vec<_>>(),
        };
        MadeFile {
            path: path.to_owned(),
            edit: Edit::Same,
            functions: names.into_iter().map(|name| (name, Edit::Same)).collect(),
        }
    };
    FILES.lines().map(file).collect()
}

/// Polyphony's pull request #565, `ca7b004` to `bafd109`: its Packages and Files with their real
/// names, and what it changed.
pub fn pull_request_565() -> World {
    let mut files = files_of_565();
    let calls = files.iter_mut().find(|file| file.path == CALLS).unwrap();
    calls.edit = Edit::Changed;
    for (name, edit) in &mut calls.functions {
        if name == "claims_for_routed" {
            *edit = Edit::Changed;
        }
    }
    files.push(MadeFile::new(
        BEHAVIOUR,
        Edit::Changed,
        &[
            (
                "claims_are_built_then_scopes_are_the_routed_motifs",
                Edit::Removed,
            ),
            ("claims_are_built_then_the_scope_is_the_tools", Edit::Added),
            ("call_rules_apply", Edit::Changed),
        ],
    ));
    for path in [
        "GLOSSARY.md",
        "development/backlog/followups/FU-0878-claims-carry-only-the-tools-scope.md",
        "development/backlog/pr-notes/CTR-0011.md",
        "development/threat-model.md",
        "crates/counterpoint-wasm/tests/entry_points.rs",
        "edge/packages/counterpoint/test/acceptance.test.ts",
        "edge/packages/counterpoint/test/policy.test.ts",
        "edge/packages/counterpoint/test/security.test.ts",
    ] {
        files.push(MadeFile::new(path, Edit::Changed, &[]));
    }
    world_of(&PACKAGES, LINES_OF_THE_ROOT, &files)
}

/// The same System with as many changed Files as pull request #538 has: 39 of code, 18 of tests
/// and 7 of paper trail. Which ones is made up, spread over all applications.
pub fn pull_request_538() -> World {
    let mut files = files_of_565();
    let apart = files.len() / 39;
    for file in files.iter_mut().step_by(apart).take(39) {
        file.edit = Edit::Changed;
        file.functions[0].1 = Edit::Changed;
    }
    for (number, (folder, ..)) in PACKAGES.iter().take(18).enumerate() {
        let path = format!("{folder}/tests/behaviour_{number}.rs");
        files.push(MadeFile::new(
            &path,
            Edit::Changed,
            &[("it_holds", Edit::Changed)],
        ));
    }
    for number in 0..7 {
        let path = format!("development/backlog/pr-notes/CTR-{number:04}.md");
        files.push(MadeFile::new(&path, Edit::Changed, &[]));
    }
    world_of(&PACKAGES, LINES_OF_THE_ROOT, &files)
}

/// The World of a Pull request with these Packages, by folder, name and lines, and these Files.
/// What is left of a Package's lines is in a File that isn't drawn.
pub fn world_of(packages: &[(&str, &str, u64)], root_lines: u64, files: &[MadeFile]) -> World {
    let commits = Commits::new(packages, root_lines, files);
    let [base, head] = [false, true].map(|is_head| commits.snapshot(is_head));
    let pull_request = PullRequestId {
        base: base.commit().clone(),
        head: head.commit().clone(),
    };
    let changes = files.iter().filter(|file| file.edit != Edit::Same);
    let diff = Diff::new(pull_request, changes.map(change).collect(), vec![]).unwrap();
    let rules = KindRules::default();
    let steps = steps_of(&base, &head, &diff, &rules).unwrap();
    let opened = Opened {
        base: &base,
        head: &head,
        diff: &diff,
        steps: &steps,
        rules: &rules,
    };
    place_world(&opened, &SlotTable::default()).unwrap().0
}

fn path(text: &str) -> RepoPath {
    RepoPath::new(text).unwrap()
}

/// The lines of the Function at this place in its File, the same in both Commits. Four of them
/// share a hundred lines, so that some are long and others short, and the last line is in none.
fn lines(place: usize) -> LineRange {
    let (first, count) = [(1, 3), (5, 9), (15, 20), (36, 64)][place % 4];
    let first = first + 100 * u32::try_from(place / 4).unwrap();
    LineRange::new(first, first + count - 1).unwrap()
}

/// The first of these lines, which is a comment where that is what changed, and all others.
fn comment_and_code(place: usize) -> (LineRange, LineRange) {
    let [first, last] = [lines(place).first(), lines(place).last()].map(LineNumber::get);
    let range = |first, last| LineRange::new(first, last).unwrap();
    (range(first, first), range(first + 1, last))
}

/// How many lines a File has, in each Commit that has it.
fn length(file: &MadeFile) -> u64 {
    100 * u64::try_from(file.functions.len().div_ceil(4).max(1)).unwrap()
}

/// A File changes in all lines of each Function that does, or in its line 100, which no Function
/// has. One that comes or goes does so with all its lines.
fn change(file: &MadeFile) -> FileChange {
    let (is_new, is_gone) = (file.edit == Edit::Added, file.edit == Edit::Removed);
    let status = match file.edit {
        Edit::Added => FileStatus::Added,
        Edit::Removed => FileStatus::Deleted,
        Edit::Same | Edit::Changed | Edit::Comment => FileStatus::Modified,
    };
    // As many lines go as come, so that what is below them stays where it is.
    let hunk = |range: LineRange| {
        let (removed, added) = ((!is_new).then_some(range), (!is_gone).then_some(range));
        Hunk::new(removed, added).unwrap()
    };
    let functions = file.functions.iter().enumerate();
    let changed = functions.filter(|(_, (_, edit))| *edit != Edit::Same);
    let changed = changed.map(|(place, (_, edit))| {
        hunk(if *edit == Edit::Comment {
            comment_and_code(place).0
        } else {
            lines(place)
        })
    });
    let mut hunks: Vec<_> = changed.collect();
    if is_new || is_gone {
        let last = u32::try_from(length(file)).unwrap();
        hunks = vec![hunk(LineRange::new(1, last).unwrap())];
    } else if hunks.is_empty() {
        hunks.push(hunk(LineRange::new(100, 100).unwrap()));
    }
    FileChange::new(path(&file.path), status, Content::Text, hunks).unwrap()
}

struct Commits<'a> {
    members: Packages,
    /// Each Package's folder and lines, the root's too.
    lines: Vec<(&'a str, u64)>,
    files: &'a [MadeFile],
}

impl<'a> Commits<'a> {
    fn new(packages: &[(&'a str, &str, u64)], root_lines: u64, files: &'a [MadeFile]) -> Self {
        let member = |(folder, name, _): &(&str, &str, u64)| {
            let kind = if name.starts_with('@') {
                PackageKind::Npm
            } else {
                PackageKind::Crate
            };
            Package::new(path(folder), name, kind).unwrap()
        };
        let mut lines: Vec<_> = packages
            .iter()
            .map(|(at, _, lines)| (*at, *lines))
            .collect();
        lines.push(("", root_lines));
        Self {
            members: Packages::new(packages.iter().map(member).collect()).unwrap(),
            lines,
            files,
        }
    }

    fn snapshot(&self, is_head: bool) -> Snapshot {
        let missing = if is_head { Edit::Removed } else { Edit::Added };
        let there: Vec<_> = self
            .files
            .iter()
            .filter(|file| file.edit != missing)
            .collect();
        let entry = |at: &str, lines: u64| {
            let blob = BlobId::new(&"c".repeat(40)).unwrap();
            FileEntry::new(path(at), blob, Content::Text, LineCount::new(lines)).unwrap()
        };
        let mut entries: Vec<_> = there
            .iter()
            .map(|file| entry(&file.path, length(file)))
            .collect();
        entries.extend(self.lines.iter().map(|(folder, lines)| {
            let slash = if folder.is_empty() { "" } else { "/" };
            let is_of_it = |file: &&&MadeFile| {
                let root = self.members.of(&path(&file.path)).root().to_string();
                root == *folder && !file.path.ends_with(".md")
            };
            let its: u64 = there.iter().filter(is_of_it).map(|file| length(file)).sum();
            entry(
                &format!("{folder}{slash}build.rs"),
                lines.saturating_sub(its),
            )
        }));
        let functions = there.iter().flat_map(|file| {
            let its = file.functions.iter().enumerate();
            let its = its.filter(|(_, (_, edit))| *edit != missing);
            its.map(|(place, (name, edit))| Function {
                id: FunctionId {
                    path: path(&file.path),
                    name: QualifiedName::new(name).unwrap(),
                },
                lines: if *edit == Edit::Comment {
                    let (comment, code) = comment_and_code(place);
                    FunctionLines::new(Some(comment), None, Some(code)).unwrap()
                } else {
                    FunctionLines::new(None, None, Some(lines(place))).unwrap()
                },
                is_test: name.starts_with("test_"),
            })
        });
        Snapshot::new(
            CommitId::new(&if is_head { "b" } else { "a" }.repeat(40)).unwrap(),
            self.members.clone(),
            entries,
            functions.collect(),
            vec![],
        )
        .unwrap()
    }
}
