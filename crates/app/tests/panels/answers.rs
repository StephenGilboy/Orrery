//! What the service would answer, made here from Files written down line by line. The Core makes
//! the Steps from them, so the answers can't drift from what it does.

use std::collections::BTreeSet;
use std::num::NonZeroU32;
use std::sync::Arc;
use std::time::Duration;

use core_rules::change::kinds::KindRules;
use core_rules::change::lines::{Extent, changes_in, diff_lines, why_no_hunks};
use core_rules::map::Scene;
use core_rules::model::{
    BlobId, CommitId, Content, Diff, FileChange, FileEntry, FileStatus, Hunk, Kind, LineCount,
    LineRange, Package, PackageKind, Packages, Problem, PullRequestId, RepoPath, Snapshot,
};
use core_rules::steps::{StepNumber, steps_of};
use core_rules::walk::{Command, EventTime, OpenedSteps, Walkthrough};
use service::api::queries::{FileDiff, FileLines, StepDiff};
use service::api::{Message, PullRequestState};
use service::open::{CoreRun, GitRun, IndexRun, OpenRun, OpenedPullRequest, Summary, Totals};
use service::snapshot::{FileCount, SnapshotRun};

/// A File of the Diff.
#[derive(Clone)]
pub struct Made {
    path: String,
    status: FileStatus,
    content: Content,
    /// Its lines in the base and in the head together: each starts with a space, `-` or `+`.
    rows: Vec<String>,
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
        }
    }

    /// The same with so many lines removed and added in one place.
    pub fn counted(path: &str, removed: usize, added: usize) -> Self {
        let rows = [("-", removed), ("+", added)];
        let rows = rows.map(|(sign, count)| vec![format!("{sign}line"); count]);
        let rows = rows.concat();
        let rows: Vec<_> = rows.iter().map(String::as_str).collect();
        Self::new(path, removed + 20, &[(11, &rows)])
    }

    fn side(&self, without: char) -> Vec<&str> {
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
    /// The digit that the id of its head is made of.
    pub head: char,
}

impl Making {
    /// These Files in the root Package.
    pub fn of(files: Vec<Made>) -> Self {
        Self {
            title: "A change".to_owned(),
            packages: vec![],
            files,
            problems: 0,
            head: 'b',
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
            Snapshot::new(commit.clone(), packages.clone(), files, vec![], vec![]).unwrap()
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
            code: totals(Kind::Code),
            tests: totals(Kind::Tests),
            paper_trail: totals(Kind::PaperTrail),
        };
        let diff = Diff::new(id, changes, vec![]).unwrap();
        let steps = steps_of(&base, &head, &diff, &rules).unwrap();
        let time = EventTime::from_millis(0);
        let (walkthrough, _) = Walkthrough::open([], &OpenedSteps::from(&steps), time);
        let opened = OpenedPullRequest {
            summary,
            steps,
            scene: Scene {
                plates: vec![],
                blocks: vec![],
            },
            base,
            head,
            run: no_run(),
            warnings: vec![],
        };
        PullRequestState {
            opened: Arc::new(opened),
            walkthrough,
        }
    }
}

impl Making {
    /// What the service reads for a Step of this, with nothing hidden and three lines around
    /// each change.
    pub fn diff(&self, step: u32) -> StepDiff {
        let state = self.state();
        let steps = state.opened.steps.as_slice();
        let step = &steps[step as usize - 1];
        let files = step.files().iter().map(|file| {
            let change = file.change();
            let made = self
                .files
                .iter()
                .find(|made| path(&made.path) == *change.path());
            let lines = match why_no_hunks(change) {
                Some(reason) => FileLines::NoHunks(reason),
                None => {
                    let text = |without| {
                        let lines = made.unwrap().side(without).into_iter();
                        lines.map(|line| format!("{line}\n")).collect::<String>()
                    };
                    let (base, head) = (text('+'), text('-'));
                    let hidden = BTreeSet::new();
                    let (base, head) = (base.as_bytes(), head.as_bytes());
                    let runs = diff_lines(file, base, head, &hidden, Extent::Context);
                    FileLines::Runs(runs.unwrap())
                }
            };
            FileDiff {
                path: change.path().clone(),
                status: change.status().clone(),
                changes: changes_in(file),
                lines,
            }
        });
        StepDiff {
            pull_request: state.id().clone(),
            step: step.number(),
            files: files.collect(),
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
            blocks: 0,
        },
    }
}

/// The state after this command.
pub fn after(state: &PullRequestState, command: Command) -> PullRequestState {
    let walk = &state.walkthrough;
    let event = walk.command(command, EventTime::from_millis(0)).unwrap();
    PullRequestState {
        opened: Arc::clone(&state.opened),
        walkthrough: walk.with(&event),
    }
}

pub fn step(number: u32) -> StepNumber {
    StepNumber::new(number).unwrap()
}

pub const CALLS: &str = "crates/counterpoint/src/calls.rs";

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
                    "+/// They carry the one Scope that the called Tool requires,",
                    "+/// and no other Scope of the token (D-409). So claims that",
                    "+/// were captured from a read can't be used for a write.",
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
                    "-    // All Scopes of the Motif go along,",
                    "-    // the required one among them.",
                    "-    // See D-112.",
                    "+    // Only the required Scope goes along.",
                    "+    // See D-409, which replaces",
                    "+    // D-112.",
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
                ],
            ),
        ],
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
        head: 'b',
    }
}
