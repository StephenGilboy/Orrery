//! The rows, with no window.

use std::collections::BTreeSet;

use app::look::pictures::Picture;
use app::touched::{Key, Opened, Row, Rows, Thing, others, way_to};
use core_rules::model::{Kind, PackageRoot, QualifiedName};
use core_rules::touched::Touched;
use proptest::prelude::*;
use service::map::BlockId;
use service::open::{OriginKind, Origins};
use service::steps::StepNumber;

use super::made::{EVERY_KIND, PULL_REQUEST_538, from, path, step, touched};

const DESIGN: &str = include_str!("../../../../development/design/pull-request-view.md");

/// The rows of what has no Function that came from another one.
fn rows(touched: &Touched, current: StepNumber, opened: &Opened) -> Rows {
    app::touched::rows(touched, &Origins::default(), current, opened)
}

/// A row as text: two blanks for each step in, `v` if it is open and `>` if it is closed, `*` if
/// something in it changed, then its words. One of the current Step has `|` before it.
fn drawn(touched: &Touched, row: &Row) -> String {
    match row {
        Row::Heading(path) => format!("# {path}"),
        Row::Others { depth, folder } => {
            let (names, more) = others(touched, *folder);
            let names: Vec<_> = names.collect();
            let more = more.as_ref().map(|more| format!(" {more}"));
            let names = names.join(", ") + &more.unwrap_or_default();
            format!("{}Not touched: {names}", "  ".repeat(*depth))
        }
        Row::More {
            depth,
            words,
            is_of_the_step,
        } => {
            let bar = if *is_of_the_step { "|" } else { "" };
            format!("{}{bar}{words}", "  ".repeat(*depth))
        }
        Row::Thing(thing) => drawn_thing(thing),
    }
}

/// Without `..`, so that a new field needs its place here. What `picture` and `elsewhere` are has a
/// test of its own, and here they are there or not as they have to be.
fn drawn_thing(thing: &Thing) -> String {
    let Thing {
        key,
        depth,
        is_open,
        is_of_the_step,
        elsewhere,
        is_touched,
        picture,
        name,
        manifest,
        happened,
        files,
        lines,
        // What a reader hears has it, see there.
        place: _,
    } = thing;
    let is_of_a_file = matches!(key, Key::File(_) | Key::Function(_));
    assert_eq!(picture.is_some(), is_of_a_file, "{thing:?}");
    let is_elsewhere = is_of_a_file && !is_of_the_step;
    assert_eq!(elsewhere.is_some(), is_elsewhere, "{thing:?}");
    let arrow = match is_open {
        None => "",
        Some(true) => "v ",
        Some(false) => "> ",
    };
    let bar = if *is_of_the_step { "|" } else { "" };
    let dot = if *is_touched { "*" } else { "" };
    let mut said = name.clone();
    if let Some(manifest) = manifest {
        said += &format!(" ({manifest})");
    }
    if let Some(happened) = happened {
        let from = happened.from.as_deref().unwrap_or_default();
        said += &format!(" [{}{from}]", happened.words);
    }
    if let Some(files) = files {
        said += &format!(" {files}");
    }
    if let Some(lines) = lines {
        said += &format!(" +{} −{}", lines.added.get(), lines.removed.get());
    }
    format!("{}{bar}{arrow}{dot}{said}", "  ".repeat(*depth))
}

fn all(touched: &Touched, rows: &Rows) -> Vec<String> {
    rows.all.iter().map(|row| drawn(touched, row)).collect()
}

/// The rows in this Step, before you did anything.
fn at_first(touched: &Touched, number: u32) -> Rows {
    rows(touched, step(number), &Opened::default())
}

fn all_at_first(touched: &Touched, number: u32) -> Vec<String> {
    all(touched, &at_first(touched, number))
}

fn told_at_first(touched: &Touched, number: u32) -> Vec<String> {
    told(touched, &at_first(touched, number))
}

/// What a reader hears of each row that has words of its own for one.
fn told(touched: &Touched, rows: &Rows) -> Vec<String> {
    let its = rows.all.iter().filter_map(|row| match row {
        Row::Thing(_) | Row::Others { .. } => Some(row.told(touched)),
        _ => None,
    });
    its.collect()
}

fn package(folder: &str) -> Key {
    Key::Package(BlockId::package(&match folder {
        "(root)" => PackageRoot::Repository,
        folder => PackageRoot::Folder(path(folder)),
    }))
}

fn of_step(folder: &str, number: u32) -> Key {
    let Key::Package(id) = package(folder) else {
        unreachable!()
    };
    Key::Step(id, step(number))
}

fn file(at: &str) -> Key {
    Key::File(BlockId::file(&path(at)))
}

fn function(at: &str, name: &str) -> Key {
    let name = QualifiedName::new(name).unwrap();
    Key::Function(BlockId::function(&path(at), &name))
}

fn is_open(rows: &Rows, key: &Key) -> Option<bool> {
    match &rows.all[rows.place(key)?] {
        Row::Thing(thing) => thing.is_open,
        _ => None,
    }
}

/// All rows of these open, in this Step.
fn all_open(touched: &Touched, number: u32) -> Rows {
    let mut opened = Opened::default();
    loop {
        let rows = rows(touched, step(number), &opened);
        let things = rows.all.iter().filter_map(|row| match row {
            Row::Thing(thing) if thing.is_open == Some(false) => Some(thing.key.clone()),
            _ => None,
        });
        let closed: Vec<_> = things.collect();
        if closed.is_empty() {
            return rows;
        }
        for key in closed {
            opened.set(key, true);
        }
    }
}

