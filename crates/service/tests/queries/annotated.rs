//! The diff by change with the lines of Annotations (D-159).

use core_rules::walk::Lines;
use service::api::LineRange;
use service::api::queries::LinesPlace;

use super::*;

const LINE: u64 = size_of::<DiffLine>() as u64;

fn at(side: Side, path: &str, first: u32, last: u32) -> Lines {
    Lines {
        side,
        path: RepoPath::new(path).unwrap(),
        range: LineRange::new(first, last).unwrap(),
    }
}

fn head(path: &str, first: u32, last: u32) -> Lines {
    at(Side::Head, path, first, last)
}

/// A File with a line of its own for each number up to this, in which line 5 becomes another. Line
/// 20 has this text.
fn numbered(path: &str, count: usize, long: &str) -> [FixtureFile; 2] {
    let text = |fifth: &str| {
        let lines = (1..=count).map(|number| match number {
            5 => format!("{fifth}\n"),
            20 => format!("{long}\n"),
            _ => format!("l{number}\n"),
        });
        lines.collect::<String>()
    };
    [text("old"), text("new")].map(|text| FixtureFile::file(path, &text))
}

/// The same, in which line 5 becomes two, so that a line has another number on each side.
fn longer(path: &str) -> [FixtureFile; 2] {
    let [base, _] = numbered(path, 30, "far");
    let lines = (1..=30).map(|number| match number {
        5 => "new\nnewer\n".to_owned(),
        20 => "far\n".to_owned(),
        _ => format!("l{number}\n"),
    });
    [base, FixtureFile::file(path, lines.collect::<String>())]
}

/// A Pull request with these Files, all of one Step.
fn with(files: &[[FixtureFile; 2]]) -> (Fixture, World) {
    let side = |at: usize| {
        files
            .iter()
            .map(|file| file[at].clone())
            .collect::<Vec<_>>()
    };
    let (fixture, ends) = change(&side(0), &side(1));
    let world = World::at(&fixture, &ends.head);
    (fixture, world)
}

impl World {
    fn by_change(&self, annotated: &[Lines]) -> StepDiff {
        self.service.diff_by_change(step(1), annotated).unwrap()
    }

    fn by_change_within(&self, annotated: &[Lines], limit: u64) -> StepDiff {
        let limit = ByteCount::new(limit);
        let diff = self
            .service
            .diff_by_change_within(step(1), annotated, limit);
        diff.unwrap()
    }
}

/// The place of each File, and whether a change is named with it. Then it is this File's.
fn places(diff: &StepDiff) -> Vec<(Option<usize>, bool)> {
    let places = diff.annotated.iter().map(|LinesPlace { file, change }| {
        if let Some(change) = change {
            let changes = &diff.files[file.unwrap()].changes;
            assert!(changes.iter().any(|its| its.id == **change));
        }
        (*file, change.is_some())
    });
    places.collect()
}

#[test]
fn they_come_with_the_diff_and_each_has_its_file_and_its_change() {
    let from = numbered("old.md", 30, "far");
    let to = numbered("new.md", 30, "far");
    let [before, after] = numbered("a.md", 30, "far");
    let [other, changed] = numbered("z.md", 30, "far");
    let (fixture, ends) = change(
        &[before, from[0].clone(), other],
        &[after, to[1].clone(), changed],
    );
    let world = World::at(&fixture, &ends.head);
    let asked = [
        // Of a renamed File each side has its own path.
        at(Side::Base, "old.md", 20, 21),
        head("new.md", 5, 5),
        head("old.md", 20, 20),
        at(Side::Base, "new.md", 20, 20),
        head("a.md", 12, 12),
        // No File of the Step, and lines past the end.
        head("b.md", 1, 1),
        head("a.md", 30, 31),
    ];
    let diff = world.by_change(&asked);
    let paths: Vec<_> = diff.files.iter().map(|file| file.path.as_str()).collect();
    assert_eq!(paths, ["a.md", "new.md", "z.md"]);
    let expected = [
        (Some(1), true),
        (Some(1), true),
        (None, false),
        (None, false),
        (Some(0), true),
        (None, false),
        (Some(0), false),
    ];
    assert_eq!(places(&diff), expected);

    let usual = |last: &[&'static str]| {
        let mut lines = vec![
            "2 2  l2", "3 3  l3", "4 4  l4", "5 . -old", ". 5 +new", "6 6  l6", "7 7  l7",
            "8 8  l8",
        ];
        lines.extend(last);
        lines
    };
    assert_eq!(tell(&diff.files[0].lines), usual(&["~", "12 12  l12"]));
    let two = ["~", "20 20  far", "21 21  l21"];
    assert_eq!(tell(&diff.files[1].lines), usual(&two));
    assert_eq!(tell(&diff.files[2].lines), usual(&[]));

    // All else is as without them, and where nobody asks there are none.
    let without = world.by_change(&[]);
    assert_eq!(without.annotated, []);
    assert_eq!(without.files[2], diff.files[2]);
    let near = world.diff(1, &[], Extent::Context).unwrap();
    assert_eq!(near.annotated, []);
}

