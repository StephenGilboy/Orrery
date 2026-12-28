//! The changes of a File, and its lines when some of them are hidden.
//!
//! A File is written as rows, as a diff has them, with the parts of Functions that the line is in
//! after a bar:
//!
//! ```text
//! = kept             | f.doc
//! - only in the base | f.sig
//! + only in the head | f.body
//! = kept             | -old.body +new.body
//! ```
//!
//! A part with a `-` or a `+` before it counts on that side only. The texts, the Hunks and both
//! Snapshots are worked out from the rows, and the File comes from the real Steps.
//!
//! What comes back is written one line a row: the number in the base, the number in the head, a
//! dot where there is none, then the sign and the text, and for a marked line its change in
//! brackets. `~` stands between two runs.
#![cfg(test)]

#[path = "hidden_changes/by_change.rs"]
mod by_change;
#[path = "hidden_changes/noted.rs"]
mod noted;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use core_rules::change::kinds::KindRules;
use core_rules::change::lines::{
    ChangeInFile, ChangedPart, Extent, LineMark, LineRun, LinesByChange, LinesError, changes_in,
    diff_lines, diff_lines_by_change,
};
use core_rules::map::BlockId;
use core_rules::model::Side as Commit;
use core_rules::model::{
    BlobId, CommitId, Content, Diff, FileChange, FileEntry, FileStatus, Function, FunctionId,
    FunctionLines, Hunk, LineCount, LineNumber, LineRange, PackageRoot, Packages, PullRequestId,
    QualifiedName, RepoPath, Snapshot,
};
use core_rules::steps::{ChangedFile, steps_of};
use core_rules::walk::Lines;
use proptest::prelude::*;

const AT: &str = "src/a.rs";

fn path(text: &str) -> RepoPath {
    RepoPath::new(text).unwrap()
}

fn function_id(name: &str) -> BlockId {
    BlockId::function(&path(AT), &QualifiedName::new(name).unwrap())
}

/// The id of a change by the name of its Function, or `outside`.
fn id(name: &str) -> BlockId {
    match name {
        "outside" => BlockId::file(&path(AT)),
        _ => function_id(name),
    }
}

/// First and last line of a range that is still growing.
type Ends = Option<(u32, u32)>;

fn grow(ends: &mut Ends, line: u32) {
    *ends = Some((ends.map_or(line, |(first, _)| first), line));
}

fn range(ends: Ends) -> Option<LineRange> {
    ends.map(|(first, last)| LineRange::new(first, last).unwrap())
}

/// One side of a File: its text, how many lines that has, and the doc, signature and body of
/// each Function.
#[derive(Default)]
struct Side {
    text: Vec<u8>,
    lines: u32,
    functions: BTreeMap<String, [Ends; 3]>,
}

impl Side {
    fn snapshot(&self, digit: &str, at: Option<&RepoPath>) -> Snapshot {
        let functions = self.functions.iter().filter_map(|(name, parts)| {
            let [doc, signature, body] = parts.map(range);
            Some(Function {
                id: FunctionId {
                    path: at?.clone(),
                    name: QualifiedName::new(name).unwrap(),
                },
                lines: FunctionLines::new(doc, signature, body).unwrap(),
                is_test: false,
            })
        });
        let entry = at.map(|at| {
            let blob = BlobId::new(&"c".repeat(40)).unwrap();
            let lines = LineCount::new(self.lines.into());
            FileEntry::new(at.clone(), blob, Content::Text, lines).unwrap()
        });
        let packages = Packages::new(vec![]).unwrap();
        let entries = entry.into_iter().collect();
        Snapshot::new(
            commit(digit),
            packages,
            entries,
            functions.collect(),
            vec![],
        )
        .unwrap()
    }
}

fn commit(digit: &str) -> CommitId {
    CommitId::new(&digit.repeat(40)).unwrap()
}

/// A changed File with its text in the base and in the head.
struct File {
    changed: ChangedFile,
    base: Vec<u8>,
    head: Vec<u8>,
}

/// The mark of a row, its line with the newline, and its tags.
type Row = (char, Vec<u8>, String);