mod what_stands_there {
    use super::*;

    #[test]
    fn every_package_is_there_and_the_files_and_functions_of_the_step() {
        assert_eq!(
            all_at_first(&touched(EVERY_KIND), 2),
            [
                "> *tools [changed] 1 file +1 −1",
                "# crates",
                "  |v *core (core-rules) [changed] 3 files +7 −10",
                "    |v *src/a.rs [new] +5 −0",
                "      |*first [new] +4 −0",
                "      |*second [new] +1 −0",
                "    |v *src/b.rs [moved from crates/old/b.rs] +2 −1",
                "      |*told [only the comment] +1 −1",
                "      |*gone [removed] +0 −2",
                "      |*called [changed] +1 −1",
                "    > *Tests, in step 4: 1 file +0 −9",
                "  > *fresh [new] 1 file +3 −0",
                "  *old [removed, 1 file moved out]",
                "  Not touched: git, index",
                "> *(root) [changed] 2 files +8 −1",
            ]
        );
    }

    #[test]
    fn the_files_of_the_step_stand_in_its_place_among_the_others() {
        let its = &all_at_first(&touched(EVERY_KIND), 4)[2..5];
        assert_eq!(
            its,
            [
                "  |v *core (core-rules) [changed] 3 files +7 −10",
                "    > *Code, in step 2: 2 files +7 −1",
                "    |*tests/c.rs [removed] +0 −9",
            ]
        );
        let its = &all_at_first(&touched(EVERY_KIND), 5)[6..];
        assert_eq!(
            its,
            [
                "|v *(root) [changed] 2 files +8 −1",
                "  |*README.md [changed] +7 −1",
                "  |*docs/a.md [changed] +1 −0",
            ]
        );
    }

    #[test]
    fn a_reader_hears_all_that_a_row_says() {
        assert_eq!(
            told_at_first(&touched(EVERY_KIND), 2),
            [
                "package tools, changed, 1 file, +1 −1, in step 1",
                "package core, core-rules, changed, 3 files, +7 −10, in this step",
                "file src/a.rs, new, +5 −0, in this step",
                "function first, new, +4 −0, in this step",
                "function second, new, +1 −0, in this step",
                "file src/b.rs, moved from crates/old/b.rs, +2 −1, in this step",
                "function told, only the comment, +1 −1, in this step",
                "function gone, removed, +0 −2, in this step",
                "function called, changed, +1 −1, in this step",
                "Tests, in step 4: 1 file, +0 −9",
                "package fresh, new, 1 file, +3 −0, in step 3",
                "package old, removed, 1 file moved out",
                "Not touched: git, index",
                "package (root), changed, 2 files, +8 −1, in step 5",
            ]
        );
        assert_eq!(
            told_at_first(&touched(EVERY_KIND), 1)[2],
            "package core, core-rules, changed, 3 files, +7 −10, in steps 2 and 4"
        );
    }

    /// Nothing else of the list is another.
    #[test]
    fn a_new_function_has_where_it_came_from() {
        let touched = touched(EVERY_KIND);
        let without = at_first(&touched, 2);
        for (kind, words) in [
            (OriginKind::Moved, "moved from was_there"),
            (OriginKind::Copied, "most of its code is from was_there"),
        ] {
            let origins = from("crates/core/src/a.rs", "first", "was_there", kind);
            let its = app::touched::rows(&touched, &origins, step(2), &Opened::default());
            let mut expected = told(&touched, &without);
            assert_eq!(expected[3], "function first, new, +4 −0, in this step");
            expected[3] = format!("function first, {words}, +4 −0, in this step");
            assert_eq!(told(&touched, &its), expected);
            assert!(DESIGN.contains(&format!("`{}`", words.replace("was_there", "publishPage"))));
        }
    }

    #[test]
    fn one_of_another_step_has_where_it_came_from_too() {
        let mut opened = Opened::default();
        for key in [of_step("crates/core", 2), file("crates/core/src/a.rs")] {
            opened.set(key, true);
        }
        let touched = touched(EVERY_KIND);
        let origins = from(
            "crates/core/src/a.rs",
            "first",
            "was_there",
            OriginKind::Moved,
        );
        let its = app::touched::rows(&touched, &origins, step(4), &opened);
        let words = "function first, moved from was_there, +4 −0, in step 2";
        assert_eq!(told(&touched, &its)[4], words);
    }

    /// From its second Step, with all that the first has of it open.
    #[test]
    fn a_reader_hears_which_step_has_a_row_that_the_current_one_has_not() {
        let mut opened = Opened::default();
        let of_step_2 = of_step("crates/core", 2);
        for key in [of_step_2, file("crates/core/src/a.rs")] {
            opened.set(key, true);
        }
        let touched = touched(EVERY_KIND);
        assert_eq!(
            told(&touched, &rows(&touched, step(4), &opened))[1..7],
            [
                "package core, core-rules, changed, 3 files, +7 −10, in this step",
                "Code, in step 2: 2 files, +7 −1",
                "file src/a.rs, new, +5 −0, in step 2",
                "function first, new, +4 −0, in step 2",
                "function second, new, +1 −0, in step 2",
                "file src/b.rs, moved from crates/old/b.rs, +2 −1, in step 2",
            ]
        );
    }