/// It is the Function that they stand under, and not the first change of the File.
#[test]
fn the_change_is_the_one_that_they_stand_under() {
    let fixture = PullRequestFixture::new().unwrap();
    let world = World::at(&fixture.repository, &fixture.head);
    let path = "crates/lending/src/loans.rs";
    let diff = world.by_change(&[head(path, 1, 1), head(path, 24, 24)]);
    let names: Vec<_> = diff
        .annotated
        .iter()
        .map(|one| one.change.as_ref().unwrap().to_string())
        .collect();
    let expected = ["Loans::may_borrow", "fee"].map(|name| format!("function:{path}//{name}"));
    assert_eq!(names, expected);
}

/// Security, `development/review/abuse-cases.md`: Narration never changes which Hunks you see.
mod security {
    use super::*;

    const MOST: u64 = 1_000_000;

    #[test]
    fn what_they_may_take_in_one_answer_is_that_of_d_159() {
        assert_eq!(StepDiff::ANNOTATED, ByteCount::new(MOST));
    }

    #[test]
    fn given_a_step_that_just_fits_then_a_long_annotated_line_pushes_nothing_out() {
        let long = "x".repeat(500_000);
        let (_fixture, world) =
            with(&["a.md", "b.md", "c.md"].map(|path| numbered(path, 30, &long)));
        // Eight lines each, with 2 letters in six of them and 3 in two.
        let limit = 3 * (8 * LINE + 18);
        let far = [head("a.md", 20, 20)];
        let without = world.by_change_within(&[], limit);
        let with = world.by_change_within(&far, limit);
        assert_eq!(places(&with), [(Some(0), true)]);
        assert_eq!(with.files[1..], without.files[1..]);
        assert!(tell(&with.files[0].lines).contains(&format!("20 20  {long}")));
        // A byte less, and the last File has none either way.
        for annotated in [&[][..], &far] {
            let diff = world.by_change_within(annotated, limit - 1);
            let is_there = |file: &FileDiff| matches!(file.lines, FileLines::Runs(_));
            let are_there: Vec<_> = diff.files.iter().map(is_there).collect();
            assert_eq!(are_there, [true, true, false]);
        }
    }

    /// To the byte, and over all Files together.
    #[test]
    fn given_more_of_them_than_one_answer_may_hold_then_the_files_from_there_on_have_the_usual() {
        let half = |more: u64| "x".repeat(usize::try_from(MOST / 2 - LINE + more).unwrap());
        for (more, fits) in [(0, true), (1, false)] {
            let files = [
                numbered("a.md", 30, &half(0)),
                numbered("b.md", 30, &half(more)),
                longer("c.md"),
            ];
            let (_fixture, world) = with(&files);
            let mut asked = Vec::new();
            for path in ["a.md", "b.md"] {
                // The long one, and one beside the changed line that is there anyway.
                asked.extend([head(path, 20, 20), head(path, 6, 6)]);
            }
            if !fits {
                // What is asked for after they were too much, however little it is.
                // Lines 2 to 8 of the base are there, and 2 to 9 of the head.
                asked.extend([
                    head("c.md", 21, 21),
                    head("c.md", 2, 9),
                    head("c.md", 9, 10),
                ]);
                asked.extend([(5, 8), (8, 9)].map(|(a, b)| at(Side::Base, "c.md", a, b)));
            }
            let diff = world.by_change(&asked);
            let without = world.by_change(&[]);
            let mut expected = vec![(Some(0), true); 2];
            if fits {
                expected.extend([(Some(1), true); 2]);
            } else {
                expected.extend([(Some(1), false), (Some(1), true)]);
                let of_c = [false, true, false, true, false];
                expected.extend(of_c.map(|is_there| (Some(2), is_there)));
            }
            assert_eq!(places(&diff), expected);
            assert_ne!(diff.files[0], without.files[0]);
            assert_eq!(diff.files[1] == without.files[1], !fits);
            assert_eq!(diff.files[2], without.files[2]);
        }
    }