fn file_of(status: FileStatus, rows: &[Row]) -> File {
    let (mut base, mut head) = (Side::default(), Side::default());
    let (mut hunks, mut old, mut new): (Vec<Hunk>, Ends, Ends) = (vec![], None, None);
    for (mark, line, tags) in rows {
        if *mark == '=' {
            hunks.extend(Hunk::new(range(old.take()), range(new.take())).ok());
        }
        for (own, side, ends) in [('-', &mut base, &mut old), ('+', &mut head, &mut new)] {
            if *mark != '=' && *mark != own {
                continue;
            }
            side.text.extend_from_slice(line);
            side.lines += 1;
            if *mark == own {
                grow(ends, side.lines);
            }
            for tag in tags.split_whitespace() {
                let bare = tag.trim_start_matches(own);
                if bare.starts_with(['-', '+']) {
                    continue;
                }
                let (name, part) = bare.rsplit_once('.').unwrap();
                let part = ["doc", "sig", "body"].iter().position(|p| *p == part);
                let parts = side.functions.entry(name.to_owned()).or_default();
                grow(&mut parts[part.unwrap()], side.lines);
            }
        }
    }
    hunks.extend(Hunk::new(range(old), range(new)).ok());

    let change = FileChange::new(path(AT), status, Content::Text, hunks).unwrap();
    let in_head = (*change.status() != FileStatus::Deleted).then(|| change.path());
    let (old, new) = (
        base.snapshot("a", change.base_path()),
        head.snapshot("b", in_head),
    );
    let ends = PullRequestId {
        base: commit("a"),
        head: commit("b"),
    };
    let diff = Diff::new(ends, vec![change.clone()], vec![]).unwrap();
    let steps = steps_of(&old, &new, &diff, &KindRules::default()).unwrap();
    File {
        changed: steps.as_slice()[0].files()[0].clone(),
        base: base.text,
        head: head.text,
    }
}

fn rows(text: &str) -> Vec<Row> {
    let rows = text.lines().map(str::trim).filter(|row| !row.is_empty());
    let rows = rows.map(|row| {
        let (line, tags) = row.rsplit_once('|').unwrap();
        let (mark, line) = line.split_at(1);
        let mark = mark.chars().next().unwrap();
        assert!("=-+".contains(mark), "{mark} is no mark");
        (mark, format!("{}\n", line.trim()).into(), tags.to_owned())
    });
    rows.collect()
}

fn file(text: &str) -> File {
    file_of(FileStatus::Modified, &rows(text))
}

impl File {
    fn read(&self, hidden: &[&str], extent: Extent) -> Result<Vec<LineRun>, LinesError> {
        let hidden = hidden.iter().map(|name| id(name)).collect();
        diff_lines(&self.changed, &self.base, &self.head, &hidden, extent)
    }

    /// The runs with three lines of context.
    fn told(&self, hidden: &[&str]) -> Vec<String> {
        tell(&self.read(hidden, Extent::Context).unwrap())
    }

    /// The whole File.
    fn whole(&self, hidden: &[&str]) -> Vec<String> {
        tell(&self.read(hidden, Extent::WholeFile).unwrap())
    }

    /// Its changes, one a row: the id, what happened and the lines.
    fn changes(&self) -> Vec<String> {
        changes_in(&self.changed).iter().map(tell_change).collect()
    }
}

fn tell_change(change: &ChangeInFile) -> String {
    let what = match &change.part {
        ChangedPart::Function(function) => format!("{:?}", function.edit()),
        ChangedPart::Outside { .. } => "Outside".to_owned(),
    };
    let (added, removed) = (change.added().get(), change.removed().get());
    format!("{} {what} +{added} -{removed}", change.id)
}

fn tell(runs: &[LineRun]) -> Vec<String> {
    let mut told = vec![];
    for run in runs {
        if !told.is_empty() {
            told.push("~".to_owned());
        }
        for line in &run.lines {
            let (sign, change) = match &line.mark {
                LineMark::Added { change, .. } => ('+', Some(change)),
                LineMark::Removed { change, .. } => ('-', Some(change)),
                LineMark::Context { .. } => (' ', None),
            };
            let change = change.map(|id| {
                let id = id.to_string();
                let name = id.split_once("//").map_or("outside", |(_, name)| name);
                format!(" [{name}]")
            });
            let number = |line: Option<LineNumber>| {
                line.map_or(".".to_owned(), |line| line.get().to_string())
            };
            let (old, new) = (number(line.mark.old_line()), number(line.mark.new_line()));
            let change = change.unwrap_or_default();
            told.push(format!("{old} {new} {sign}{}{change}", line.text));
        }
    }
    told
}

/// Two Functions seven lines apart, one with a new doc and one with a new body.
const TWO: &str = "
    = a    |
    - d1   | f.doc
    + d2   | f.doc
    + d3   | f.doc
    = fn f | f.sig
    = f1   | f.body
    = f2   | f.body
    = f3   | f.body
    = f4   | f.body
    = x    |
    = fn g | g.sig
    - g1   | g.body
    + g2   | g.body
    = g3   | g.body
    = z    |
";

/// One Hunk over two Functions, with a line between them.
const ONE_HUNK: &str = "
    = a  |
    - f1 | f.body
    - x1 |
    - g1 | g.body
    + f2 | f.body
    + x2 |
    + g2 | g.body
    = z  |
";

mod the_changes_of_a_file {
    use super::*;