    #[test]
    fn what_other_steps_have_is_told_by_its_kind_and_all_their_numbers() {
        let text = "package both a a\nfile 1 code added 1 0 a/x.rs\nfile 2 tests added 1 0 a/t.rs\n\
            file 3 paper added 1 0 a/x.md\nfile 3 paper added 1 0 a/y.md\n\
            package both (root) (root)\nfile 4 paper added 1 0 z.md\n";
        let mut opened = Opened::default();
        opened.set(package("a"), true);
        let touched = touched(text);
        assert_eq!(
            told(&touched, &rows(&touched, step(4), &opened))[..4],
            [
                "package a, changed, 4 files, +4 −0, in steps 1, 2 and 3",
                "Code, in step 1: 1 file, +1 −0",
                "Tests, in step 2: 1 file, +1 −0",
                "Documents, in step 3: 2 files, +2 −0",
            ]
        );
    }

    #[test]
    fn a_function_says_what_happened_to_it() {
        let text = "package both (root) (root)\nfile 1 code modified 1 0 a.rs\n".to_owned();
        for (edit, words) in [
            ("Added", "new"),
            ("Removed", "removed"),
            ("Signature", "changed"),
            ("Body", "changed"),
            ("DocOnly", "only the comment"),
        ] {
            let (added, removed) = if edit == "Removed" { (0, 1) } else { (1, 0) };
            let text = format!("{text}function {edit} {added} {removed} its\n");
            let rows = all_at_first(&touched(&text), 1);
            assert_eq!(rows[2], format!("    |*its [{words}] +{added} −{removed}"));
        }
    }

    /// Of each row that a Step has or another: its picture and the Step to go to for it.
    #[test]
    fn a_file_and_a_function_have_their_picture_and_the_step_to_go_to() {
        let touched = touched(EVERY_KIND);
        let mut opened = Opened::default();
        for its in ["crates/core", "(root)"] {
            opened.set(package(its), true);
        }
        opened.set(of_step("(root)", 5), true);
        opened.set(of_step("crates/core", 4), true);
        let rows = rows(&touched, step(2), &opened);
        let its = |key: &Key| match &rows.all[rows.place(key).unwrap()] {
            Row::Thing(thing) => (thing.picture, thing.elsewhere.map(|step| step.get())),
            other => panic!("{other:?}"),
        };
        let page = |kind, is_gone| Some(Picture::Page { kind, is_gone });
        let block = |is_gone| Some(Picture::Block { is_gone });
        let code = "crates/core/src/b.rs";
        for (key, expected) in [
            (package("crates/core"), (None, None)),
            (package("tools"), (None, None)),
            (of_step("crates/core", 4), (None, None)),
            (file(code), (page(Kind::Code, false), None)),
            (function(code, "called"), (block(false), None)),
            (function(code, "gone"), (block(true), None)),
            (
                file("crates/core/tests/c.rs"),
                (page(Kind::Tests, true), Some(4)),
            ),
            (file("docs/a.md"), (page(Kind::PaperTrail, false), Some(5))),
        ] {
            assert_eq!(its(&key), expected, "{key:?}");
        }
        let rows = at_first(&touched, 3);
        assert!(rows.place(&function(code, "gone")).is_none());
        let mut opened = Opened::default();
        for key in [
            package("crates/core"),
            of_step("crates/core", 2),
            file(code),
        ] {
            opened.set(key, true);
        }
        let rows = super::rows(&touched, step(3), &opened);
        let gone = &rows.all[rows.place(&function(code, "gone")).unwrap()];
        assert!(matches!(gone, Row::Thing(thing) if thing.elsewhere == Some(step(2))));
    }

    /// A Package can also be new or changed and have lost Files, and `(root)` have nothing else
    /// (FU-0175).
    #[test]
    fn files_that_left_a_package_are_said_after_what_happened_to_it() {
        let text = "package both a a\nfile 1 code added 1 0 a/x.rs\nout b/one.rs\nout b/two.rs\n\
            package head b b\nfile 2 code added 2 0 b/one.rs\nout c.rs\n\
            package both (root) (root)\nout b/two.rs\n";
        assert_eq!(
            all_at_first(&touched(text), 3),
            [
                "> *a [changed, 2 files moved out] 1 file +1 −0",
                "> *b [new, 1 file moved out] 1 file +2 −0",
                "*(root) [changed, 1 file moved out]",
            ]
        );
    }

    #[test]
    fn a_root_in_which_nothing_changed_is_named_as_not_touched() {
        let text = "package both a a\nfile 1 code added 1 0 a/x.rs\npackage both (root) (root)\n";
        let touched = touched(text);
        assert_eq!(all_at_first(&touched, 1)[2..], ["(root) [not touched]"]);
        assert_eq!(told_at_first(&touched, 1)[2], "package (root), not touched");
    }

    #[test]
    fn a_repository_without_a_workspace_is_the_root_alone() {
        let text = "package both (root) (root)\nfile 1 code modified 1 2 a.rs\n";
        assert_eq!(
            all_at_first(&touched(text), 1),
            [
                "|v *(root) [changed] 1 file +1 −2",
                "  |*a.rs [changed] +1 −2"
            ]
        );
    }

    /// The numbers of D-181. The two lines of what wasn't touched take two rows each in the window,
    /// so that Step 7 has 34 there.
    #[test]
    fn the_rows_of_the_steps_of_538_are_as_many_as_decided() {
        let touched = touched(PULL_REQUEST_538);
        for (number, count, others) in [(1, 19, 0), (4, 34, 0), (7, 32, 2)] {
            let rows = at_first(&touched, number);
            let its = &rows.all[rows.of_the_step().unwrap()];
            assert_eq!(its.len(), count, "{number}");
            let is_line = |row: &&Row| matches!(row, Row::Others { .. });
            assert_eq!(its.iter().filter(is_line).count(), others);
        }
    }
}

