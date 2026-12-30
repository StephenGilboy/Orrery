//! What the service would answer, made here from Files written down line by line. The Core makes
//! the Steps from them, so the answers can't drift from what it does.

use std::collections::BTreeSet;
use std::num::NonZeroU32;
use std::ops::Range;
use std::sync::Arc;
use std::time::Duration;

use core_rules::change::kinds::KindRules;
use core_rules::map::SlotTable;
use core_rules::model::{
    BlobId, CommitId, Content, Diff, FileChange, FileEntry, FileStatus, Function, FunctionId,
    FunctionLines, Hunk, Kind, LineCount, LineRange, Package, PackageKind, Packages, Problem,
    PullRequestId, QualifiedName, RepoPath, Snapshot,
};
use core_rules::steps::steps_of;
use core_rules::touched::touched;
use core_rules::walk::{EventTime, OpenedSteps, Walkthrough};
use core_rules::world::{Opened, place_world};
use service::api::{DiffGaps, Message, PullRequestState};
use service::open::{
    CoreRun, GitRun, IndexRun, OpenRun, OpenedPullRequest, Origins, Summary, Totals,
};
use service::snapshot::{FileCount, SnapshotRun};

/// A File of the Diff.
#[derive(Clone)]
pub struct Made {
    pub path: String,
    pub status: FileStatus,
    content: Content,
    /// Its lines in the base and in the head together: each starts with a space, `-` or `+`.
    pub rows: Vec<String>,
    pub functions: Vec<MadeFunction>,
    /// Whether its code couldn't be read in full.
    pub is_in_part: bool,
}

/// A Function of a File, by its rows there.
#[derive(Clone)]
pub struct MadeFunction {
    pub name: String,
    pub rows: Range<usize>,
    /// How many of them are its doc comment.
    pub doc: usize,
}

impl Made {
    /// A File that both Commits have, of so many lines in the base. At some of them stand these
    /// rows; the others are filled in.
    pub fn new(path: &str, lines: usize, parts: &[(usize, &[&str])]) -> Self {
        let mut rows = Vec::new();
        let mut line = 1;
        let mut fill = |rows: &mut Vec<String>, to: usize| {
            rows.extend((line..to).map(|line| format!(" // {line}")));
            line = line.max(to);
        };
        let mut parts = parts.to_vec();
        parts.push((lines + 1, &[]));
        let mut in_base = 0;
        for (at, part) in parts {
            fill(&mut rows, at - in_base);
            rows.extend(part.iter().map(|row| (*row).to_owned()));
            in_base += part.iter().filter(|row| !row.starts_with('+')).count();
        }
        Self {
            path: path.to_owned(),
            status: FileStatus::Modified,
            content: Content::Text,
            rows,
            functions: vec![],
            is_in_part: false,
        }
    }

    /// The same with this Function, from the row with this text to the next one that is `}`. The
    /// rows that start with `///` are its doc comment.
    pub fn function(mut self, name: &str, starts: &str) -> Self {
        let mut rows = self.rows.iter();
        let first = rows.position(|row| &row[1..] == starts).unwrap();
        let end = first + rows.position(|row| &row[1..] == "}").unwrap() + 2;
        let rows = first..end;
        let is_doc = |row: &&String| row[1..].starts_with("///");
        let doc = self.rows[first..end].iter().take_while(is_doc).count();
        let name = name.to_owned();
        self.functions.push(MadeFunction { name, rows, doc });
        self
    }

    /// Its Functions in the base with `+`, or in the head with `-`, as far as they are there.
    fn functions(&self, without: char) -> Vec<Function> {
        let at = match &self.status {
            FileStatus::Renamed { from } if without == '+' => from.clone(),
            _ => path(&self.path),
        };
        // How many of its lines are above each row.
        let mut above = vec![0];
        for row in &self.rows {
            above.push(above[above.len() - 1] + u32::from(!row.starts_with(without)));
        }
        let line = |row: usize| above[row];
        let range = |rows: Range<usize>| LineRange::new(line(rows.start) + 1, line(rows.end)).ok();
        let its = self.functions.iter().filter_map(|function| {
            let rows = function.rows.clone();
            let code = rows.start + function.doc;
            let doc = range(rows.start..code);
            // One row of signature.
            let row = (code..rows.end).find(|row| !self.rows[*row].starts_with(without))?;
            let lines = FunctionLines::new(doc, range(code..row + 1), range(row + 1..rows.end));
            Some(Function {
                id: FunctionId {
                    path: at.clone(),
                    name: QualifiedName::new(&function.name).unwrap(),
                },
                lines: lines.unwrap(),
                is_test: false,
            })
        });
        its.collect()
    }