    /// Five places: two in the doc of one Function, three in the body of the other.
    const CODE_FILE: &str = "
        = impl BoundMotifs {      |
        - 1 | claims_for_call.doc
        - 2 | claims_for_call.doc
        - 3 | claims_for_call.doc
        + 1 | claims_for_call.doc
        + 2 | claims_for_call.doc
        + 3 | claims_for_call.doc
        + 4 | claims_for_call.doc
        = kept | claims_for_call.doc
        - 4 | claims_for_call.doc
        - 5 | claims_for_call.doc
        - 6 | claims_for_call.doc
        + 5 | claims_for_call.doc
        + 6 | claims_for_call.doc
        + 7 | claims_for_call.doc
        = fn claims_for_call()    | claims_for_call.sig
        = }                       | claims_for_call.body
        =                         |
        = fn claims_for_routed()  | claims_for_routed.sig
        - 1 | claims_for_routed.body
        - 2 | claims_for_routed.body
        - 3 | claims_for_routed.body
        - 4 | claims_for_routed.body
        + 1 | claims_for_routed.body
        = kept | claims_for_routed.body
        - 5 | claims_for_routed.body
        - 6 | claims_for_routed.body
        - 7 | claims_for_routed.body
        + 2 | claims_for_routed.body
        = kept | claims_for_routed.body
        - 8 | claims_for_routed.body
        + 3 | claims_for_routed.body
        = }    | claims_for_routed.body
    ";

    #[test]
    fn a_file_like_the_code_file_of_565_has_a_doc_only_change_and_a_body_one() {
        let two = [
            "function:src/a.rs//claims_for_call DocOnly +7 -6",
            "function:src/a.rs//claims_for_routed Body +3 -8",
        ];
        let code = file(CODE_FILE);
        assert_eq!(code.changed.change().hunks().len(), 5);
        assert_eq!(code.changes(), two);
        let more = file(&format!("{CODE_FILE}\n+ const X | "));
        let [one, other] = two;
        assert_eq!(more.changes(), [one, other, "file:src/a.rs Outside +1 -0"]);
    }

    #[test]
    fn they_come_in_the_order_of_their_first_line_in_the_diff_and_once_each() {
        // In the head f comes first. In the diff the old place of g does.
        let moved = file(
            "
            - g | g.body
            + f | f.body
            = k |
            + g | g.body
            = k |
            - x |
            ",
        );
        assert_eq!(
            moved.changes(),
            [
                "function:src/a.rs//g Body +1 -1",
                "function:src/a.rs//f Added +1 -0",
                "file:src/a.rs Outside +0 -1"
            ]
        );
    }

    #[test]
    fn a_change_without_a_line_comes_after_those_that_have_one() {
        let renamed = file(
            "
            = k      |
            = fn f   | -A::f.body +B::f.body
            = fn g   | -A::g.body +B::g.body
            - }      |
            + h      | h.body
            ",
        );
        assert_eq!(
            renamed.changes(),
            [
                "file:src/a.rs Outside +0 -1",
                "function:src/a.rs//h Added +1 -0",
                "function:src/a.rs//A::f Removed +0 -0",
                "function:src/a.rs//B::f Added +0 -0",
                "function:src/a.rs//A::g Removed +0 -0",
                "function:src/a.rs//B::g Added +0 -0"
            ]
        );
    }

    #[test]
    fn a_file_with_no_hunks_has_no_changes_and_gives_no_lines() {
        let same = file("= a | f.body\n= b |");
        assert_eq!(same.changes(), [""; 0]);
        assert_eq!(same.told(&[]), [""; 0]);
        assert_eq!(same.whole(&[]), [""; 0]);
    }
}

mod hiding {
    use super::*;

    #[test]
    fn with_nothing_hidden_every_marked_line_names_its_change() {
        assert_eq!(
            file(TWO).told(&[]),
            [
                "1 1  a",
                "2 . -d1 [f]",
                ". 2 +d2 [f]",
                ". 3 +d3 [f]",
                "3 4  fn f",
                "4 5  f1",
                "5 6  f2",
                "~",
                "7 8  f4",
                "8 9  x",
                "9 10  fn g",
                "10 . -g1 [g]",
                ". 11 +g2 [g]",
                "11 12  g3",
                "12 13  z",
            ]
        );
    }

    #[test]
    fn a_hidden_change_loses_its_removed_lines_and_the_run_that_only_it_had() {
        assert_eq!(
            file(TWO).told(&["f"]),
            [
                "7 8  f4",
                "8 9  x",
                "9 10  fn g",
                "10 . -g1 [g]",
                ". 11 +g2 [g]",
                "11 12  g3",
                "12 13  z",
            ]
        );
        assert_eq!(
            file(TWO).told(&["g"]),
            [
                "1 1  a",
                "2 . -d1 [f]",
                ". 2 +d2 [f]",
                ". 3 +d3 [f]",
                "3 4  fn f",
                "4 5  f1",
                "5 6  f2",
            ]
        );
    }

