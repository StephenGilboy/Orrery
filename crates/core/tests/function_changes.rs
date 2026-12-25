//! What happened to each Function, and which changed lines are in none.
//!
//! A File is written as one text that holds both of its sides, one line a row:
//!
//! ```text
//! = kept             | f.doc
//! - only in the base | f.sig
//! + only in the head | f.sig outer.body
//! ```
//!
//! After the bar stand the parts of Functions that the line is in, `doc`, `sig` or `body`, and
//! `test` for the flag. One with a `-` or a `+` before it counts on that side only. The Hunks and
//! line numbers are worked out from the rows, so they always fit a real pair of texts.
#![cfg(test)]

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use core_rules::change::functions::{
    FileFunctions, FunctionsError, function_changes, leave_out_unread,
};
use core_rules::map::{BlockState, Change, PlateName, Scene, SlotTable, lay_out};
use core_rules::model::{
    BlobId, CommitId, Content, Diff, FileChange, FileEntry, FileStatus, Function, FunctionChange,
    FunctionEdit, FunctionId, FunctionLines, Hunk, Kind, LineCount, LineNumber, LineRange,
    Packages, PullRequestId, QualifiedName, RepoPath, Snapshot,
};
use proptest::prelude::*;
use proptest::test_runner::TestRunner;

fn path(text: &str) -> RepoPath {
    RepoPath::new(text).unwrap()
}

fn commit(digit: char) -> CommitId {
    CommitId::new(&digit.to_string().repeat(40)).unwrap()
}

fn renamed(from: &str) -> FileStatus {
    FileStatus::Renamed { from: path(from) }
}

/// The lines of one part of a Function, first and last.
type Ends = Option<(u32, u32)>;

/// Doc, signature, body and the test flag of a Function on one side.
#[derive(Debug, Clone, Copy, Default)]
struct Parts {
    doc: Ends,
    signature: Ends,
    body: Ends,
    is_test: bool,
}

impl Parts {
    fn stretch(&mut self, part: &str, line: u32) {
        let ends = match part {
            "doc" => &mut self.doc,
            "sig" => &mut self.signature,
            "body" => &mut self.body,
            "test" => {
                self.is_test = true;
                return;
            }
            _ => panic!("{part} is no part"),
        };
        *ends = Some((ends.map_or(line, |(first, _)| first), line));
    }

    /// None for one that is not on this side.
    fn function(self, at: &str, name: &str) -> Option<Function> {
        let range = |ends: Ends| ends.map(|(a, b)| LineRange::new(a, b).unwrap());
        let (doc, signature, body) = (range(self.doc), range(self.signature), range(self.body));
        Some(Function {
            id: FunctionId {
                path: path(at),
                name: QualifiedName::new(name).unwrap(),
            },
            lines: FunctionLines::new(doc, signature, body).ok()?,
            is_test: self.is_test,
        })
    }
}

/// One side of a File: how many lines it has, and its Functions by name.
#[derive(Debug, Clone, Default)]
struct Side {
    lines: u32,
    functions: BTreeMap<String, Parts>,
}

/// A File of both Commits.
#[derive(Debug, Clone)]
struct Sides {
    status: FileStatus,
    at: String,
    base: Side,
    head: Side,
    hunks: Vec<Hunk>,
    /// The sides whose File is binary.
    binary: [bool; 2],
}

/// Reads a File from its rows.
fn file(at: &str, status: FileStatus, text: &str) -> Sides {
    let rows = text.lines().filter(|row| !row.trim().is_empty());
    let rows = rows.map(|row| {
        let row = row.trim_start();
        let (mark, rest) = row.split_at(1);
        let tags = rest.rsplit_once('|').map_or("", |(_, tags)| tags);
        let tags = tags.split_whitespace().map(str::to_owned).collect();
        (mark.chars().next().unwrap(), tags)
    });
    sides(at, status, rows.collect())
}

/// A File from the mark and the tags of each row.
fn sides(at: &str, status: FileStatus, rows: Vec<(char, Vec<String>)>) -> Sides {
    let (mut base, mut head) = (Side::default(), Side::default());
    let (mut hunks, mut old, mut new): (Vec<Hunk>, Ends, Ends) = (vec![], None, None);
    let mut close = |old: &mut Ends, new: &mut Ends| {
        let range = |ends: &mut Ends| ends.take().map(|(a, b)| LineRange::new(a, b).unwrap());
        hunks.extend(Hunk::new(range(old), range(new)).ok());
    };
    for (mark, tags) in rows {
        let grow = |ends: &mut Ends, line| *ends = Some((ends.map_or(line, |e| e.0), line));
        assert!("=-+".contains(mark), "{mark} is no mark");
        if mark == '=' {
            close(&mut old, &mut new);
        }
        for (here, side, ends) in [('-', &mut base, &mut old), ('+', &mut head, &mut new)] {
            if mark != '=' && mark != here {
                continue;
            }
            side.lines += 1;
            if mark == here {
                grow(ends, side.lines);
            }
            for tag in &tags {
                let bare = tag.trim_start_matches(here);
                if bare.starts_with(['-', '+']) {
                    continue;
                }
                let (name, part) = bare.rsplit_once('.').unwrap();
                let parts = side.functions.entry(name.to_owned()).or_default();
                parts.stretch(part, side.lines);
            }
        }
    }
    close(&mut old, &mut new);
    Sides {
        status,
        at: at.to_owned(),
        base,
        head,
        hunks,
        binary: [false; 2],
    }
}

/// A Pull request: its two Snapshots and its Diff.
struct Pull {
    base: Snapshot,
    head: Snapshot,
    diff: Diff,
}