mod what_is_open {
    use super::*;

    const MAP: &str = "crates/core/src/a.rs";

    #[test]
    fn what_you_opened_or_closed_stays_but_for_the_rows_of_the_step_that_comes() {
        let touched = touched(EVERY_KIND);
        let mut opened = Opened::default();
        opened.set(package("(root)"), true);
        opened.set(of_step("(root)", 5), true);
        opened.set(file(MAP), false);
        let go = |opened: &mut Opened, number| {
            opened.come_to(&touched, step(number));
            rows(&touched, step(number), opened)
        };
        // To another Step of the same Package.
        let there = go(&mut opened, 4);
        let open = |rows: &Rows, keys: [Key; 4]| keys.map(|key| is_open(rows, &key));
        let keys = || {
            [
                package("crates/core"),
                of_step("crates/core", 2),
                package("(root)"),
                of_step("(root)", 5),
            ]
        };
        let [yes, no] = [Some(true), Some(false)];
        assert_eq!(open(&there, keys()), [yes, no, yes, yes]);
        // To one that the Package isn't in: only the last Step had opened it.
        let there = go(&mut opened, 3);
        assert_eq!(open(&there, keys()), [no, None, yes, yes]);
        // What you closed is open again when its Step comes back, and not before.
        opened.set(package("crates/core"), true);
        opened.set(of_step("crates/core", 2), true);
        let there = rows(&touched, step(3), &opened);
        assert_eq!(is_open(&there, &file(MAP)), no);
        let there = go(&mut opened, 2);
        assert_eq!(is_open(&there, &file(MAP)), yes);
        assert_eq!(is_open(&there, &of_step("crates/core", 2)), None);
        // You had opened it, but its Step has come since: when that goes it is closed.
        let there = go(&mut opened, 5);
        assert_eq!(open(&there, keys()), [no, None, yes, None]);
        // And so is the row of what the Step has, which you had opened too.
        opened.set(package("crates/core"), true);
        let there = rows(&touched, step(5), &opened);
        assert_eq!(is_open(&there, &of_step("crates/core", 2)), no);
    }

    #[test]
    fn a_row_of_the_step_that_you_close_is_closed_until_the_step_comes_again() {
        let touched = touched(EVERY_KIND);
        let mut opened = Opened::default();
        opened.set(package("crates/core"), false);
        let there = rows(&touched, step(2), &opened);
        assert_eq!(is_open(&there, &package("crates/core")), Some(false));
        assert_eq!(there.place(&file(MAP)), None);
        opened.forget(&[package("crates/core")]);
        let there = rows(&touched, step(2), &opened);
        assert_eq!(is_open(&there, &file(MAP)), Some(true));
    }

    #[test]
    fn every_package_of_the_step_that_comes_is_open() {
        let packages = ["a", "b", "c"];
        let text: String = packages
            .iter()
            .map(|name| format!("package both {name} {name}\nfile 1 code added 1 0 {name}/x.rs\n"))
            .collect();
        let touched =
            touched(&(text + "package both (root) (root)\nfile 2 paper added 1 0 y.md\n"));
        let mut opened = Opened::default();
        for name in packages {
            opened.set(package(name), false);
        }
        opened.come_to(&touched, step(1));
        let rows = rows(&touched, step(1), &opened);
        for name in packages {
            assert_eq!(is_open(&rows, &package(name)), Some(true), "{name}");
        }
    }

    #[test]
    fn the_way_to_a_row_names_all_that_is_around_it() {
        let touched = touched(EVERY_KIND);
        let way = |number, key: &Key| way_to(&touched, step(number), key);
        let (first, core) = (function(MAP, "first"), package("crates/core"));
        assert_eq!(way(2, &first), [first.clone(), file(MAP), core.clone()]);
        let of_step_2 = of_step("crates/core", 2);
        assert_eq!(
            way(1, &first),
            [first.clone(), file(MAP), of_step_2.clone(), core.clone()]
        );
        assert_eq!(way(1, &file(MAP)), way(1, &first)[1..]);
        assert_eq!(way(1, &of_step_2), [of_step_2.clone(), core.clone()]);
        // It has no row while that is the Step.
        assert_eq!(way(2, &of_step_2), std::slice::from_ref(&core));
        assert_eq!(way(2, &core), std::slice::from_ref(&core));
        assert_eq!(way(2, &package("(root)")), [package("(root)")]);
        // Of the second File of a Step, and of the second Step of a Package.
        let gone = function("crates/core/src/b.rs", "gone");
        let of_b = [gone.clone(), file("crates/core/src/b.rs"), core.clone()];
        assert_eq!(way(2, &gone), of_b);
        let [tests, of_step_4] = [file("crates/core/tests/c.rs"), of_step("crates/core", 4)];
        assert_eq!(way(2, &tests), [tests.clone(), of_step_4, core.clone()]);
        assert_eq!(way(2, &function(MAP, "third")), []);
        assert_eq!(way(2, &file("crates/core/src/z.rs")), []);
        // The first of them that has a row.
        let rows = at_first(&touched, 1);
        assert_eq!(rows.first_of(&way(1, &first)), Some(&core));
        let rows = at_first(&touched, 2);
        assert_eq!(rows.first_of(&way(2, &first)), Some(&first));
        assert_eq!(rows.first_of(&[]), None);
    }