    #[test]
    fn a_hidden_added_line_near_a_shown_change_is_context_with_a_new_number_only() {
        let near = file("- d1 | f.doc\n+ d2 | f.doc\n= f | f.body\n- x |\n+ y |");
        assert_eq!(
            near.told(&["f"]),
            [". 1  d2", "2 2  f", "3 . -x [outside]", ". 3 +y [outside]"]
        );
    }

    #[test]
    fn in_a_hunk_over_two_functions_hiding_one_leaves_the_others_marked() {
        let file = file(ONE_HUNK);
        for (hidden, expected) in [
            (
                &["f"][..],
                "3 . -x1 [outside]; 4 . -g1 [g]; . 2  f2; . 3 +x2 [outside]; . 4 +g2 [g]",
            ),
            (
                &["g"],
                "2 . -f1 [f]; 3 . -x1 [outside]; . 2 +f2 [f]; . 3 +x2 [outside]; . 4  g2",
            ),
            (
                &["outside"],
                "2 . -f1 [f]; 4 . -g1 [g]; . 2 +f2 [f]; . 3  x2; . 4 +g2 [g]",
            ),
            (
                &["f", "g"],
                "3 . -x1 [outside]; . 2  f2; . 3 +x2 [outside]; . 4  g2",
            ),
            (
                &["g", "outside"],
                "2 . -f1 [f]; . 2 +f2 [f]; . 3  x2; . 4  g2",
            ),
            (
                &["f", "outside"],
                "4 . -g1 [g]; . 2  f2; . 3  x2; . 4 +g2 [g]",
            ),
        ] {
            let lines = file.told(hidden).join("; ");
            assert_eq!(
                lines,
                format!("1 1  a; {expected}; 5 5  z"),
                "{hidden:?} hidden"
            );
        }
    }

    #[test]
    fn how_far_two_changes_are_apart_is_counted_after_hiding() {
        // The hidden one has two lines in the head for one in the base.
        let apart = |after: usize| {
            let kept = |lines| "= k |\n".repeat(lines);
            let hidden = "- h1 | h.body\n+ h2 | h.body\n+ h3 | h.body";
            let text = format!(
                "+ f | f.body\n{}{hidden}\n{}+ g | g.body",
                kept(2),
                kept(after)
            );
            file(&text).told(&["h"]).join("; ")
        };
        let start = ". 1 +f [f]; 1 2  k; 2 3  k; . 4  h2";
        let joined = format!("{start}; . 5  h3; 4 6  k; 5 7  k; . 8 +g [g]");
        assert_eq!(apart(2), joined);
        let parted = format!("{start}; ~; 4 6  k; 5 7  k; 6 8  k; . 9 +g [g]");
        assert_eq!(apart(3), parted);
    }

    #[test]
    fn a_function_removed_from_a_renamed_file_is_hidden_by_the_new_path() {
        let from = path("src/old.rs");
        let status = FileStatus::Renamed { from: from.clone() };
        let file = file_of(status, &rows("- f | f.body\n= k |\n+ x |"));
        assert_eq!(
            file.changes(),
            [
                "function:src/a.rs//f Removed +0 -1",
                "file:src/a.rs Outside +1 -0"
            ]
        );
        assert_eq!(file.told(&["f"]), ["2 1  k", ". 2 +x [outside]"]);
        let old = BlockId::function(&from, &QualifiedName::new("f").unwrap());
        let hidden = BTreeSet::from([old.clone()]);
        assert_eq!(
            diff_lines(
                &file.changed,
                &file.base,
                &file.head,
                &hidden,
                Extent::Context
            ),
            Err(LinesError::UnknownChange(old))
        );
    }

    #[test]
    fn hiding_a_change_without_a_line_alters_no_line() {
        let file = file(
            "
            - impl A | 
            + impl B |
            = fn f   | -A::f.body +B::f.body
            ",
        );
        let lines = [
            "1 . -impl A [outside]",
            ". 1 +impl B [outside]",
            "2 2  fn f",
        ];
        assert_eq!(file.told(&[]), lines);
        assert_eq!(file.told(&["A::f"]), lines);
        assert_eq!(file.whole(&["A::f", "B::f"]), lines);
        // Then nothing that is shown has a line.
        assert_eq!(file.told(&["outside"]), [""; 0]);
        assert_eq!(file.whole(&["outside", "A::f"]), [""; 0]);
    }