impl Pull {
    fn of(files: &[Sides]) -> Self {
        let changes = files.iter().map(|file| {
            let is_binary = file.binary != [false; 2];
            let content = if is_binary {
                Content::Binary
            } else {
                Content::Text
            };
            FileChange::new(
                path(&file.at),
                file.status.clone(),
                content,
                file.hunks.clone(),
            )
            .unwrap()
        });
        let changes: Vec<_> = changes.collect();
        let old = |(file, change): (&Sides, &FileChange)| {
            let at = change.base_path()?.as_str().to_owned();
            Some((at, file.base.clone(), file.binary[0]))
        };
        let new = |file: &Sides| {
            let is_there = file.status != FileStatus::Deleted;
            is_there.then(|| (file.at.clone(), file.head.clone(), file.binary[1]))
        };
        Self {
            base: snapshot('a', files.iter().zip(&changes).filter_map(old).collect()),
            head: snapshot('b', files.iter().filter_map(new).collect()),
            diff: Diff::new(
                PullRequestId {
                    base: commit('a'),
                    head: commit('b'),
                },
                changes,
                vec![],
            )
            .unwrap(),
        }
    }

    fn read(&self) -> Vec<FileFunctions> {
        function_changes(&self.base, &self.head, &self.diff).unwrap()
    }

    /// The Scene with these Function changes.
    fn scene(&self, files: &[FileFunctions], kind_of: &dyn Fn(&RepoPath) -> Kind) -> Scene {
        let functions: Vec<_> = files.iter().flat_map(|f| f.changes().to_vec()).collect();
        let change = Change {
            base: &self.base,
            head: &self.head,
            diff: &self.diff,
            functions: &functions,
            kind_of,
        };
        lay_out(&change, &SlotTable::default()).unwrap().0
    }
}

fn snapshot(digit: char, files: Vec<(String, Side, bool)>) -> Snapshot {
    let (mut entries, mut functions) = (vec![], vec![]);
    for (at, side, is_binary) in files {
        let (content, lines) = if is_binary {
            (Content::Binary, 0)
        } else {
            (Content::Text, u64::from(side.lines))
        };
        let blob = BlobId::new(&"c".repeat(40)).unwrap();
        entries.push(FileEntry::new(path(&at), blob, content, LineCount::new(lines)).unwrap());
        // Only text has Functions.
        let found = side.functions.iter().filter(|_| !is_binary);
        functions.extend(found.filter_map(|(name, parts)| parts.function(&at, name)));
    }
    let packages = Packages::new(vec![]).unwrap();
    Snapshot::new(commit(digit), packages, entries, functions, vec![]).unwrap()
}

fn told(change: &FunctionChange) -> String {
    let (added, removed) = (change.added().get(), change.removed().get());
    let (name, edit) = (&change.id().name, change.edit());
    format!("{name} {edit:?} +{added} -{removed}")
}

/// Each Function change of a File in one line, and the lines outside in the last.
fn tell(file: &FileFunctions) -> Vec<String> {
    let (added, removed) = (file.added_outside().get(), file.removed_outside().get());
    let mut lines: Vec<_> = file.changes().iter().map(told).collect();
    lines.push(format!("outside +{added} -{removed}"));
    lines
}

/// What is told of one modified File.
fn tell_text(text: &str) -> Vec<String> {
    let pull = Pull::of(&[file("src/a.rs", FileStatus::Modified, text)]);
    let [file] = &pull.read()[..] else {
        panic!("one File gives one answer");
    };
    tell(file)
}

/// Files whose Functions one of the two Snapshots lacks though there may be some.
mod unread {
    use std::collections::BTreeSet;

    use super::*;

    /// One Function `f` in each side a File has, with one changed line in it.
    const F: &str = "
        = fn f() {  | f.sig
        - a         | f.body
        + b         | f.body
        = }         | f.body";

    /// The paths of the Functions that are left in the base and in the head.
    fn left(files: &[Sides], in_base: &[&str], in_head: &[&str]) -> [Vec<String>; 2] {
        let set = |paths: &[&str]| -> BTreeSet<_> { paths.iter().map(|at| path(at)).collect() };
        let Pull { base, head, diff } = Pull::of(files);
        let files = [&base, &head].map(|snapshot| snapshot.files().to_vec());
        let (base, head) = leave_out_unread(&diff, (base, &set(in_base)), (head, &set(in_head)));
        // The Files themselves stay.
        assert_eq!([base.files(), head.files()], files);
        // What comes out is what the Core can take.
        function_changes(&base, &head, &diff).unwrap();
        [base, head].map(|snapshot| {
            let functions = snapshot.functions().iter();
            functions.map(|f| f.id.path.to_string()).collect()
        })
    }

    #[test]
    fn a_file_that_one_side_lacks_the_functions_of_has_none_on_either() {
        let files = || {
            let modified = |at| file(at, FileStatus::Modified, F);
            [modified("a.rs"), modified("b.rs"), modified("c.rs")]
        };
        assert_eq!(left(&files(), &[], &[]), [["a.rs", "b.rs", "c.rs"]; 2]);
        assert_eq!(left(&files(), &["b.rs"], &[]), [["a.rs", "c.rs"]; 2]);
        assert_eq!(left(&files(), &[], &["b.rs"]), [["a.rs", "c.rs"]; 2]);
        assert_eq!(left(&files(), &["a.rs"], &["b.rs"]), [["c.rs"]; 2]);
        // One that isn't in the Diff changes nothing.
        assert_eq!(
            left(&files(), &["d.rs"], &["d.rs"]),
            [["a.rs", "b.rs", "c.rs"]; 2]
        );
    }

