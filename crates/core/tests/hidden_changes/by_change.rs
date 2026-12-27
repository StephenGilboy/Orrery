//! The lines of a File by its changes: each with its own lines and none of another (D-130).

use super::*;

impl File {
    fn read_by_change(&self) -> Result<Vec<LineRun>, LinesError> {
        diff_lines_by_change(&self.changed, &self.base, &self.head, &[]).map(|by| by.runs)
    }

    /// The runs of each change that has any, after its name.
    pub(super) fn by_change(&self) -> Vec<(String, Vec<String>)> {
        tell_by_change(&self.read_by_change().unwrap())
    }
}

/// The runs of each change after its name.
pub(super) fn tell_by_change(runs: &[LineRun]) -> Vec<(String, Vec<String>)> {
    let same = runs.chunk_by(|one, other| one.change == other.change);
    let named = same.map(|runs| (name_of(&runs[0].change), tell(runs)));
    named.collect()
}

pub(super) fn name_of(change: &BlockId) -> String {
    let id = change.to_string();
    let name = id.split_once("//").map_or("outside", |(_, name)| name);
    name.to_owned()
}

pub(super) fn expected(changes: &[(&str, &[&str])]) -> Vec<(String, Vec<String>)> {
    let changes = changes.iter().map(|(name, lines)| {
        let lines = lines.iter().map(|&line| line.to_owned());
        ((*name).to_owned(), lines.collect())
    });
    changes.collect()
}

#[test]
fn an_unchanged_line_near_two_changes_stands_under_both_and_no_line_of_the_other_does() {
    // Between them are five unchanged lines, of which each change takes three.
    let file = file(
        "
        - a1   | f.body
        = a2   | f.body
        = a3   | f.body
        = a4   | f.body
        = b1   | g.body
        = b2   | g.body
        + b3   | g.body
        = b4   | g.body
    ",
    );
    let lines = expected(&[
        ("f", &["1 . -a1 [f]", "2 1  a2", "3 2  a3", "4 3  a4"]),
        (
            "g",
            &["4 3  a4", "5 4  b1", "6 5  b2", ". 6 +b3 [g]", "7 7  b4"],
        ),
    ]);
    assert_eq!(file.by_change(), lines);
}

#[test]
fn a_stretch_ends_before_a_line_of_another_change() {
    let near = file(
        "
        + a1 | f.body
        = a2 | f.body
        - b1 | g.body
        = b2 | g.body
    ",
    );
    let lines = expected(&[
        ("f", &[". 1 +a1 [f]", "1 2  a2"]),
        ("g", &["1 2  a2", "2 . -b1 [g]", "3 3  b2"]),
    ]);
    assert_eq!(near.by_change(), lines);

    // Both sides of one Hunk have lines of all three.
    let lines = expected(&[
        ("f", &["1 1  a", "2 . -f1 [f]", "~", ". 2 +f2 [f]"]),
        ("outside", &["3 . -x1 [outside]", "~", ". 3 +x2 [outside]"]),
        ("g", &["4 . -g1 [g]", "~", ". 4 +g2 [g]", "5 5  z"]),
    ]);
    assert_eq!(file(ONE_HUNK).by_change(), lines);
}

#[test]
fn two_places_of_a_change_up_to_six_lines_apart_are_one_run_and_seven_apart_are_two() {
    for between in 0..9 {
        let kept = "= k | f.body\n".repeat(between);
        let file = file(&format!("- a | f.body\n{kept}+ b | f.body"));
        let runs = file.read_by_change().unwrap();
        let lines: Vec<_> = runs.iter().map(|run| run.lines.len()).collect();
        if between < 7 {
            assert_eq!(lines, [between + 2]);
        } else {
            assert_eq!(lines, [4, 4]);
        }
    }
}

#[test]
fn a_change_with_another_one_between_its_places_has_all_its_runs_together() {
    let file = file(
        "
        + a | f.body
        = 1 | f.body
        + b | g.body
        = 2 | f.body
        + c | f.body
    ",
    );
    let lines = expected(&[
        ("f", &[". 1 +a [f]", "1 2  1", "~", "2 4  2", ". 5 +c [f]"]),
        ("g", &["1 2  1", ". 3 +b [g]", "2 4  2"]),
    ]);
    assert_eq!(file.by_change(), lines);
}