    #[test]
    fn all_lines_of_a_change_share_one_id() {
        let runs = file(TWO).read(&[], Extent::Context).unwrap();
        let mut ids: BTreeMap<BlockId, Vec<Arc<BlockId>>> = BTreeMap::new();
        for line in runs.into_iter().flat_map(|run| run.lines) {
            if let LineMark::Added { change, .. } | LineMark::Removed { change, .. } = line.mark {
                ids.entry(BlockId::clone(&change)).or_default().push(change);
            }
        }
        assert_eq!(ids.len(), 2);
        for ids in ids.values() {
            assert!(ids.len() > 1);
            assert!(ids.iter().all(|id| Arc::ptr_eq(id, &ids[0])));
        }
    }
}

mod the_whole_file {
    use super::*;

    #[test]
    fn it_is_one_run_with_the_shown_removed_lines_in_their_places() {
        assert_eq!(
            file(TWO).whole(&["f"]),
            [
                "1 1  a",
                ". 2  d2",
                ". 3  d3",
                "3 4  fn f",
                "4 5  f1",
                "5 6  f2",
                "6 7  f3",
                "7 8  f4",
                "8 9  x",
                "9 10  fn g",
                "10 . -g1 [g]",
                ". 11 +g2 [g]",
                "11 12  g3",
                "12 13  z",
            ]
        );
        let all = file(TWO).whole(&[]);
        assert_eq!(all.len(), 15);
        assert_eq!(all[1..4], ["2 . -d1 [f]", ". 2 +d2 [f]", ". 3 +d3 [f]"]);
    }

    #[test]
    fn with_every_change_hidden_there_is_no_line() {
        assert_eq!(file(TWO).told(&["f", "g"]), [""; 0]);
        assert_eq!(file(TWO).whole(&["f", "g"]), [""; 0]);
    }

    #[test]
    fn an_added_and_a_deleted_file_can_have_one_of_two_functions_hidden() {
        let added = file_of(FileStatus::Added, &rows("+ f | f.body\n+ g | g.body"));
        assert_eq!(added.whole(&[]), [". 1 +f [f]", ". 2 +g [g]"]);
        assert_eq!(added.whole(&["f"]), [". 1  f", ". 2 +g [g]"]);
        assert_eq!(added.whole(&["f", "g"]), [""; 0]);
        let deleted = file_of(FileStatus::Deleted, &rows("- f | f.body\n- g | g.body"));
        assert_eq!(deleted.whole(&[]), ["1 . -f [f]", "2 . -g [g]"]);
        assert_eq!(deleted.whole(&["f"]), ["2 . -g [g]"]);
        assert_eq!(deleted.whole(&["f", "g"]), [""; 0]);
    }
}

mod refusals {
    use super::*;

    #[test]
    fn hiding_a_change_that_the_file_does_not_have_is_refused() {
        let other_file = BlockId::file(&path("src/b.rs"));
        let package = BlockId::package(&PackageRoot::try_from("src".to_owned()).unwrap());
        // f did not change, and no changed line is outside g.
        let changed = file("= f | f.body\n- g | g.body");
        let same = file("= f | f.body");
        for unknown in [other_file, package, id("f"), id("outside"), id("h")] {
            for file in [&changed, &same] {
                // One that it has does not help, and the text is not looked at.
                let known = changes_in(&file.changed)
                    .into_iter()
                    .map(|change| change.id);
                let hidden = known.chain([unknown.clone()]).collect();
                let read = diff_lines(&file.changed, b"", b"", &hidden, Extent::WholeFile);
                assert_eq!(read, Err(LinesError::UnknownChange(unknown.clone())));
            }
        }
    }

    #[test]
    fn a_wrong_text_is_refused_also_where_every_change_is_hidden() {
        let file = file("= a |\n+ g | g.body");
        let hidden = BTreeSet::from([id("g")]);
        let read = diff_lines(&file.changed, b"b\n", &file.head, &hidden, Extent::Context);
        assert_eq!(read, Err(LinesError::OtherText(path(AT))));
    }
}

mod any_file {
    use super::*;

    /// Whose the rows of a stretch are.
    #[derive(Debug, Clone, Copy)]
    enum Owner {
        Outside,
        /// A Function that has its name on both sides.
        Same,
        /// One that has another name in the head.
        Renamed,
    }

    /// Whose each row is on the side that has it: its place in the list of names.
    #[derive(Debug, Clone)]
    struct Owned {
        mark: char,
        text: &'static str,
        old: Option<String>,
        new: Option<String>,
    }

    impl Owned {
        /// The change of a marked row.
        fn change(&self) -> &str {
            let name = if self.mark == '-' {
                &self.old
            } else {
                &self.new
            };
            name.as_deref().unwrap_or("outside")
        }

        fn row(&self) -> Row {
            let old = self.old.iter().map(|name| format!("-{name}.body "));
            let new = self.new.iter().map(|name| format!("+{name}.body "));
            let line = format!("{}\n", self.text).into_bytes();
            (self.mark, line, old.chain(new).collect())
        }
    }