    /// Another File now stands at its old path, and is a File of its own.
    #[test]
    fn a_renamed_file_is_one_file_and_the_one_at_its_old_path_another() {
        let files = || {
            [
                file("new.rs", renamed("old.rs"), F),
                file("old.rs", FileStatus::Added, "+ fn g() {} | g.body"),
            ]
        };
        let nothing: [&str; 0] = [];
        assert_eq!(
            left(&files(), &["old.rs"], &[]),
            [&nothing[..], &["old.rs"]]
        );
        assert_eq!(
            left(&files(), &[], &["new.rs"]),
            [&nothing[..], &["old.rs"]]
        );
        assert_eq!(left(&files(), &[], &["old.rs"]), [["old.rs"], ["new.rs"]]);
        // No File of the base is there.
        assert_eq!(
            left(&files(), &["new.rs"], &[]),
            [&["old.rs"][..], &["new.rs", "old.rs"]]
        );
    }

    #[test]
    fn a_deleted_file_without_its_functions_has_none() {
        let gone = || [file("gone.rs", FileStatus::Deleted, "- fn f() {} | f.body")];
        assert_eq!(left(&gone(), &[], &[])[0], ["gone.rs"]);
        assert_eq!(left(&gone(), &["gone.rs"], &[])[0], [""; 0]);
    }
}

mod the_five_edits {
    use super::*;

    /// A Function of two lines a part, with the lines after its doc, signature and body.
    fn with(after_doc: &str, after_signature: &str, after_body: &str) -> Vec<String> {
        tell_text(&format!(
            "
            = use x;       |
            = /// Adds     | f.doc
            {after_doc}
            = /// numbers. | f.doc
            = fn f(        | f.sig
            {after_signature}
            = ) {{         | f.sig
            =   a          | f.body
            {after_body}
            = }}           | f.body
            = const X      |
            "
        ))
    }

    #[test]
    fn a_change_in_one_part_is_named_after_it() {
        for (rows, lines) in [
            ("- x | f.PART", "+0 -1"),
            ("+ x | f.PART", "+1 -0"),
            ("- x | f.PART\n+ y | f.PART\n+ z | f.PART", "+2 -1"),
        ] {
            let [doc, signature, body] = ["doc", "sig", "body"].map(|p| rows.replace("PART", p));
            let outside = "outside +0 -0".to_owned();
            let expected = |edit| vec![format!("f {edit} {lines}"), outside.clone()];
            assert_eq!(with(&doc, "", ""), expected("DocOnly"));
            assert_eq!(with("", &signature, ""), expected("Signature"));
            assert_eq!(with("", "", &body), expected("Body"));
        }
    }

    #[test]
    fn of_several_changed_parts_signature_wins_over_body_and_body_over_doc() {
        let (doc, signature, body) = ("- x | f.doc", "+ x | f.sig", "- x | f.body");
        for (parts, expected) in [
            ((doc, "", body), "f Body +0 -2"),
            ((doc, signature, ""), "f Signature +1 -1"),
            (("", signature, body), "f Signature +1 -1"),
            ((doc, signature, body), "f Signature +1 -2"),
        ] {
            let told = with(parts.0, parts.1, parts.2);
            assert_eq!(told, [expected, "outside +0 -0"], "{parts:?}");
        }
    }

    #[test]
    fn a_doc_that_appears_or_goes_away_is_doc_only() {
        let text = |mark| {
            format!("{mark} /// Adds. | f.doc\n= fn f() {{ | f.sig\n= a | f.body\n= }} | f.body")
        };
        assert_eq!(tell_text(&text('+')), ["f DocOnly +1 -0", "outside +0 -0"]);
        assert_eq!(tell_text(&text('-')), ["f DocOnly +0 -1", "outside +0 -0"]);
    }

    #[test]
    fn a_function_that_is_only_declared_can_change_its_signature() {
        let told = tell_text("- fn f(); | f.sig\n+ fn f(a); | f.sig");
        assert_eq!(told, ["f Signature +1 -1", "outside +0 -0"]);
    }

    #[test]
    fn a_function_on_one_line_on_either_side_changes_its_body() {
        let one_line = "| f.body";
        let block = ["+ f = () => { | f.sig", "+ a | f.body", "+ } | f.body"].join("\n");
        let both = format!("- f = () => a {one_line}\n+ f = () => b {one_line}");
        assert_eq!(tell_text(&both), ["f Body +1 -1", "outside +0 -0"]);

        let unfolded = format!("= /** */ | f.doc\n- f = () => a {one_line}\n{block}");
        assert_eq!(tell_text(&unfolded), ["f Body +3 -1", "outside +0 -0"]);
        let folded = unfolded
            .replace("- f", "* f")
            .replace("+ ", "- ")
            .replace("* f", "+ f");
        assert_eq!(tell_text(&folded), ["f Body +1 -3", "outside +0 -0"]);
    }

    #[test]
    fn a_function_on_one_line_with_only_its_doc_changed_is_doc_only() {
        let told = tell_text("- /** a */ | f.doc\n+ /** b */ | f.doc\n= f = () => a | f.body");
        assert_eq!(told, ["f DocOnly +1 -1", "outside +0 -0"]);
        let told = tell_text("- /** a */ | f.doc\n= f = () => a | f.body\n= x |");
        assert_eq!(told, ["f DocOnly +0 -1", "outside +0 -0"]);
    }

    #[test]
    fn a_declared_function_that_gets_a_body_changes_its_signature_unless_it_is_on_one_line() {
        let declared = "- fn f(); | f.sig";
        let block = tell_text(&format!("{declared}\n+ fn f() {{ | f.sig\n+ }} | f.body"));
        assert_eq!(block, ["f Signature +2 -1", "outside +0 -0"]);
        let one_line = tell_text(&format!("{declared}\n+ fn f() {{}} | f.body"));
        assert_eq!(one_line, ["f Body +1 -1", "outside +0 -0"]);
        let back = tell_text("- fn f() {} | f.body\n+ fn f(); | f.sig");
        assert_eq!(back, ["f Body +1 -1", "outside +0 -0"]);
    }
}