    /// From every Step to every row, by what is on the screen: above each stands what it is in, one
    /// step further out.
    #[test]
    fn the_way_to_each_row_is_what_it_stands_below() {
        let touched = touched(EVERY_KIND);
        let mut seen = 0;
        for number in 1..=5 {
            let rows = all_open(&touched, number);
            let mut around: Vec<(usize, Key)> = vec![];
            for row in &rows.all {
                let Row::Thing(thing) = row else {
                    around.clear();
                    continue;
                };
                around.retain(|(depth, _)| *depth < thing.depth);
                around.push((thing.depth, thing.key.clone()));
                let way: Vec<_> = around.iter().rev().map(|(_, key)| key.clone()).collect();
                assert_eq!(way_to(&touched, step(number), &thing.key), way);
                seen += 1;
            }
        }
        // Five times 5 Packages, 7 Files and 5 Functions, and the closed rows of the 5 Steps, each
        // from the 4 others.
        assert_eq!(seen, 5 * 17 + 5 * 4);
    }

    fn keys() -> Vec<Key> {
        let mut keys = vec![];
        for number in 1..=5 {
            let mut opened = Opened::default();
            let touched = touched(EVERY_KIND);
            for folder in ["tools", "crates/core", "crates/fresh", "(root)"] {
                opened.set(package(folder), true);
                for its in 1..=5 {
                    opened.set(of_step(folder, its), true);
                }
            }
            let rows = rows(&touched, step(number), &opened);
            keys.extend(rows.all.iter().filter_map(Row::key).cloned());
        }
        keys.sort();
        keys.dedup();
        keys
    }

    /// The rows of the Step that comes, as acceptance 3 has them: the Packages that it is in, its row
    /// in each while it is another Step, and its Files.
    fn of_the_step_that_comes(touched: &Touched, number: u32) -> BTreeSet<Key> {
        let packages = touched.folders.iter().flat_map(|folder| &folder.touched);
        let mut its = BTreeSet::new();
        for package in packages.chain([&touched.root]) {
            let id = BlockId::package(&package.name.root);
            for files in package.steps.iter().filter(|it| it.step == step(number)) {
                its.insert(Key::Package(id.clone()));
                its.insert(Key::Step(id.clone(), step(number)));
                its.extend(files.files.iter().map(|file| Key::File(file.id.clone())));
            }
        }
        its
    }

    proptest! {
        /// Each row is open as you left it, whether you left it so once or many times, until its
        /// Step comes. One that you left as it was is open if it is of the current Step.
        #[test]
        fn each_row_is_as_you_left_it_until_its_step_comes(
            acts in prop::collection::vec((0_usize..32, any::<bool>(), 1_u32..=5), 0..60)
        ) {
            let touched = touched(EVERY_KIND);
            let keys = keys();
            let mut opened = Opened::default();
            let mut yours = std::collections::BTreeMap::new();
            let mut now = 1;
            for (at, is_open, number) in acts {
                if let Some(key) = keys.get(at) {
                    opened.set(key.clone(), is_open);
                    yours.insert(key.clone(), is_open);
                } else {
                    now = number;
                    opened.come_to(&touched, step(now));
                    let forgotten = of_the_step_that_comes(&touched, now);
                    yours.retain(|key, _| !forgotten.contains(key));
                }
                let its = of_the_step_that_comes(&touched, now);
                for row in &rows(&touched, step(now), &opened).all {
                    if let Row::Thing(thing) = row && let Some(is_open) = &thing.is_open {
                        let key = &thing.key;
                        let expected = yours.get(key).copied().unwrap_or(its.contains(key));
                        prop_assert_eq!(*is_open, expected, "{:?} in step {}", key, now);
                    }
                }
            }
        }

        /// Whatever you open and close, and wherever the Marker goes.
        #[test]
        fn a_step_that_comes_is_open_and_what_you_never_touched_is_closed_elsewhere(
            acts in prop::collection::vec((0_usize..200, any::<bool>(), 1_u32..=5), 0..30)
        ) {
            let touched = touched(EVERY_KIND);
            let keys = keys();
            let mut opened = Opened::default();
            let mut yours = BTreeSet::new();
            for (at, is_open, number) in acts {
                // Half of them move the Marker.
                if let Some(key) = keys.get(at) {
                    opened.set(key.clone(), is_open);
                    yours.insert(key.clone());
                    continue;
                }
                opened.come_to(&touched, step(number));
                let rows = rows(&touched, step(number), &opened);
                let packages = touched.folders.iter().flat_map(|folder| &folder.touched);
                for package in packages.chain([&touched.root]) {
                    for file in package.steps.iter().filter(|it| it.step == step(number)).flat_map(|it| &it.files) {
                        prop_assert!(rows.place(&Key::File(file.id.clone())).is_some());
                        for function in &file.functions {
                            prop_assert!(rows.place(&Key::Function(function.id.clone())).is_some());
                        }
                    }
                }
                for row in &rows.all {
                    if let Row::Thing(thing) = row
                        && !thing.is_of_the_step && !yours.contains(&thing.key)
                    {
                        prop_assert_ne!(thing.is_open, Some(true));
                    }
                }
            }
        }
    }
}

mod limits {
    use super::*;

    /// A File of code in this Step with so many Functions.
    fn functions(number: u32, name: &str, count: usize) -> String {
        let mut text = format!("file {number} code added {count} 0 {name}\n");
        for at in 0..count {
            text += &format!("function Added 1 0 f{at}\n");
        }
        text
    }