    fn files() -> impl Strategy<Value = Vec<Owned>> {
        let mark = prop_oneof![5 => Just('='), 2 => Just('-'), 2 => Just('+')];
        let row = (mark, prop_oneof![Just("a"), Just("b"), Just("")]);
        let owner = prop_oneof![
            2 => Just(Owner::Outside),
            3 => Just(Owner::Same),
            1 => Just(Owner::Renamed),
        ];
        let stretch = (owner, proptest::collection::vec(row, 1..9));
        proptest::collection::vec(stretch, 0..6).prop_map(|stretches| {
            let mut all = vec![];
            for (at, (owner, rows)) in stretches.into_iter().enumerate() {
                let (old, new) = match owner {
                    Owner::Outside => (None, None),
                    Owner::Same => (Some(format!("f{at}")), Some(format!("f{at}"))),
                    Owner::Renamed => (Some(format!("f{at}")), Some(format!("g{at}"))),
                };
                all.extend(rows.into_iter().map(|(mark, text)| Owned {
                    mark,
                    text,
                    old: old.clone(),
                    new: new.clone(),
                }));
            }
            all
        })
    }

    /// The rows in the order of the diff, with their numbers.
    fn in_order(rows: &[Owned]) -> Vec<(&Owned, u32, u32)> {
        let mut ordered: Vec<&Owned> = vec![];
        for group in rows.chunk_by(|one, other| (one.mark == '=') == (other.mark == '=')) {
            ordered.extend(group.iter().filter(|row| row.mark != '+'));
            ordered.extend(group.iter().filter(|row| row.mark == '+'));
        }
        let (mut old, mut new) = (0, 0);
        let numbered = ordered.into_iter().map(|row| {
            old += u32::from(row.mark != '+');
            new += u32::from(row.mark != '-');
            (row, old, new)
        });
        numbered.collect()
    }

    /// The names of the changes, in order, with the lines each adds and removes.
    fn expected_changes(ordered: &[(&Owned, u32, u32)]) -> Vec<(String, usize, usize)> {
        let marked = || {
            ordered
                .iter()
                .map(|(row, ..)| *row)
                .filter(|r| r.mark != '=')
        };
        if marked().count() == 0 {
            return vec![];
        }
        let mut names: Vec<String> = vec![];
        for row in marked() {
            if !names.iter().any(|name| name == row.change()) {
                names.push(row.change().to_owned());
            }
        }
        // A Function of one side only has a change, also without a line.
        let on = |side: char| {
            let rows = ordered
                .iter()
                .filter(move |(row, ..)| row.mark == '=' || row.mark == side);
            rows.filter_map(move |(row, old, new)| match side {
                '-' => row.old.clone().map(|name| (*old, name)),
                _ => row.new.clone().map(|name| (*new, name)),
            })
        };
        let is_on = |side, name: &str| on(side).any(|(_, other)| other == name);
        let gone = on('-').filter(|(_, name)| !is_on('+', name));
        let come = on('+').filter(|(_, name)| !is_on('-', name));
        let one_sided: BTreeSet<_> = gone.chain(come).collect();
        for (_, name) in one_sided {
            if !names.contains(&name) {
                names.push(name);
            }
        }
        let count = |name: &str, mark| {
            let own = marked().filter(|row| row.change() == name && row.mark == mark);
            own.count()
        };
        let counted = names.into_iter().map(|name| {
            let (added, removed) = (count(&name, '+'), count(&name, '-'));
            (name, added, removed)
        });
        counted.collect()
    }

    /// The runs, by dropping and unmarking rows and then looking three up and down from each.
    fn expected(
        ordered: &[(&Owned, u32, u32)],
        hidden: &BTreeSet<String>,
        extent: Extent,
    ) -> Vec<String> {
        let mut told = vec![];
        for (row, old, new) in ordered {
            let is_hidden = hidden.contains(row.change());
            let (text, change) = (row.text, row.change());
            told.extend(match row.mark {
                '=' => Some((false, format!("{old} {new}  {text}"))),
                '-' if is_hidden => None,
                '-' => Some((true, format!("{old} . -{text} [{change}]"))),
                _ if is_hidden => Some((false, format!(". {new}  {text}"))),
                _ => Some((true, format!(". {new} +{text} [{change}]"))),
            });
        }
        let is_near = |at: usize| {
            let near = &told[at.saturating_sub(3)..told.len().min(at + 4)];
            near.iter().any(|(is_marked, _)| *is_marked)
        };
        if extent == Extent::WholeFile {
            let is_any = told.iter().any(|(is_marked, _)| *is_marked);
            let lines = told.into_iter().map(|(_, line)| line);
            return lines.filter(|_| is_any).collect();
        }
        let mut given = vec![];
        let mut last_given = None;
        for (at, (_, line)) in told.iter().enumerate() {
            if !is_near(at) {
                continue;
            }
            if last_given.is_some_and(|last| last + 1 < at) {
                given.push("~".to_owned());
            }
            last_given = Some(at);
            given.push(line.clone());
        }
        given
    }