mod matching {
    use super::*;

    #[test]
    fn a_function_of_one_commit_is_added_or_removed_and_an_untouched_one_is_not_told() {
        let told = tell_text(
            "
            - fn gone() {      | gone.sig
            -   1              | gone.body
            - }                | gone.body
            -                  |
            = fn same() {      | same.sig
            = }                | same.body
            +                  |
            + /// New.         | new.doc
            + fn new() {       | new.sig
            +   2              | new.body
            + }                | new.body
            ",
        );
        assert_eq!(
            told,
            ["gone Removed +0 -3", "new Added +4 -0", "outside +1 -1"]
        );
    }

    #[test]
    fn a_renamed_function_is_one_removed_and_one_added_with_only_its_changed_lines() {
        let told = tell_text(
            "
            - fn old() {  | old.sig
            + fn new() {  | new.sig
            =   1         | -old.body +new.body
            = }           | -old.body +new.body
            ",
        );
        assert_eq!(
            told,
            ["new Added +1 -0", "old Removed +0 -1", "outside +0 -0"]
        );
    }

    #[test]
    fn each_method_of_a_renamed_impl_is_removed_and_added_with_no_line() {
        let told = tell_text(
            "
            - impl A {      |
            + impl B {      |
            =   fn f() {    | -A::f.sig  +B::f.sig
            =   }           | -A::f.body +B::f.body
            =   fn g() {    | -A::g.sig  +B::g.sig
            =   }           | -A::g.body +B::g.body
            = }             |
            ",
        );
        assert_eq!(
            told,
            [
                "A::f Removed +0 -0",
                "B::f Added +0 -0",
                "A::g Removed +0 -0",
                "B::g Added +0 -0",
                "outside +1 -1"
            ]
        );
    }

    #[test]
    fn a_removed_line_is_looked_up_in_the_base_and_an_added_one_in_the_head() {
        // `g` stands on lines 5 to 8 of the base and 1 to 4 of the head, `f` the other way round,
        // so either side looked up in the other Commit names the wrong one.
        let told = tell_text(
            "
            + fn g() {   | g.sig
            +   1        | g.body
            +   2        | g.body
            + }          | g.body
            = fn f() {   | f.sig
            =   1        | f.body
            =   2        | f.body
            = }          | f.body
            - fn g() {   | g.sig
            -   1        | g.body
            -   2        | g.body
            - }          | g.body
            ",
        );
        assert_eq!(told, ["g Signature +4 -4", "outside +0 -0"]);
    }

    #[test]
    fn an_added_file_has_only_added_functions_and_a_deleted_one_only_removed() {
        let text = "+ use x; |\n+ fn f() { | f.sig\n+ } | f.body";
        let added = file("a.rs", FileStatus::Added, text);
        let deleted = file("b.rs", FileStatus::Deleted, &text.replace('+', "-"));
        let read = Pull::of(&[added, deleted]).read();
        assert_eq!(tell(&read[0]), ["f Added +2 -0", "outside +1 -0"]);
        assert_eq!(tell(&read[1]), ["f Removed +0 -2", "outside +0 -1"]);
    }

    #[test]
    fn in_a_renamed_file_only_the_function_with_an_edited_body_is_told() {
        let text = "
            = fn f() {  | f.sig
            - 1         | f.body
            + 2         | f.body
            = }         | f.body
            = fn g() {  | g.sig
            = }         | g.body
            ";
        let read = Pull::of(&[file("src/b.rs", renamed("src/a.rs"), text)]).read();
        assert_eq!(read[0].path(), &path("src/b.rs"));
        assert_eq!(tell(&read[0]), ["f Body +1 -1", "outside +0 -0"]);
        assert_eq!(read[0].changes()[0].id().path, path("src/b.rs"));
    }

    #[test]
    fn a_function_removed_from_a_renamed_file_has_the_path_it_had_beside_a_new_file_there() {
        let text = "- fn f() {} | f.body\n= x |";
        let files = [
            file("a.rs", FileStatus::Added, "+ fn f() {} | f.body"),
            file("b.rs", renamed("a.rs"), text),
        ];
        let pull = Pull::of(&files);
        let read = pull.read();
        assert_eq!(tell(&read[0]), ["f Added +1 -0", "outside +0 -0"]);
        assert_eq!(tell(&read[1]), ["f Removed +0 -1", "outside +0 -0"]);
        assert_eq!(read[1].path(), &path("b.rs"));
        assert_eq!(read[1].changes()[0].id().path, path("a.rs"));

        let scene = pull.scene(&read, &|_| Kind::Code);
        let ids = scene
            .blocks
            .iter()
            .filter(|b| b.plate == PlateName::Functions);
        let ids: Vec<_> = ids.map(|block| block.id.to_string()).collect();
        assert_eq!(ids, ["function:a.rs//f", "function:b.rs//f"]);
    }

    #[test]
    fn a_file_with_no_hunks_has_no_function_changes() {
        let text = "= fn f() {} | f.body";
        let only_head = "= fn f() {} | +f.body";
        let mut to_binary = file("a.ts", FileStatus::Modified, text);
        to_binary.binary = [false, true];
        let mut from_binary = file("b.ts", FileStatus::Modified, text);
        from_binary.binary = [true, false];
        let read = Pull::of(&[
            to_binary,
            from_binary,
            file("c.ts", FileStatus::Modified, text),
            file("d.ts", renamed("d.js"), only_head),
        ])
        .read();
        let paths: Vec<_> = read.iter().map(|file| file.path().as_str()).collect();
        assert_eq!(paths, ["a.ts", "b.ts", "c.ts", "d.ts"]);
        for file in &read {
            assert_eq!(tell(file), ["outside +0 -0"], "{}", file.path());
        }
    }

    #[test]
    fn an_empty_diff_gives_nothing() {
        assert_eq!(Pull::of(&[]).read(), []);
    }

    #[test]
    fn function_changes_are_ordered_by_first_line_and_then_by_name() {
        // `z` starts first and ends last, and `b` and `a` stand on one line.
        let told = tell_text(
            "
            + fn z() {              | z.sig
            +   fn m() {            | z.body m.sig
            +   }                   | z.body m.body
            + }                     | z.body
            = x                     |
            + fn b() {} fn a() {}   | b.body a.body
            ",
        );
        assert_eq!(
            told,
            [
                "z Added +2 -0",
                "m Added +2 -0",
                "a Added +0 -0",
                "b Added +1 -0",
                "outside +0 -0"
            ]
        );
    }
}

mod order {
    use super::*;

    #[test]
    fn a_function_of_both_commits_stands_where_the_head_has_it() {
        let told = tell_text(
            "
            + fn g() {}   | g.body
            - fn f() {}   | f.body
            + fn f() { }  | f.body
            = x           |
            - fn g() {}   | g.body
            ",
        );
        assert_eq!(told, ["g Body +1 -1", "f Body +1 -1", "outside +0 -0"]);
    }

    #[test]
    fn the_first_line_of_a_function_is_its_doc_s() {
        let told = tell_text("+ /// Z | z.doc\n+ fn a() {} | a.body\n+ fn z() {} | z.body");
        assert_eq!(told, ["z Added +2 -0", "a Added +1 -0", "outside +0 -0"]);
    }
}

mod whose_line {
    use super::*;

    #[test]
    fn a_hunk_over_two_functions_is_split_between_them_and_the_file() {
        let told = tell_text(
            "
            = fn f() {    | f.sig
            - 1           | f.body
            - }           | f.body
            -             |
            - /// G.      | g.doc
            - /// g.      | g.doc
            - fn g() {    | g.sig
            + 2           | f.body
            + 3           | f.body
            + 4           | f.body
            + }           | f.body
            + //          |
            +             |
            + fn g(a) {   | g.sig
            = }           | g.body
            ",
        );
        assert_eq!(told, ["f Body +4 -2", "g Signature +1 -3", "outside +2 -1"]);
    }

    /// Two Functions, one inside the other, with a changed line at one place.
    fn nested(place: usize) -> Vec<String> {
        let rows = [
            "= fn outer() {     | outer.sig",
            "=   a              | outer.body",
            "=   #[x]           | outer.body",
            "=   /// Inner.     | outer.body o::in.doc",
            "=   fn in() {      | outer.body o::in.sig",
            "=     fn deep() {  | outer.body o::in.body o::in::deep.sig",
            "=     }            | outer.body o::in.body o::in::deep.body",
            "=   }              | outer.body o::in.body",
            "=   b              | outer.body",
            "= }                | outer.body",
        ];
        let changed = rows.iter().enumerate().map(|(at, row)| match at {
            _ if at == place => format!("{}\n{}", row.replace('=', "-"), row.replace('=', "+")),
            _ => (*row).to_owned(),
        });
        tell_text(&changed.collect::<Vec<_>>().join("\n"))
    }

    #[test]
    fn a_line_in_a_nested_function_counts_for_the_innermost_only() {
        for (place, expected) in [
            (0, "outer Signature +1 -1"),
            (1, "outer Body +1 -1"),
            // Above the doc of the inner one, so it is no part of that.
            (2, "outer Body +1 -1"),
            (3, "o::in DocOnly +1 -1"),
            (4, "o::in Signature +1 -1"),
            (5, "o::in::deep Signature +1 -1"),
            (6, "o::in::deep Body +1 -1"),
            (7, "o::in Body +1 -1"),
            (8, "outer Body +1 -1"),
            (9, "outer Body +1 -1"),
        ] {
            assert_eq!(nested(place), [expected, "outside +0 -0"], "line {place}");
        }
    }

    #[test]
    fn a_nested_function_that_is_new_leaves_the_outer_one_as_it_was() {
        let told = tell_text(
            "
            = fn f() {      | f.sig
            +   fn g() {    | f.body f::g.sig
            +   }           | f.body f::g.body
            = }             | f.body
            ",
        );
        assert_eq!(told, ["f::g Added +2 -0", "outside +0 -0"]);
    }

    #[test]
    fn a_line_with_two_functions_on_it_counts_once() {
        for (why, rows, expected) in [
            (
                "both on one line, one inside the other",
                "- x | f.body f::g.body\n+ y | f.body f::g.body",
                "f::g Body +1 -1",
            ),
            (
                "an inner one on the first line of the outer one",
                "- x | f.sig f::g.body\n+ y | f.sig f::g.body\n= } | f.body",
                "f::g Body +1 -1",
            ),
            (
                "an inner one, first by name, on the first line of the outer one",
                "- x | f.sig a.body\n+ y | f.sig a.body\n= } | f.body",
                "a Body +1 -1",
            ),
            (
                "one ends where the next, first by name, begins",
                "= fn f() {| f.sig\n- } a | f.body a.sig\n+ } a() | f.body a.sig\n= } | a.body",
                "a Signature +1 -1",
            ),
        ] {
            assert_eq!(tell_text(rows), [expected, "outside +0 -0"], "{why}");
        }
    }

    #[test]
    fn a_changed_line_outside_every_function_stays_with_its_file() {
        let told = tell_text(
            "
            + use x;       |
            = fn f() {     | f.sig
            = }            | f.body
            - const X      |
            + const X      |
            + const Y      |
            = fn g() {     | g.sig
            = }            | g.body
            - // end       |
            - //           |
            ",
        );
        assert_eq!(told, ["outside +3 -3"]);
        assert_eq!(tell_text("- a |\n+ b |\n+ c |"), ["outside +2 -1"]);
    }

    #[test]
    fn a_line_between_the_parts_of_a_function_is_not_in_it() {
        let alone = "
            + #[a]        |
            = /// F.      | f.doc
            +             |
            = fn f()      | f.sig
            +             |
            = {           | f.body
            = }           | f.body
            ";
        assert_eq!(tell_text(alone), ["outside +3 -0"]);
        let inside = "
            = fn o() {    | o.sig
            + #[a]        | o.body
            = /// F.      | o.body f.doc
            +             | o.body
            = fn f()      | o.body f.sig
            +             | o.body
            = {           | o.body f.body
            = }           | o.body f.body
            = }           | o.body
            ";
        assert_eq!(tell_text(inside), ["o Body +3 -0", "outside +0 -0"]);
    }
}

mod asked_by_line {
    use super::*;

    /// The name of the Function change of each line, or a dot, on the base's side and on the
    /// head's. It asks for one line more than there is.
    fn whose(text: &str) -> [String; 2] {
        let file = file("src/b.rs", renamed("src/a.rs"), text);
        let pull = Pull::of(std::slice::from_ref(&file));
        let [read] = &pull.read()[..] else {
            panic!("one File gives one answer");
        };
        let name = |change: Option<&FunctionChange>| {
            change.map_or(".".to_owned(), |change| change.id().name.to_string())
        };
        let line = |line| LineNumber::new(line).unwrap();
        let removed = (1..=file.base.lines + 1).map(|at| name(read.of_removed_line(line(at))));
        let added = (1..=file.head.lines + 1).map(|at| name(read.of_added_line(line(at))));
        [removed.collect::<Vec<_>>(), added.collect()].map(|names| names.join(" "))
    }

    #[test]
    fn each_changed_line_of_a_hunk_over_two_functions_names_its_own() {
        let whose = whose(
            "
            = fn f() {    | f.sig
            - 1           | f.body
            - }           | f.body
            -             |
            - fn g() {    | g.sig
            + 2           | f.body
            + }           | f.body
            + //          |
            +             |
            + fn g(a) {   | g.sig
            =   3         | g.body
            - }           | g.body
            + };          | g.body
            =             |
            ",
        );
        assert_eq!(whose, [". f f . g . g . .", ". f f . . g . g . ."]);
    }

    #[test]
    fn a_line_in_a_nested_function_names_the_innermost() {
        let whose = whose(
            "
            - fn f() {     | f.sig
            + fn f(a) {    | f.sig
            +   1          | f.body
            +   fn in() {  | f.body f::in.sig
            =     2        | f.body f::in.body
            +   }          | f.body f::in.body
            +   3          | f.body
            - }            | f.body
            + };           | f.body
            ",
        );
        assert_eq!(whose, ["f . f .", "f f f::in . f::in f f ."]);
    }

    #[test]
    fn a_line_number_names_another_function_on_each_side() {
        let whose = whose(
            "
            - fn old() {}    | old.body
            - fn f() {}      | f.body
            + fn f() { }     | f.body
            + fn new() {}    | new.body
            ",
        );
        assert_eq!(whose, ["old f .", "f new ."]);
    }

    #[test]
    fn a_function_whose_own_lines_did_not_change_is_named_by_none() {
        let text = "- impl A { |\n+ impl B { |\n= fn f() {} | -A::f.body +B::f.body";
        assert_eq!(whose(text), [". . .", ". . ."]);
        assert_eq!(whose("= fn f() {} | f.body"), [". .", ". ."]);
    }

    #[test]
    fn the_change_named_is_the_one_in_the_list() {
        let text = "- fn f() {} | f.body\n- fn g() {} | g.body\n+ fn f() { } | f.body";
        let read = Pull::of(&[file("a.rs", FileStatus::Modified, text)]).read();
        let line = LineNumber::new(1).unwrap();
        assert_eq!(told(read[0].of_removed_line(line).unwrap()), "f Body +1 -1");
        assert_eq!(read[0].of_added_line(line), read[0].of_removed_line(line));
        let second = LineNumber::new(2).unwrap();
        assert_eq!(
            told(read[0].of_removed_line(second).unwrap()),
            "g Removed +0 -1"
        );
    }
}

mod tests_in_code {
    use super::*;