#[test]
fn the_changes_come_as_they_are_listed_and_one_without_a_line_has_no_run() {
    let file = file(
        "
        + x  |
        = f1 | -f.body +g.body
        = f2 | -f.body +g.body
    ",
    );
    let names: Vec<_> = file.changes();
    assert_eq!(names.len(), 3, "{names:?}");
    let lines = expected(&[("outside", &[". 1 +x [outside]", "1 2  f1", "2 3  f2"])]);
    assert_eq!(file.by_change(), lines);
}

#[test]
fn an_added_and_a_deleted_file_have_the_lines_of_each_function_under_it() {
    for (status, sign) in [(FileStatus::Added, '+'), (FileStatus::Deleted, '-')] {
        let text = format!("{sign} a | f.body\n{sign} b | g.body\n{sign} c |");
        let file = file_of(status, &rows(&text));
        let line = |number: usize, text: &str, change: &str| {
            let numbers = if sign == '+' {
                format!(". {number}")
            } else {
                format!("{number} .")
            };
            (
                change.to_owned(),
                vec![format!("{numbers} {sign}{text} [{change}]")],
            )
        };
        let lines = [
            line(1, "a", "f"),
            line(2, "b", "g"),
            line(3, "c", "outside"),
        ];
        assert_eq!(file.by_change(), lines);
    }
}

#[test]
fn a_run_has_the_change_of_its_first_changed_line() {
    let runs = file(TWO).read_by_change().unwrap();
    let changes: Vec<_> = runs.iter().map(|run| BlockId::clone(&run.change)).collect();
    assert_eq!(changes, [id("f"), id("g")]);
    // It begins with an unchanged one.
    assert!(matches!(runs[0].lines[0].mark, LineMark::Context { .. }));

    // From the top down one run can have lines of two changes, and says the first.
    let near = file("= a | f.body\n+ b | f.body\n+ c | g.body");
    let runs = near.read(&[], Extent::Context).unwrap();
    let changes: Vec<_> = runs.iter().map(|run| BlockId::clone(&run.change)).collect();
    assert_eq!(changes, [id("f")]);
    let runs = near.read(&["f"], Extent::WholeFile).unwrap();
    let changes: Vec<_> = runs.iter().map(|run| BlockId::clone(&run.change)).collect();
    assert_eq!(changes, [id("g")]);

    let far = file(&format!(
        "+ a | f.body\n{}+ b | g.body",
        "= k |\n".repeat(7)
    ));
    let runs = far.read(&[], Extent::Context).unwrap();
    let changes: Vec<_> = runs.iter().map(|run| BlockId::clone(&run.change)).collect();
    assert_eq!(changes, [id("f"), id("g")]);
}

#[test]
fn what_the_lines_are_refused_for_is_the_same_as_for_a_whole_file() {
    let good = file(TWO);
    let read = |base: &[u8], head: &[u8]| {
        let given = diff_lines_by_change(&good.changed, base, head, &[]).map(|by| by.runs);
        let whole = diff_lines(&good.changed, base, head, &BTreeSet::new(), Extent::Context);
        assert_eq!(given.clone().err(), whole.err());
        given
    };
    let other = LinesError::OtherText(path(AT));
    assert_eq!(
        read(b"b\n", &good.head),
        Err(LinesError::RangeOutsideFile {
            path: path(AT),
            hunk: 1
        })
    );
    let changed = [b"other\n", &good.head[2..]].concat();
    assert_eq!(read(&good.base, &changed), Err(other));
    assert!(read(&good.base, &good.head).is_ok());

    // With no Hunks the texts aren't looked at.
    let same = file("= a |");
    let given = diff_lines_by_change(&same.changed, b"x", b"y", &[]);
    assert_eq!(given.map(|by| by.runs), Ok(vec![]));
}

mod security {
    use std::fmt::Write;

    use super::*;

    /// Thousands of Functions in 2 MB, each with a changed line one line from the next.
    #[test]
    fn given_thousands_of_changes_in_2_mb_then_no_line_is_given_more_than_twice() {
        let mut text = String::new();
        let long = "x".repeat(480);
        for at in 0..2_000 {
            writeln!(
                text,
                "- {long} | f{at}.body\n+ {long}y | f{at}.body\n= {long} |"
            )
            .unwrap();
        }
        let file = file(&text);
        assert!(file.head.len() > 1_900_000, "{}", file.head.len());
        let runs = file.read_by_change().unwrap();
        assert_eq!(runs.len(), 2_000);
        let lines = runs.iter().flat_map(|run| &run.lines);
        // Each kept line but the last stands under the change before it and the one after it.
        assert_eq!(lines.count(), 2 * 2_000 + 2 * 2_000 - 1);
    }
}