    /// The runs of one change: its rows, and each kept one from which a row of it is at most three
    /// steps away over kept ones alone.
    fn expected_under(ordered: &[(&Owned, u32, u32)], change: &str) -> Vec<String> {
        expected_with(ordered, change, &BTreeSet::new())
    }

    /// The same with the rows at these places too.
    fn expected_with(
        ordered: &[(&Owned, u32, u32)],
        change: &str,
        noted: &BTreeSet<usize>,
    ) -> Vec<String> {
        let is_own = |row: &Owned| row.mark != '=' && row.change() == change;
        let mut given = vec![];
        let mut last_given = None;
        for (at, (row, old, new)) in ordered.iter().enumerate() {
            let leads_there = |way: &mut dyn Iterator<Item = &(&Owned, u32, u32)>| {
                let first = way.take(3).find(|(row, ..)| row.mark != '=');
                first.is_some_and(|(row, ..)| is_own(row))
            };
            let is_near = row.mark == '='
                && (leads_there(&mut ordered[at + 1..].iter())
                    || leads_there(&mut ordered[..at].iter().rev()));
            if !is_own(row) && !is_near && !noted.contains(&at) {
                continue;
            }
            if last_given.is_some_and(|last| last + 1 < at) {
                given.push("~".to_owned());
            }
            last_given = Some(at);
            given.push(match row.mark {
                '=' => format!("{old} {new}  {}", row.text),
                '-' => format!("{old} . -{} [{change}]", row.text),
                _ => format!(". {new} +{} [{change}]", row.text),
            });
        }
        given
    }

    /// The change that lines stand under, and the places of the unchanged ones, by looking from
    /// row to row. None if one of the lines isn't there.
    fn expected_place(
        ordered: &[(&Owned, u32, u32)],
        lines: &Lines,
    ) -> Option<(String, BTreeSet<usize>)> {
        let (own, is_base) = match lines.side {
            Commit::Base => ('-', true),
            Commit::Head => ('+', false),
        };
        let its = lines.range.first().get()..=lines.range.last().get();
        let places = ordered.iter().enumerate().filter(|(_, (row, old, new))| {
            let number = if is_base { old } else { new };
            (row.mark == '=' || row.mark == own) && its.contains(number)
        });
        let places: Vec<usize> = places.map(|(at, _)| at).collect();
        if places.len() < its.count() {
            return None;
        }
        let (first, last) = (places[0], places[places.len() - 1]);
        let is_changed = |at: &usize| ordered.get(*at).is_some_and(|(row, ..)| row.mark != '=');
        let nearest =
            (1..=ordered.len()).flat_map(|far| [Some(last + far), first.checked_sub(far)]);
        let mut wanted = places
            .iter()
            .copied()
            .chain(first..last)
            .chain(nearest.flatten());
        let under = ordered[wanted.find(is_changed)?].0.change().to_owned();
        let unchanged = places.into_iter().filter(|at| !is_changed(at));
        Some((under, unchanged.collect()))
    }

    fn any_lines() -> impl Strategy<Value = Lines> {
        let side = prop_oneof![Just(Commit::Base), Just(Commit::Head)];
        (side, 1..30_u32, 0..6_u32).prop_map(|(side, first, more)| Lines {
            side,
            path: path(AT),
            range: LineRange::new(first, first + more).unwrap(),
        })
    }