    #[test]
    fn a_changed_test_in_a_code_file_carries_the_flag_and_the_file_stays_code() {
        let pull = Pull::of(&[file(
            "src/a.rs",
            FileStatus::Modified,
            "
            - fn f() {}     | f.body
            + fn f() { 1 }  | f.body
            + #[test]       | t.sig t.test
            = fn t() {      | t.sig
            = }             | t.body
            - #[test]       | u.sig u.test
            = fn u() {      | u.sig
            = }             | u.body
            - #[test]       | gone.sig gone.test
            - fn gone() {   | gone.sig
            - }             | gone.body
            + #[test]       | new.sig new.test
            + fn new() {    | new.sig
            + }             | new.body
            ",
        )]);
        let read = pull.read();
        let flags = read[0].changes().iter();
        let mut flags: Vec<_> = flags.map(|c| (c.id().name.as_str(), c.is_test())).collect();
        flags.sort_unstable();
        // The flag is the head's, or the base's for what the head no longer has.
        let expected = [
            ("f", false),
            ("gone", true),
            ("new", true),
            ("t", true),
            ("u", false),
        ];
        assert_eq!(flags, expected);

        let scene = pull.scene(&read, &|_| Kind::Code);
        let state = |id: &str| {
            let found = scene.blocks.iter().find(|block| block.id.to_string() == id);
            found.unwrap().state
        };
        let code = BlockState::File {
            kind: Kind::Code,
            is_removed: false,
        };
        assert_eq!(state("file:src/a.rs"), code);
        let test = BlockState::Function {
            edit: FunctionEdit::Signature,
            is_test: true,
        };
        assert_eq!(state("function:src/a.rs//t"), test);
    }
}

mod refusals {
    use super::*;