    /// The same with so many lines removed and added in one place.
    pub fn counted(path: &str, removed: usize, added: usize) -> Self {
        let rows = [("-", removed), ("+", added)];
        let rows = rows.map(|(sign, count)| vec![format!("{sign}line"); count]);
        let rows = rows.concat();
        let rows: Vec<_> = rows.iter().map(String::as_str).collect();
        Self::new(path, removed + 20, &[(11, &rows)])
    }

    /// Its lines in the base with `+`, or in the head with `-`.
    pub fn side(&self, without: char) -> Vec<&str> {
        let rows = self.rows.iter().filter(|row| !row.starts_with(without));
        rows.map(|row| &row[1..]).collect()
    }

    fn change(&self) -> FileChange {
        let mut hunks: Vec<Hunk> = Vec::new();
        let (mut old, mut new) = (0, 0);
        let changed = |row: &String| !row.starts_with(' ');
        for rows in self.rows.chunk_by(|a, b| changed(a) == changed(b)) {
            let count = |sign| {
                let its = rows.iter().filter(|row| row.starts_with(sign));
                u32::try_from(its.count()).unwrap()
            };
            let unchanged = count(' ');
            (old, new) = (old + unchanged, new + unchanged);
            if unchanged == 0 {
                let (removed, added) = (count('-'), count('+'));
                let range = |done, count| {
                    (count > 0).then(|| LineRange::new(done + 1, done + count).unwrap())
                };
                hunks.push(Hunk::new(range(old, removed), range(new, added)).unwrap());
                (old, new) = (old + removed, new + added);
            }
        }
        let path = path(&self.path);
        FileChange::new(path, self.status.clone(), self.content, hunks).unwrap()
    }
}

pub fn path(text: &str) -> RepoPath {
    RepoPath::new(text).unwrap()
}

/// What to make a Pull request from.
#[derive(Clone)]
pub struct Making {
    pub title: String,
    /// Folder and name of each Package but the root.
    pub packages: Vec<(String, String)>,
    pub files: Vec<Made>,
    pub problems: usize,
    /// What may be missing from its Diff.
    pub gaps: DiffGaps,
    /// The digit that the id of its head is made of.
    pub head: char,
    /// Where its new Functions came from.
    pub origins: Origins,
}

impl Making {
    /// These Files in the root Package.
    pub fn of(files: Vec<Made>) -> Self {
        Self {
            title: "A change".to_owned(),
            packages: vec![],
            files,
            problems: 0,
            gaps: DiffGaps::default(),
            head: 'b',
            origins: Origins::default(),
        }
    }