    proptest! {
        #![proptest_config(ProptestConfig {
            failure_persistence: None,
            ..ProptestConfig::default()
        })]

        #[test]
        fn under_each_change_are_its_lines_and_the_unchanged_ones_noted_there_and_nothing_else(
            rows in files(),
            noted in proptest::collection::vec(any_lines(), 0..=8),
        ) {
            let given: Vec<_> = rows.iter().map(Owned::row).collect();
            let file = file_of(FileStatus::Modified, &given);
            let ordered = in_order(&rows);
            let places: Vec<_> = noted.iter().map(|one| expected_place(&ordered, one)).collect();

            let by = file.with(&noted);
            let under = by.under.iter().map(|id| id.as_deref().map(by_change::name_of));
            let expected = places.iter().map(|one| one.as_ref().map(|(name, _)| name.clone()));
            prop_assert!(under.eq(expected));

            let names = expected_changes(&ordered).into_iter().map(|(name, ..)| name);
            let expected = names.map(|name| {
                let its = places.iter().flatten().filter(|(under, _)| *under == name);
                let its = its.flat_map(|(_, places)| places.iter().copied()).collect();
                let lines = expected_with(&ordered, &name, &its);
                (name, lines)
            });
            let expected: Vec<_> = expected.filter(|(_, lines)| !lines.is_empty()).collect();
            prop_assert_eq!(by_change::tell_by_change(&by.runs), expected);
        }

        #[test]
        fn some_lines_change_what_their_changed_lines_are_marked_with(
            rows in files(),
            lines in any_lines(),
        ) {
            let given: Vec<_> = rows.iter().map(Owned::row).collect();
            let file = file_of(FileStatus::Modified, &given);
            let by = file.with(&[]);
            let marked = by.runs.iter().flat_map(|run| &run.lines);
            let marked = marked.filter_map(|line| match (&line.mark, lines.side) {
                (LineMark::Added { new: at, change }, Commit::Head)
                | (LineMark::Removed { old: at, change }, Commit::Base) => Some((at, change)),
                _ => None,
            });
            let own = lines.range.first()..=lines.range.last();
            let marked = marked.filter(|(at, _)| own.contains(at));
            let expected: BTreeSet<_> = marked.map(|(_, change)| (**change).clone()).collect();
            prop_assert_eq!(lines.changed_in(&file.changed), expected);
        }

        /// Also where a noted stretch joins two of them.
        #[test]
        fn the_usual_stretches_are_the_runs_of_the_diff_with_nothing_noted(
            rows in files(),
            noted in proptest::collection::vec(any_lines(), 0..=8),
        ) {
            let given: Vec<_> = rows.iter().map(Owned::row).collect();
            let file = file_of(FileStatus::Modified, &given);
            let by = file.with(&noted);
            let usual = by.runs.iter().flat_map(|run| {
                run.usual().map(|lines| LineRun {
                    change: Arc::clone(&run.change),
                    lines: lines.to_vec(),
                })
            });
            prop_assert_eq!(usual.collect::<Vec<_>>(), file.with(&[]).runs);
        }

        #[test]
        fn by_change_each_changed_line_is_under_its_own_change_and_no_other(rows in files()) {
            let given: Vec<_> = rows.iter().map(Owned::row).collect();
            let file = file_of(FileStatus::Modified, &given);
            let ordered = in_order(&rows);
            let names = expected_changes(&ordered).into_iter().map(|(name, ..)| name);
            let expected = names.map(|name| {
                let lines = expected_under(&ordered, &name);
                (name, lines)
            });
            let expected: Vec<_> = expected.filter(|(_, lines)| !lines.is_empty()).collect();
            prop_assert_eq!(file.by_change(), expected);
        }

        #[test]
        fn the_lines_are_those_of_the_changes_shown(rows in files(), hide in any::<[bool; 12]>()) {
            let given: Vec<_> = rows.iter().map(Owned::row).collect();
            let file = file_of(FileStatus::Modified, &given);
            let ordered = in_order(&rows);

            let expected_list = expected_changes(&ordered);
            let changes = changes_in(&file.changed);
            let listed: Vec<_> = changes
                .iter()
                .map(|c| (c.id.clone(), c.added().get() as usize, c.removed().get() as usize))
                .collect();
            let wanted: Vec<_> = expected_list
                .iter()
                .map(|(name, added, removed)| (id(name), *added, *removed))
                .collect();
            prop_assert_eq!(listed, wanted);

            let names = expected_list.iter().map(|(name, ..)| name.clone());
            let hidden: BTreeSet<_> = names.zip(hide).filter(|(_, hide)| *hide).map(|h| h.0).collect();
            let ids: Vec<_> = hidden.iter().map(String::as_str).collect();
            let shown = expected_list.iter().filter(|(name, ..)| !hidden.contains(name));
            let shown = shown.fold((0, 0), |sum, (_, add, remove)| (sum.0 + add, sum.1 + remove));

            for extent in [Extent::Context, Extent::WholeFile] {
                let runs = file.read(&ids, extent).unwrap();
                prop_assert_eq!(tell(&runs), expected(&ordered, &hidden, extent));

                let lines = || runs.iter().flat_map(|run| &run.lines);
                let added = lines().filter(|l| matches!(l.mark, LineMark::Added { .. })).count();
                let is_removed = |mark: &LineMark| matches!(mark, LineMark::Removed { .. });
                let removed = lines().filter(|line| is_removed(&line.mark)).count();
                prop_assert_eq!((added, removed), shown);
                if extent == Extent::WholeFile && shown != (0, 0) {
                    let of_head = lines().filter(|line| !is_removed(&line.mark));
                    let text: String = of_head.map(|line| format!("{}\n", line.text)).collect();
                    prop_assert_eq!(text.as_bytes(), &file.head);
                }
            }
        }
    }
}