    fn pull() -> Pull {
        let text = "- fn f() {} | f.body\n+ fn f() { } | f.body";
        Pull::of(&[file("b.rs", renamed("a.rs"), text)])
    }

    #[test]
    fn a_snapshot_of_another_commit_is_refused() {
        let Pull { base, head, diff } = pull();
        let other = |expected, found| {
            Err(FunctionsError::OtherCommit {
                expected: commit(expected),
                found: commit(found),
            })
        };
        assert_eq!(function_changes(&head, &head, &diff), other('a', 'b'));
        assert_eq!(function_changes(&base, &base, &diff), other('b', 'a'));
        assert_eq!(function_changes(&head, &base, &diff), other('a', 'b'));
    }

    #[test]
    fn a_file_that_its_snapshot_lacks_is_refused() {
        let Pull { base, head, diff } = pull();
        let missing = |at| Err(FunctionsError::FileMissing(path(at)));
        let no_base = snapshot('a', vec![]);
        assert_eq!(function_changes(&no_base, &head, &diff), missing("a.rs"));
        let no_head = snapshot('b', vec![]);
        assert_eq!(function_changes(&base, &no_head, &diff), missing("b.rs"));
    }

    #[test]
    fn a_file_of_any_status_that_its_snapshot_lacks_is_refused() {
        let missing = Err(FunctionsError::FileMissing(path("c.rs")));
        // Each with whether the base and the head have the File.
        for (status, text, [in_base, in_head]) in [
            (FileStatus::Added, "+ x |", [false, true]),
            (FileStatus::Deleted, "- x |", [true, false]),
            (FileStatus::Modified, "- x |\n+ y |", [true, true]),
            (FileStatus::Modified, "= x |", [true, true]),
        ] {
            let why = format!("{status:?} {text}");
            let Pull { base, head, diff } = Pull::of(&[file("c.rs", status, text)]);
            assert!(function_changes(&base, &head, &diff).is_ok(), "{why}");
            let (no_base, no_head) = (snapshot('a', vec![]), snapshot('b', vec![]));
            if in_base {
                assert_eq!(function_changes(&no_base, &head, &diff), missing, "{why}");
            }
            if in_head {
                assert_eq!(function_changes(&base, &no_head, &diff), missing, "{why}");
            }
        }
    }
}

mod any_pull_request {
    use super::*;