    /// The root with so many Files of documents in Step 2.
    fn documents(count: usize) -> String {
        let files = (0..count).map(|at| format!("file 2 paper added 1 0 d/{at:05}.md\n"));
        files.collect()
    }

    const ROOT: &str = "package both (root) (root)\n";

    #[test]
    fn of_501_functions_of_a_file_the_last_is_counted_in_words() {
        for (count, last) in [
            (500, "    |*f499 [new] +1 −0"),
            (501, "    |1 more function"),
            (640, "    |140 more functions"),
            (1_734, "    |1,234 more functions"),
        ] {
            let text = format!("{ROOT}{}", functions(1, "a.rs", count));
            let rows = all_at_first(&touched(&text), 1);
            assert_eq!(rows.len(), 2 + count.min(501));
            assert_eq!(rows.last().unwrap(), last);
        }
    }

    #[test]
    fn a_file_that_you_close_has_no_count_below_it() {
        let text = format!("{ROOT}{}", functions(1, "a.rs", 501));
        let mut opened = Opened::default();
        opened.set(file("a.rs"), false);
        let touched = touched(&text);
        assert_eq!(
            all(&touched, &rows(&touched, step(1), &opened)),
            [
                "|v *(root) [changed] 1 file +501 −0",
                "  |> *a.rs [new] +501 −0"
            ]
        );
    }

    #[test]
    fn of_2001_rows_the_last_is_counted_in_words() {
        // The root, the row of its Step and the Files, though none of them is open.
        let rows = all_at_first(&touched(&format!("{ROOT}{}", documents(1_998))), 1);
        assert_eq!(rows, ["> *(root) [changed] 1998 files +1998 −0"]);
        let touched_2001 = touched(&format!("{ROOT}{}", documents(1_999)));
        let rows = all_at_first(&touched_2001, 1);
        assert_eq!(rows[1..], ["1 more is not shown"]);
        let mut opened = Opened::default();
        opened.set(package("(root)"), true);
        opened.set(of_step("(root)", 2), true);
        let rows = super::rows(&touched_2001, step(1), &opened);
        assert_eq!(rows.all.len(), 2_001);
        assert_eq!(
            all(&touched_2001, &rows)[1_999],
            "    *d/01997.md [new] +1 −0"
        );
        // As the Step's own they have one row less around them.
        let rows = at_first(&touched_2001, 2);
        assert_eq!(
            (
                rows.all.len(),
                all(&touched_2001, &rows).pop().unwrap().trim_start()
            ),
            (2_000, "|*d/01998.md [new] +1 −0")
        );
        let rows = all_at_first(&touched(&format!("{ROOT}{}", documents(3_199))), 1);
        assert_eq!(rows[1..], ["1,201 more are not shown"]);
    }

    /// The Step's stand below thousands of others, with the heading of their folder.
    #[test]
    fn the_rows_of_the_step_are_the_last_to_be_left_out() {
        let mut text = String::new();
        for at in 0..3_000 {
            text += &format!("package both a/{at:04} {at:04}\nout x\n");
        }
        text +=
            "package both z/last last\nfile 1 code modified 1 0 z/last/a.rs\nfunction Body 1 0 f\n";
        text += ROOT;
        let rows = all_at_first(&touched(&text), 1);
        assert_eq!(rows.len(), 2_001);
        assert_eq!(
            rows[1_995..],
            [
                "  *1994 [changed, 1 file moved out]",
                "# z",
                "  |v *last [changed] 1 file +1 −0",
                "    |v *a.rs [changed] +1 −0",
                "      |*f [changed] +1 −0",
                // The root is one of them.
                "1,006 more are not shown",
            ]
        );
        // What counts the rest of the Step's Functions is one of its own rows, and stays as they do.
        let text = "package both a a\n".to_owned()
            + &(0..1_998)
                .map(|at| format!("file 2 code added 1 0 a/{at:04}\n"))
                .collect::<String>()
            + ROOT
            + &functions(1, "b.rs", 501);
        let rows = all_at_first(&touched(&text), 1);
        let end = &rows[rows.len() - 2..];
        assert_eq!(end, ["    |1 more function", "503 more are not shown"]);
        // With more than 2,000 of its own it has the first of them, and the others have none, also
        // not the line of what wasn't touched.
        let mut text =
            "package both a a\nfile 2 code added 1 0 a/a.rs\nother b/c c\n".to_owned() + ROOT;
        for at in 0..5 {
            text += &functions(1, &format!("{at}.rs"), 499);
        }
        let rows = all_at_first(&touched(&text), 1);
        assert_eq!(rows.len(), 2_001);
        assert_eq!(rows[0], "|v *(root) [changed] 5 files +2495 −0");
        assert_eq!(rows[1_999], "    |*f497 [new] +1 −0");
        assert_eq!(rows[2_000], "506 more are not shown");
    }

    /// It counts for the Step, which else would end above it.
    #[test]
    fn what_counts_the_functions_that_are_left_out_is_of_their_step() {
        let text = ROOT.to_owned() + &functions(1, "a.rs", 501);
        let its = at_first(&touched(&text), 1);
        assert_eq!(its.of_the_step(), Some(0..503));
        // In another Step it is of none.
        let mut opened = Opened::default();
        for key in [package("(root)"), of_step("(root)", 1), file("a.rs")] {
            opened.set(key, true);
        }
        let touched = touched(&text);
        let its = rows(&touched, step(2), &opened);
        assert_eq!(all(&touched, &its)[503], "      1 more function");
        assert_eq!(its.of_the_step(), None);
    }