    pub fn state(&self) -> PullRequestState {
        let [base, head] =
            ['a', self.head].map(|digit| CommitId::new(&digit.to_string().repeat(40)).unwrap());
        let id = PullRequestId { base, head };
        let packages = self.packages.iter().map(|(folder, name)| {
            let kind = if name.starts_with('@') {
                PackageKind::Npm
            } else {
                PackageKind::Crate
            };
            Package::new(path(folder), name, kind).unwrap()
        });
        let packages = Packages::new(packages.collect()).unwrap();
        let snapshot = |commit: &CommitId, other: char| {
            let is_there = |file: &&Made| {
                let gone = if other == '+' {
                    FileStatus::Added
                } else {
                    FileStatus::Deleted
                };
                file.status != gone
            };
            let entry = |file: &Made| {
                let lines = match file.content {
                    Content::Text => file.side(other).len() as u64,
                    _ => 0,
                };
                let at = match &file.status {
                    FileStatus::Renamed { from } if other == '+' => from.clone(),
                    _ => path(&file.path),
                };
                let blob = BlobId::new(&"c".repeat(40)).unwrap();
                FileEntry::new(at, blob, file.content, LineCount::new(lines)).unwrap()
            };
            let files = self.files.iter().filter(is_there).map(entry).collect();
            let functions = self.files.iter().flat_map(|file| file.functions(other));
            let functions = functions.collect();
            Snapshot::new(commit.clone(), packages.clone(), files, functions, vec![]).unwrap()
        };
        let (base, head) = (snapshot(&id.base, '+'), snapshot(&id.head, '-'));
        let changes: Vec<_> = self.files.iter().map(Made::change).collect();
        let rules = KindRules::default();
        let totals = |kind: Kind| {
            let its = changes
                .iter()
                .filter(|file| rules.kind_of(file.path()) == kind);
            let its: Vec<_> = its.collect();
            Totals {
                files: FileCount::new(its.len() as u64),
                added: its.iter().map(|file| file.added()).sum(),
                removed: its.iter().map(|file| file.removed()).sum(),
            }
        };
        let problem = |i| Problem {
            what: "a line that no Indexer can read".to_owned(),
            place: format!("src/{i}.rs"),
            count: NonZeroU32::MIN,
        };
        let summary = Summary {
            id: id.clone(),
            message: Message::read(self.title.as_bytes()),
            problems: (0..self.problems).map(problem).collect(),
            gaps: self.gaps,
            code: totals(Kind::Code),
            tests: totals(Kind::Tests),
            paper_trail: totals(Kind::PaperTrail),
        };
        let diff = Diff::new(id, changes, vec![]).unwrap();
        let steps = steps_of(&base, &head, &diff, &rules).unwrap();
        let touched = touched(&base, &head, &diff, &steps).unwrap();
        let placing = Opened {
            base: &base,
            head: &head,
            diff: &diff,
            steps: &steps,
            rules: &rules,
        };
        let (world, _) = place_world(&placing, &SlotTable::default()).unwrap();
        let time = EventTime::from_millis(0);
        let (walkthrough, _) = Walkthrough::open([], &OpenedSteps::from(&steps), time);
        let opened = OpenedPullRequest {
            summary,
            steps,
            world: Arc::new(world),
            touched: Arc::new(touched),
            origins: Arc::new(self.origins.clone()),
            base,
            head,
            read_in_part: BTreeSet::new(),
            run: no_run(),
            warnings: vec![],
        };
        PullRequestState {
            opened: Arc::new(opened),
            walkthrough,
            explanations: Arc::default(),
        }
    }
}

fn no_run() -> OpenRun {
    let duration = Duration::ZERO;
    OpenRun {
        git: GitRun {
            duration,
            files: FileCount::new(0),
            hunks: 0,
        },
        index: IndexRun {
            duration,
            base: SnapshotRun::default(),
            head: SnapshotRun::default(),
        },
        core: CoreRun {
            duration,
            steps: 0,
            functions: 0,
            things: 0,
        },
    }
}

pub const CALLS: &str = "crates/counterpoint/src/calls.rs";
/// The same in the tree.
pub const CALLS_TOLD: &str = "file crates/counterpoint/src/calls.rs";