    /// A Function laid over the rows: where it starts, how many rows its doc, a gap, its
    /// signature and its body take, whether the base and the head have it, and its flag.
    type Laid = (usize, [usize; 4], [bool; 2], bool);

    fn laid() -> impl Strategy<Value = Laid> {
        let lengths = (0..3_usize, 0..2_usize, 0..3_usize, 0..7_usize);
        let is_there = prop_oneof![
            4 => Just([true, true]),
            1 => Just([true, false]),
            1 => Just([false, true]),
        ];
        let lengths = lengths.prop_map(|(a, b, c, d)| [a, b, c, d]);
        (0..16_usize, lengths, is_there, any::<bool>())
    }

    /// The tags of the rows that Functions named by a letter take.
    fn tags(rows: usize, functions: &[Laid]) -> Vec<Vec<String>> {
        let mut tags = vec![vec![]; rows];
        for (name, (start, lengths, is_there, is_test)) in ('a'..).zip(functions) {
            let side = match is_there {
                [true, false] => "-",
                [false, true] => "+",
                _ => "",
            };
            let mut row = *start;
            for (part, length) in ["doc", "gap", "sig", "body"].into_iter().zip(lengths) {
                for tags in tags.iter_mut().skip(row).take(*length) {
                    if part != "gap" {
                        tags.push(format!("{side}{name}.{part}"));
                        tags.extend(is_test.then(|| format!("{side}{name}.test")));
                    }
                }
                row += length;
            }
        }
        tags
    }

    fn files() -> impl Strategy<Value = Sides> {
        let marks = prop_oneof![4 => Just('='), 2 => Just('-'), 2 => Just('+')];
        let marks = proptest::collection::vec(marks, 0..18);
        let functions = proptest::collection::vec(laid(), 0..6);
        (0..12, marks, functions).prop_map(|(what, mut marks, functions)| {
            let status = match what {
                0 => FileStatus::Added,
                1 => FileStatus::Deleted,
                2..5 => renamed("old"),
                _ => FileStatus::Modified,
            };
            match what {
                0 => marks.fill('+'),
                1 => marks.fill('-'),
                5 => marks.fill('='),
                _ => {}
            }
            let tags = tags(marks.len(), &functions);
            sides("new", status, marks.into_iter().zip(tags).collect())
        })
    }

    fn pulls() -> impl Strategy<Value = Vec<Sides>> {
        proptest::collection::vec(files(), 0..4).prop_map(|mut files| {
            for (number, file) in files.iter_mut().enumerate() {
                file.at = format!("{number}.rs");
                if matches!(file.status, FileStatus::Renamed { .. }) {
                    file.status = renamed(&format!("old/{number}.rs"));
                }
            }
            files
        })
    }

    /// How strong a part is, and the Function that has the line, by looking through all.
    fn holder(functions: &[Function], line: u32) -> Option<(&Function, u8)> {
        let line = LineNumber::new(line).unwrap();
        let mut best: Option<(&Function, u8)> = None;
        for function in functions {
            let lines = function.lines;
            let parts = [(lines.doc(), 1), (lines.body(), 2), (lines.signature(), 3)];
            let part = parts
                .iter()
                .find(|(p, _)| p.is_some_and(|p| p.contains(line)));
            let Some((_, part)) = part else { continue };
            let is_inside = best.is_none_or(|(other, _)| {
                let (this, that) = (lines, other.lines);
                this.first() > that.first()
                    || this.first() == that.first()
                        && (this.last() < that.last()
                            || this.last() == that.last() && function.id.name > other.id.name)
            });
            if is_inside {
                best = Some((function, *part));
            }
        }
        best
    }