    /// Without what stood between them two runs are two again, as with no Annotation.
    #[test]
    fn given_lines_that_joined_two_runs_and_were_too_much_then_the_runs_are_as_without_them() {
        let long = "x".repeat(1_000_000);
        let text = |changed: &str| {
            let lines = (1..=30).map(|number| match number {
                5 | 25 => format!("{changed}\n"),
                20 => format!("{long}\n"),
                _ => format!("l{number}\n"),
            });
            lines.collect::<String>()
        };
        let file = [text("old"), text("new")].map(|text| FixtureFile::file("a.md", &text));
        let (_fixture, world) = with(&[file]);
        // Of the second the first line is there and the last, and not all between them.
        let asked = [(1, 30), (8, 22), (22, 28)].map(|(a, b)| head("a.md", a, b));
        let diff = world.by_change(&asked);
        let expected = [false, false, true].map(|is_there| (Some(0), is_there));
        assert_eq!(places(&diff), expected);
        let without = world.by_change(&[]);
        assert_eq!(diff.files, without.files);
        let FileLines::Runs(runs) = &diff.files[0].lines else {
            panic!("{:?}", diff.files[0].lines);
        };
        assert_eq!(runs.len(), 2);
    }

    /// The window finds the lines of a change by the id that its runs share. Under another one they
    /// would stand in the wrong place, and with one of their own they would be gone.
    #[test]
    fn given_lines_that_were_too_much_then_each_change_still_has_its_own_runs() {
        let text = |changed: &str| {
            let between: String = (1..=10)
                .map(|number| format!("    b{number}();\n"))
                .collect();
            let function = |name: &str| {
                format!("fn {name}() {{\n    {changed}();\n{between}    {changed}();\n}}\n")
            };
            let long = "x".repeat(1_000_000);
            let space = "\n".repeat(5);
            let [one, two] = ["one", "two"].map(function);
            format!("{one}{space}// {long}\n{space}{two}")
        };
        let manifest = "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\n";
        let [base, changed] =
            [text("old"), text("new")].map(|text| FixtureFile::file("src/a.rs", &text));
        let manifest = FixtureFile::file("Cargo.toml", manifest);
        let (_fixture, world) = with(&[[manifest.clone(), manifest], [base, changed]]);
        let diff = world.by_change(&[head("src/a.rs", 20, 20)]);
        assert_eq!(places(&diff), [(Some(0), false)]);
        let without = world.by_change(&[]);
        assert_eq!(diff.files, without.files);
        let FileLines::Runs(runs) = &diff.files[0].lines else {
            panic!("{:?}", diff.files[0].lines);
        };
        let names: Vec<_> = runs.iter().map(|run| run.change.to_string()).collect();
        let expected = ["one", "one", "two", "two"];
        assert_eq!(
            names,
            expected.map(|name| format!("function:src/a.rs//{name}"))
        );
        let is_shared = |two: &[LineRun]| Arc::ptr_eq(&two[0].change, &two[1].change);
        let are_shared: Vec<_> = runs.windows(2).map(is_shared).collect();
        assert_eq!(are_shared, [true, false, true]);
    }

    /// Of a File without lines the window can still tell which one it is.
    #[test]
    fn given_a_file_that_is_too_much_then_none_there_has_a_change() {
        let (_fixture, world) = with(&["a.md", "b.md"].map(|path| numbered(path, 30, "far")));
        let asked = [head("a.md", 5, 5), head("b.md", 5, 5), head("b.md", 20, 20)];
        let diff = world.by_change_within(&asked, 8 * LINE + 18);
        assert_eq!(diff.files[1].lines, FileLines::TooMuch);
        let expected = [(Some(0), true), (Some(1), false), (Some(1), false)];
        assert_eq!(places(&diff), expected);
    }

    /// Its unchanged lines alone are past the limit, so a rule that counts only those near a change
    /// would let a small Repository take any amount of memory.
    #[test]
    fn given_a_whole_file_then_every_line_counts() {
        let (_fixture, world) = with(&[numbered("a.md", 1_000, "far")]);
        let diff = |limit| {
            let limit = ByteCount::new(limit);
            let hidden = BTreeSet::new();
            let whole = Extent::WholeFile;
            let diff = world.service.diff_within(step(1), &hidden, whole, limit);
            diff.unwrap().files.remove(0).lines
        };
        assert_eq!(diff(900 * LINE), FileLines::TooMuch);
        assert!(matches!(diff(1_100 * LINE), FileLines::Runs(_)));
    }
}