/// Polyphony's pull request #565: its ten Files with their real paths and numbers of lines. The
/// lines of `calls.rs` are those of `development/design/one-change-at-a-time.png` and its like;
/// the other Files have made up ones.
pub fn pull_request_565() -> Making {
    let calls = Made::new(
        CALLS,
        530,
        &[
            (
                160,
                &[
                    " }",
                    " ",
                    " /// The claims Counterpoint signs for one call of a Tool.",
                    " ///",
                    "-/// They carry every Scope of the token that belongs to the",
                    "-/// routed Motif, so that the Motif can check the call by",
                    "-/// itself.",
                    "-///",
                    "-/// The check and the claims come from one place, see D-112. All",
                    "-/// Scopes of the Motif go along, the required one among them.",
                    "+/// They carry the one Scope that the called Tool requires,",
                    "+/// and no other Scope of the token (D-409). So claims that",
                    "+/// were captured from a read can't be used for a write.",
                    "+///",
                    "+/// The check and the claims come from one place, see D-409, which",
                    "+/// replaces D-112.",
                    "+///",
                    " pub fn claims_for_call(",
                    "     ctx: &CallContext,",
                    "     tool: &str,",
                ],
            ),
            (
                182,
                &[
                    " ) -> Result<ScopeClaims, CounterpointError> {",
                    "     let spec = ctx.motifs.route(tool)?;",
                    "     // The check and the claims come from one place.",
                    "     claims_for_routed(ctx, spec, now)",
                    " }",
                    " ",
                ],
            ),
            (
                210,
                &[
                    " ",
                    " /// The Scope check and claims for a Tool [`BoundMotifs::route`] returned.",
                    "-/// Crate-private, so no caller can pass a spec routing didn't return.",
                    "+/// The claims carry the Tool's required Scope alone (D-409). Crate-private,",
                    "+/// so no caller can pass a spec routing didn't return.",
                    " fn claims_for_routed(",
                    "     ctx: &CallContext,",
                    "     spec: &ToolSpec,",
                    "     now: UnixSeconds,",
                    " ) -> Result<ScopeClaims, CounterpointError> {",
                    "     let required = spec.required_scope();",
                    "     if !ctx.token_scopes.contains(required) {",
                    "         return Err(missing_scope(spec));",
                    "     }",
                    "     let audience = spec.name().motif();",
                    "-    let scopes: ScopeSet = ctx",
                    "-        .token_scopes",
                    "-        .iter()",
                    "-        .filter(|scope| scope.motif() == audience)",
                    "-        .cloned()",
                    "-        .collect();",
                    "     let expires_at = now",
                    "         .get()",
                    "         .checked_add(CLAIM_LIFETIME_SECS)",
                    "         .ok_or(CounterpointError::Clock)?;",
                    "     ScopeClaims::new(ClaimsFields {",
                    "         audience: audience.clone(),",
                    "         subject: ctx.subject.clone(),",
                    "         grant: ctx.grant.clone(),",
                    "-        scopes,",
                    "+        scopes: std::iter::once(required.clone()).collect(),",
                    "         issued_at: now,",
                    "         expires_at,",
                    "         request: ctx.request.clone(),",
                    "     })",
                    " }",
                ],
            ),
        ],
    )
    .function(
        "claims_for_call",
        "/// The claims Counterpoint signs for one call of a Tool.",
    )
    .function(
        "claims_for_routed",
        "/// The Scope check and claims for a Tool [`BoundMotifs::route`] returned.",
    );
    let others = [
        ("GLOSSARY.md", 1, 1),
        (
            "development/backlog/followups/FU-0878-claims-carry-only-the-tools-scope.md",
            0,
            11,
        ),
        ("development/backlog/pr-notes/CTR-0011.md", 0, 84),
        ("development/threat-model.md", 2, 2),
        ("crates/counterpoint/tests/calls_behaviour.rs", 13, 56),
        ("crates/counterpoint-wasm/tests/entry_points.rs", 2, 3),
        ("edge/packages/counterpoint/test/acceptance.test.ts", 1, 5),
        ("edge/packages/counterpoint/test/policy.test.ts", 1, 4),
        ("edge/packages/counterpoint/test/security.test.ts", 1, 8),
    ];
    let others = others.map(|(path, removed, added)| Made::counted(path, removed, added));
    let packages = [
        ("crates/counterpoint", "counterpoint"),
        ("crates/counterpoint-wasm", "counterpoint-wasm"),
        ("edge/packages/counterpoint", "@polyphony/counterpoint"),
    ];
    Making {
        title: "Signed claims are for one call (#565)".to_owned(),
        packages: packages
            .map(|(folder, name)| (folder.to_owned(), name.to_owned()))
            .into(),
        files: [vec![calls], others.into()].concat(),
        problems: 0,
        gaps: DiffGaps::default(),
        head: 'b',
        origins: Origins::default(),
    }
}

/// What an arrow says, but for the arrow of a File without how many lines were added and removed.
pub fn without_lines(told: &str) -> String {
    let Some((name, lines)) = told
        .rsplit_once(", +")
        .filter(|_| told.starts_with("file "))
    else {
        return told.to_owned();
    };
    let selected = lines.find(", ").map_or("", |at| &lines[at..]);
    format!("{name}{selected}")
}
