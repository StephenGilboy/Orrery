//! Scenes to draw. The Core lays them out, from Pull requests made up here, so that they can't
//! drift from what it does.

use core_rules::map::{
    Block, BlockId, BlockState, Change, Label, Plate, PlateName, Scene, Sheet, SlotTable, lay_out,
};
use core_rules::model::{
    BlobId, CommitId, Content, Diff, FileChange, FileEntry, FileStatus, Function, FunctionChange,
    FunctionEdit, FunctionId, FunctionLines, Kind, LineCount, LineRange, Package, PackageKind,
    Packages, PullRequestId, QualifiedName, RepoPath, Snapshot,
};

/// Folder, name and lines of a Package.
type MadePackage<'a> = (&'a str, &'a str, u64);
/// Path, Kind and lines of a File, and what happened to it.
type MadeFile<'a> = (&'a str, Kind, u64, FileStatus);
/// File and name of a Function, what happened to it, its first line and how many it has.
type MadeFunction<'a> = (&'a str, &'a str, FunctionEdit, u32, u32);

/// The Packages of Polyphony at its pull request #565, in the order of their slots.
const PACKAGES: [MadePackage<'_>; 32] = [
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

const ROOT_LINES: u64 = 1094;

const CALLS: &str = "crates/counterpoint/src/calls.rs";
const BEHAVIOUR: &str = "crates/counterpoint/tests/calls_behaviour.rs";

const FILES: [(&str, Kind, u64); 10] = [
    ("GLOSSARY.md", Kind::PaperTrail, 385),
    (
        "development/backlog/followups/FU-0878-claims-carry-only-the-tools-scope.md",
        Kind::PaperTrail,
        11,
    ),
    (
        "development/backlog/pr-notes/CTR-0011.md",
        Kind::PaperTrail,
        95,
    ),
    ("development/threat-model.md", Kind::PaperTrail, 95),
    (CALLS, Kind::Code, 526),
    (BEHAVIOUR, Kind::Tests, 1195),
    (
        "crates/counterpoint-wasm/tests/entry_points.rs",
        Kind::Tests,
        852,
    ),
    (
        "edge/packages/counterpoint/test/acceptance.test.ts",
        Kind::Tests,
        157,
    ),
    (
        "edge/packages/counterpoint/test/policy.test.ts",
        Kind::Tests,
        235,
    ),
    (
        "edge/packages/counterpoint/test/security.test.ts",
        Kind::Tests,
        453,
    ),
];

const FUNCTIONS: [MadeFunction<'_>; 8] = [
    (CALLS, "claims_for_call", FunctionEdit::DocOnly, 100, 67),
    (CALLS, "claims_for_routed", FunctionEdit::Body, 200, 29),
    (
        BEHAVIOUR,
        "given_a_token_allowing_the_tool_when_claims_are_built_then_audience_scopes_and_times_are_the_routed_motifs",
        FunctionEdit::Removed,
        100,
        15,
    ),
    (
        BEHAVIOUR,
        "given_a_token_allowing_the_tool_when_claims_are_built_then_audience_and_times_are_the_routed_motifs_and_the_scope_is_the_tools",
        FunctionEdit::Added,
        101,
        15,
    ),
    (
        BEHAVIOUR,
        "given_a_tool_of_another_motif_when_claims_are_built_then_their_audience_follows_the_tool",
        FunctionEdit::Removed,
        130,
        8,
    ),
    (
        BEHAVIOUR,
        "given_a_tool_of_another_motif_when_claims_are_built_then_their_audience_and_scope_follow_the_tool",
        FunctionEdit::Added,
        131,
        14,
    ),
    (
        BEHAVIOUR,
        "given_a_token_with_a_read_and_a_write_scope_when_claims_are_built_for_a_read_tool_then_a_write_tool_refuses_them",
        FunctionEdit::Added,
        150,
        35,
    ),
    (
        BEHAVIOUR,
        "given_bound_motifs_when_routing_and_issuing_claims_then_counterpoints_call_rules_apply",
        FunctionEdit::Body,
        200,
        64,
    ),
];

/// Polyphony's pull request #565, `ca7b004` to `bafd109`: 33 Packages, ten Files and eight
/// Functions, with their real names, Kinds and line counts.
pub fn pull_request_565() -> Scene {
    let files = FILES.map(|(path, kind, lines)| (path, kind, lines, FileStatus::Modified));
    laid_out(&PACKAGES, ROOT_LINES, &files, &FUNCTIONS)
}

/// The Files Blocks of this Kind of #565, which are those of one of its three Steps.
pub fn files_of(kind: Kind) -> Vec<BlockId> {
    let files = FILES.iter().filter(|(_, its, _)| *its == kind);
    files.map(|(path, ..)| file_id(path)).collect()
}

/// So many Packages, the root among them, and changed Files and Functions of code.
pub fn crowd(packages: u32, files: u32, functions: u32) -> Scene {
    let folders: Vec<_> = (1..packages)
        .map(|i| format!("crates/package-{i:03}"))
        .collect();
    let paths: Vec<_> = (0..files).map(|i| format!("src/file_{i:03}.rs")).collect();
    let names: Vec<_> = (0..functions).map(|i| format!("function_{i:03}")).collect();
    let packages: Vec<_> = folders
        .iter()
        .map(|folder| (&**folder, &folder[7..], 500))
        .collect();
    let files: Vec<_> = paths
        .iter()
        .map(|path| (&**path, Kind::Code, 10_000, FileStatus::Modified))
        .collect();
    let functions: Vec<_> = (0..)
        .zip(&names)
        .map(|(i, name)| (&*paths[0], &**name, FunctionEdit::Body, 1 + 10 * i, 9))
        .collect();
    let root_lines = 10_000 * u64::from(u32::try_from(files.len()).unwrap());
    laid_out(&packages, root_lines, &files, &functions)
}

/// The Scene of a Pull request with these. Every line of a Package that is in none of the Files
/// is in one that did not change.
fn laid_out(
    packages: &[MadePackage<'_>],
    root_lines: u64,
    files: &[MadeFile<'_>],
    functions: &[MadeFunction<'_>],
) -> Scene {
    let path = |text: &str| RepoPath::new(text).unwrap();
    let id = |at: &str, name: &str| FunctionId {
        path: path(at),
        name: QualifiedName::new(name).unwrap(),
    };
    let member = |(folder, name, _): &MadePackage<'_>| {
        let kind = if name.starts_with('@') {
            PackageKind::Npm
        } else {
            PackageKind::Crate
        };
        Package::new(path(folder), name, kind).unwrap()
    };
    let members = Packages::new(packages.iter().map(member).collect()).unwrap();
    let entry = |at: &str, lines: u64| {
        let blob = BlobId::new(&"c".repeat(40)).unwrap();
        FileEntry::new(path(at), blob, Content::Text, LineCount::new(lines)).unwrap()
    };
    let counted: Vec<_> = files
        .iter()
        .filter(|(at, ..)| !at.ends_with(".md"))
        .map(|(at, _, lines, _)| (members.of(&path(at)).root().to_string(), *lines))
        .collect();
    let unchanged = |folder: &str, lines: u64| {
        let its = counted.iter().filter(|(root, _)| root == folder);
        let changed: u64 = its.map(|(_, lines)| lines).sum();
        let folder = if folder.is_empty() {
            String::new()
        } else {
            format!("{folder}/")
        };
        entry(&format!("{folder}unchanged.rs"), lines - changed)
    };
    let commit = |is_head| CommitId::new(&if is_head { "b" } else { "a" }.repeat(40)).unwrap();
    let snapshot = |is_head: bool| {
        let missing_edit = if is_head {
            FunctionEdit::Removed
        } else {
            FunctionEdit::Added
        };
        let missing_status = if is_head {
            FileStatus::Deleted
        } else {
            FileStatus::Added
        };
        let mut entries: Vec<_> = files
            .iter()
            .filter(|(.., status)| *status != missing_status)
            .map(|(at, _, lines, _)| entry(at, *lines))
            .collect();
        entries.extend(
            packages
                .iter()
                .map(|(folder, _, lines)| unchanged(folder, *lines)),
        );
        entries.push(unchanged("", root_lines));
        let there = functions
            .iter()
            .filter(|(_, _, edit, ..)| *edit != missing_edit);
        let there = there.map(|(at, name, _, first, count)| Function {
            id: id(at, name),
            lines: FunctionLines::new(None, None, LineRange::new(*first, first + count - 1).ok())
                .unwrap(),
            is_test: false,
        });
        Snapshot::new(
            commit(is_head),
            members.clone(),
            entries,
            there.collect(),
            vec![],
        )
        .unwrap()
    };
    let changed = |(at, _, _, status): &MadeFile<'_>| {
        FileChange::new(path(at), status.clone(), Content::Text, vec![]).unwrap()
    };
    let pull_request = PullRequestId {
        base: commit(false),
        head: commit(true),
    };
    let diff = Diff::new(pull_request, files.iter().map(changed).collect(), vec![]).unwrap();
    let edited = |(at, name, edit, ..): &MadeFunction<'_>| {
        let [added, removed] = [FunctionEdit::Removed, FunctionEdit::Added]
            .map(|without| LineCount::new(u64::from(*edit != without)));
        FunctionChange::new(id(at, name), *edit, false, added, removed).unwrap()
    };
    let kind_of = |at: &RepoPath| {
        let file = files.iter().find(|(path, ..)| *path == at.as_str());
        file.map_or(Kind::Code, |(_, kind, ..)| *kind)
    };
    let change = Change {
        base: &snapshot(false),
        head: &snapshot(true),
        diff: &diff,
        functions: &functions.iter().map(edited).collect::<Vec<_>>(),
        kind_of: &kind_of,
    };
    lay_out(&change, &SlotTable::default()).unwrap().0
}

/// These Plates with no Block, one above another.
pub fn empty_sheets(names: &[PlateName]) -> Scene {
    let plate = |(name, place): (&PlateName, u32)| Plate {
        name: *name,
        sheet: Sheet {
            x: -10.0,
            y: -10.0,
            width: 800.0,
            depth: 90.0,
            elevation: 200.0 * f64::from(place),
        },
    };
    let places = (0..names.len() as u32).rev();
    Scene {
        plates: names.iter().zip(places).map(plate).collect(),
        blocks: vec![],
    }
}

/// One Block in this state, 100 by 60 and 20 high, in the middle of a sheet. It is on the Files
/// Plate whatever it is, so that nothing is selected unless the current Step holds `a.rs`.
pub fn one_block(state: BlockState) -> Scene {
    let plate = PlateName::Files;
    let block = Block {
        id: BlockId::file(&RepoPath::new("a.rs").unwrap()),
        parent: None,
        plate,
        x: 340.0,
        y: 10.0,
        width: 100.0,
        depth: 60.0,
        height: 20.0,
        label: Label::new(plate, "a", "a"),
        state,
    };
    Scene {
        blocks: vec![block],
        ..empty_sheets(&[plate])
    }
}

/// The id of the Block of this File.
pub fn file_id(path: &str) -> BlockId {
    BlockId::file(&RepoPath::new(path).unwrap())
}