    #[test]
    fn the_heading_of_a_folder_is_not_there_without_anything_below_it() {
        let ends = |count: usize, folder: &str| {
            let mut text = String::new();
            for at in 0..count {
                text += &format!("package both {at:04} {at:04}\nout x\n");
            }
            let rows = all_at_first(&touched(&(text + folder + ROOT)), 1);
            rows[count..].to_vec()
        };
        let package = "package both z/a a\nout x\n";
        assert_eq!(
            ends(1_998, package),
            [
                "# z",
                "  *a [changed, 1 file moved out]",
                "1 more is not shown"
            ]
        );
        assert_eq!(ends(1_999, package), ["3 more are not shown"]);
        // What stands there can be the line of what wasn't touched.
        let other = "other z/a a\n";
        assert_eq!(
            ends(1_998, other),
            ["# z", "  Not touched: a", "1 more is not shown"]
        );
        assert_eq!(ends(1_999, other), ["3 more are not shown"]);
    }

    /// One more row for a Step elsewhere, in the last Package of its folder.
    fn every_kind_and_one_below() -> String {
        let below = "package both crates/zed zed\nfile 1 code modified 1 0 crates/zed/a.rs\nother";
        EVERY_KIND.replacen("other", below, 1)
    }

    /// For each Step, and with room for none of the other rows up to all of them. What comes first
    /// is told here by what is on the screen, and not by how the rows are made.
    #[test]
    fn the_rows_of_the_step_and_their_heading_come_before_each_other_row() {
        let its = |touched: &Touched, row: &Row| match row {
            Row::Thing(thing) => format!("{:?}", thing.key),
            other => drawn(touched, other),
        };
        let text = every_kind_and_one_below();
        let below = touched(&text);
        for number in 1..=5 {
            let whole = all_open(&below, number).all;
            let is_first = |at: usize| match &whole[at] {
                Row::Thing(thing) => thing.is_of_the_step,
                // The heading of a folder that has one of the Step's.
                Row::Heading(_) => whole[at + 1..]
                    .iter()
                    .take_while(|row| matches!(row, Row::Thing(thing) if thing.depth > 0))
                    .any(|row| matches!(row, Row::Thing(thing) if thing.is_of_the_step)),
                _ => false,
            };
            let firsts = (0..whole.len()).filter(|at| is_first(*at)).count();
            for for_others in 0..=whole.len() - firsts {
                // Above them stands what takes all the other room.
                let above = 2_000 - firsts - for_others;
                let above = (0..above).map(|at| format!("package both {at:04} {at:04}\nout x\n"));
                let above: Vec<_> = above.collect();
                let touched = touched(&(above.concat() + &text));
                let rows = all_open(&touched, number).all;

                let mut left = for_others;
                let mut expected = vec![];
                for (at, row) in whole.iter().enumerate() {
                    if is_first(at) {
                        expected.push(its(&below, row));
                    } else if left == 1 && matches!(row, Row::Heading(_)) {
                        // There would be nothing below it.
                        left = 0;
                    } else if left > 0 {
                        left -= 1;
                        expected.push(its(&below, row));
                    }
                }
                let missing = whole.len() - expected.len();
                if missing > 0 {
                    let are = if missing == 1 { "is" } else { "are" };
                    expected.push(format!("{missing} more {are} not shown"));
                }
                let there = rows[above.len()..].iter().map(|row| its(&touched, row));
                let there: Vec<_> = there.collect();
                assert_eq!(there, expected, "step {number}, room for {for_others}");
            }
        }
    }

    #[test]
    fn a_row_of_which_nothing_has_room_does_not_open() {
        let files = (0..1_998).map(|at| format!("file 1 code added 1 0 {at:04}\n"));
        let text = "package both a a\nfile 2 code added 1 0 a/a.rs\n".to_owned()
            + ROOT
            + &files.collect::<String>();
        let rows = all_at_first(&touched(&text), 1);
        assert_eq!(rows.len(), 2_001);
        assert_eq!(rows[0], "*a [changed] 1 file +1 −0");
        assert_eq!(rows[2_000], "2 more are not shown");
    }

    #[test]
    fn of_51_packages_of_a_folder_that_were_not_touched_the_last_is_counted() {
        for (count, end) in [
            (50, "p48, p49"),
            (51, "p48, p49 and 1 more"),
            (62, "p49 and 12 more"),
            (1_250, "p49 and 1,200 more"),
        ] {
            let others = (0..count).map(|at| format!("other a/p{at} p{at}\n"));
            let text = others.collect::<String>() + ROOT + "file 1 code modified 1 0 a.rs\n";
            let touched = touched(&text);
            let rows = all_at_first(&touched, 1);
            assert_eq!(rows[0], "# a");
            // A reader hears the same.
            assert_eq!(told_at_first(&touched, 1)[0], rows[1].trim_start());
            assert!(
                rows[1].starts_with("  Not touched: p0, p1, "),
                "{}",
                rows[1]
            );
            assert!(rows[1].ends_with(end), "{}", rows[1]);
        }
    }