    /// What a File should give, worked out line by line and Function by Function.
    fn expected(change: &FileChange, base: &[Function], head: &[Function]) -> Vec<String> {
        // Strongest part, added and removed of each name.
        let mut sums: BTreeMap<&str, (u8, u64, u64)> = BTreeMap::new();
        let (mut added_outside, mut removed_outside) = (0, 0);
        for hunk in change.hunks() {
            for (range, functions, is_added) in [
                (hunk.old_range(), base, false),
                (hunk.new_range(), head, true),
            ] {
                let Some(range) = range else { continue };
                for line in range.first().get()..=range.last().get() {
                    let (added, removed) = (u64::from(is_added), u64::from(!is_added));
                    if let Some((function, part)) = holder(functions, line) {
                        let sum = sums.entry(function.id.name.as_str()).or_default();
                        *sum = (sum.0.max(part), sum.1 + added, sum.2 + removed);
                    } else {
                        added_outside += added;
                        removed_outside += removed;
                    }
                }
            }
        }
        let mut told = vec![];
        let names: BTreeSet<_> = base
            .iter()
            .chain(head)
            .map(|f| f.id.name.as_str())
            .collect();
        for name in names {
            let find = |side: &[Function]| {
                let found = side.iter().find(|f| f.id.name.as_str() == name);
                found.map(|f| f.lines)
            };
            let (part, added, removed) = sums.get(name).copied().unwrap_or_default();
            let on_one_line = |lines: FunctionLines| lines.signature().is_none();
            let edit = match (find(base), find(head)) {
                (None, _) => "Added",
                (_, None) => "Removed",
                _ if part == 0 => continue,
                _ if part == 1 => "DocOnly",
                (Some(old), Some(new)) if on_one_line(old) || on_one_line(new) => "Body",
                _ if part == 2 => "Body",
                _ => "Signature",
            };
            told.push(format!("{name} {edit} +{added} -{removed}"));
        }
        if change.hunks().is_empty() {
            told.clear();
        }
        told.push(format!("outside +{added_outside} -{removed_outside}"));
        told
    }

    /// Every line of both sides, and one beyond, names the Function that has it if it changed.
    fn asked_line_by_line(
        file: &FileFunctions,
        change: &FileChange,
        old: &[Function],
        new: &[Function],
    ) -> Result<(), TestCaseError> {
        let name = |found: Option<&FunctionChange>| found.map(|change| change.id().name.clone());
        for at in 1..20 {
            let line = LineNumber::new(at).unwrap();
            let is_in = |range: Option<LineRange>| range.is_some_and(|range| range.contains(line));
            let is_removed = change.hunks().iter().any(|hunk| is_in(hunk.old_range()));
            let is_added = change.hunks().iter().any(|hunk| is_in(hunk.new_range()));
            let removed = holder(old, at).filter(|_| is_removed);
            let removed = removed.map(|(function, _)| function.id.name.clone());
            let added = holder(new, at).filter(|_| is_added);
            let added = added.map(|(function, _)| function.id.name.clone());
            prop_assert_eq!(name(file.of_removed_line(line)), removed);
            prop_assert_eq!(name(file.of_added_line(line)), added);
        }
        Ok(())
    }

    #[test]
    fn every_changed_line_counts_once_and_the_layout_takes_the_result() {
        let seen = RefCell::new(BTreeSet::new());
        let config = ProptestConfig {
            failure_persistence: None,
            ..ProptestConfig::default()
        };
        let check = |files: Vec<Sides>| {
            let pull = Pull::of(&files);
            let read = pull.read();
            let paths: Vec<_> = read.iter().map(FileFunctions::path).collect();
            let expected_paths: Vec<_> = pull.diff.files().iter().map(FileChange::path).collect();
            prop_assert_eq!(paths, expected_paths);
            for (file, change) in read.iter().zip(pull.diff.files()) {
                let old = change.base_path().map(|at| pull.base.functions_in(at));
                let (old, new) = (old.unwrap_or(&[]), pull.head.functions_in(change.path()));
                let mut told = tell(file);
                // The expected ones come by name, and the lines outside last.
                let outside = told.pop();
                told.sort();
                told.extend(outside);
                prop_assert_eq!(told, expected(change, old, new));

                let changes = file.changes().iter();
                let added = changes.clone().map(FunctionChange::added);
                let removed = changes.map(FunctionChange::removed);
                let added: LineCount = added.chain([file.added_outside()]).sum();
                let removed: LineCount = removed.chain([file.removed_outside()]).sum();
                prop_assert_eq!((added, removed), (change.added(), change.removed()));
                asked_line_by_line(file, change, old, new)?;
                let edits = file.changes().iter().map(|c| format!("{:?}", c.edit()));
                seen.borrow_mut().extend(edits);
            }
            let scene = pull.scene(&read, &|_| Kind::Code);
            let blocks = scene
                .blocks
                .iter()
                .filter(|b| b.plate == PlateName::Functions);
            let changes: usize = read.iter().map(|file| file.changes().len()).sum();
            prop_assert_eq!(blocks.count(), changes);
            Ok(())
        };
        TestRunner::new(config).run(&pulls(), check).unwrap();
        // If the generator made no such change, the test would say nothing about it.
        let edits = ["Added", "Body", "DocOnly", "Removed", "Signature"];
        assert_eq!(seen.into_inner(), edits.map(str::to_owned).into());
    }
}