    proptest! {
        /// Whatever there is, none is there without the one that it stands in, and what is there
        /// and what is said to be missing add up.
        #[test]
        fn what_is_there_and_what_is_missing_add_up(
            files in prop::collection::vec((1_u32..4, 0_usize..520), 1..12),
            number in 1_u32..4,
        ) {
            let mut files = files;
            files.sort();
            let mut text = ROOT.to_owned();
            for (at, (step, count)) in files.iter().enumerate() {
                text += &functions(*step, &format!("{at}.rs"), *count);
            }
            let touched = touched(&text);
            let mut opened = Opened::default();
            opened.set(package("(root)"), true);
            for its in 1..4 {
                opened.set(of_step("(root)", its), true);
            }
            for at in 0..files.len() {
                opened.set(file(&format!("{at}.rs")), true);
            }
            let rows = all(&touched, &super::rows(&touched, step(number), &opened));
            let steps: BTreeSet<_> = files.iter().map(|(step, _)| *step).filter(|it| *it != number).collect();
            let its = files.iter().map(|(_, count)| 1 + (*count).min(501));
            let there = 1 + steps.len() + its.sum::<usize>();
            let missing = there.saturating_sub(2_000);
            prop_assert_eq!(rows.len(), there - missing + usize::from(missing > 0));
            if missing > 0 {
                let said = rows.last().unwrap().replace(',', "");
                prop_assert!(said.starts_with(&format!("{missing} more ")), "{}", said);
            }
            let deep = |row: &String| (row.len() - row.trim_start().len()) / 2;
            for pair in rows.windows(2) {
                prop_assert!(deep(&pair[1]) <= deep(&pair[0]) + 1);
            }
        }
    }
}

mod security {
    use super::*;

    /// The Repository gives each its name. The path of one can hold what no path in these tests'
    /// text can, so it is put in afterwards.
    #[test]
    fn a_name_with_a_comma_a_line_break_or_marks_is_one_name() {
        let text = "package both a a\nfile 1 code modified 1 0 a/x.rs\nother b b\n\
            package both (root) (root)\n";
        for (name, heard) in [
            ("core, git", "core[U+002C] git"),
            ("core\nNot touched: git", "core[U+000A]Not touched: git"),
            ("core\u{202E}tig", "core[U+202E]tig"),
            ("core\u{2028}git", "core[U+2028]git"),
        ] {
            let mut touched = touched(text);
            let folder = &mut touched.folders[0];
            name.clone_into(&mut folder.touched[0].name.folder);
            folder.touched[0].name.manifest = Some(name.to_owned());
            name.clone_into(&mut folder.others[0].folder);
            let words = format!("package {heard}, {heard}, changed, 1 file, +1 −0, in this step");
            let told = told_at_first(&touched, 1);
            assert_eq!(told[0], words);
            assert_eq!(told[2], format!("Not touched: {heard}"));
            let shown = &all_at_first(&touched, 1)[2];
            assert_eq!(*shown, format!("Not touched: {name}"));
        }
    }

    #[test]
    fn an_old_name_with_marks_or_10_001_letters_is_heard_as_any_name_is() {
        let touched = touched(EVERY_KIND);
        for (old, heard) in [
            ("a\u{202E}b, new", "a[U+202E]b[U+002C] new".to_owned()),
            (&"x".repeat(10_001), format!("{}…", "x".repeat(10_000))),
        ] {
            let origins = from("crates/core/src/a.rs", "first", old, OriginKind::Moved);
            let its = app::touched::rows(&touched, &origins, step(2), &Opened::default());
            let words = format!("function first, moved from {heard}, +4 −0, in this step");
            assert_eq!(told(&touched, &its)[3], words);
        }
    }

    /// They are one text for a reader, which ends after 10,000 letters with the name it is in.
    #[test]
    fn a_reader_hears_that_a_line_of_names_goes_on() {
        let heard = |count: usize| {
            let names = (0..count).map(|at| format!("other a/{at:0>1000} p{at}\n"));
            let text = names.collect::<String>() + "package both (root) (root)\n";
            let its = told_at_first(&touched(&text), 1).swap_remove(0);
            (its.chars().count(), its.ends_with('…'))
        };
        // `Not touched: `, the names and what is between them.
        assert_eq!(heard(9), (13 + 9 * 1_002 - 2, false));
        assert_eq!(heard(10), (13 + 10 * 1_002 - 2, false));
        for count in [11, 12, 50] {
            assert_eq!(heard(count), (13 + 10 * 1_002 - 2 + 1, true), "{count}");
        }
    }

    #[test]
    fn a_reader_hears_the_number_of_a_mark_in_a_heading() {
        let text = "package both a\u{202E}b/c c\nfile 1 code modified 1 0 a\u{202E}b/c/x.rs\n\
            package both (root) (root)\n";
        let touched = touched(text);
        let rows = at_first(&touched, 1);
        assert_eq!(rows.all[0], Row::Heading("a\u{202E}b".to_owned()));
        assert_eq!(rows.all[0].told(&touched), "a[U+202E]b");
    }

    #[test]
    fn a_function_and_a_folder_named_like_our_words_stand_as_names() {
        let text = "package both (root) (root)\nfile 1 code from:a,_b.rs 1 0 c,_new.rs\n\
            function Added 1 0 140 more functions, new\n";
        let touched = touched(text);
        let rows = at_first(&touched, 1);
        assert_eq!(
            told(&touched, &rows)[1..],
            [
                "file c[U+002C]_new.rs, moved from a[U+002C]_b.rs, +1 −0, in this step",
                "function 140 more functions[U+002C] new, new, +1 −0, in this step",
            ]
        );
        assert!(matches!(&rows.all[2], Row::Thing(_)));
    }
}
