//! The lines of a File by its changes, with those that somebody has something to say about
//! (D-153).

use super::by_change::{expected, name_of, tell_by_change};
use super::*;

fn head(first: u32, last: u32) -> Lines {
    at(Commit::Head, AT, first, last)
}

fn base(first: u32, last: u32) -> Lines {
    at(Commit::Base, AT, first, last)
}

fn at(side: Commit, file: &str, first: u32, last: u32) -> Lines {
    Lines {
        side,
        path: path(file),
        range: LineRange::new(first, last).unwrap(),
    }
}

impl File {
    pub(super) fn with(&self, noted: &[Lines]) -> LinesByChange {
        diff_lines_by_change(&self.changed, &self.base, &self.head, noted).unwrap()
    }

    /// The change that each of these stands under, or `-` if it stands nowhere.
    fn under(&self, noted: &[Lines]) -> Vec<String> {
        let under = self.with(noted).under;
        let names = under.iter();
        let names = names.map(|id| id.as_ref().map_or("-".to_owned(), |id| name_of(id)));
        names.collect()
    }

    fn lines_with(&self, noted: &[Lines]) -> Vec<(String, Vec<String>)> {
        tell_by_change(&self.with(noted).runs)
    }
}

/// So many unchanged lines outside every Function.
fn kept(count: usize) -> String {
    "= k |\n".repeat(count)
}

/// A new line of `f`, so many kept ones and a new line of `g`. In the head the kept ones are from
/// line 2 on, in the base from line 1 on.
fn apart(count: usize) -> File {
    file(&format!("+ f1 | f.body\n{}+ g1 | g.body", kept(count)))
}

mod where_they_stand {
    use super::*;

    #[test]
    fn they_stand_under_the_change_of_the_first_changed_line_of_their_side() {
        let file = file(
            "
            = a | f.body
            - x | g.body
            - y | h.body
            + b | f.body
            + c | g.body
            = d | g.body
        ",
        );
        let under = file.under(&[head(1, 4), head(2, 3), head(3, 4), base(1, 4), base(3, 4)]);
        // Lines 1 and 4 aren't changed. What the other side removes or adds doesn't count.
        assert_eq!(under, ["f", "f", "g", "g", "h"]);
    }

    #[test]
    fn without_one_it_is_the_first_of_the_other_side_among_them() {
        let file = file(
            "
            + n | f.body
            = a | f.body
            - x | g.body
            - y | h.body
            = b | f.body
            = c | f.body
            - z | h.body
            = d | f.body
        ",
        );
        // Both ways the new line of f is as near, and no nearer than what is among them.
        assert_eq!(
            file.under(&[head(2, 3), head(2, 5), head(3, 5)]),
            ["g", "g", "h"]
        );
        let added = super::file("= a | f.body\n+ x | g.body\n= b | f.body\n- y | f.body");
        assert_eq!(added.under(&[base(1, 2)]), ["g"]);
    }

    #[test]
    fn without_any_it_is_the_nearest_and_the_one_below_if_two_are_as_near() {
        // Ten kept lines, and then nine, which have a middle.
        let ten = apart(10);
        let nine = apart(9);
        for (file, first, last, name) in [
            (&ten, 1, 1, "f"),
            (&ten, 5, 5, "f"),
            (&ten, 6, 6, "g"),
            (&ten, 10, 10, "g"),
            (&nine, 4, 4, "f"),
            (&nine, 5, 5, "g"),
            (&nine, 6, 6, "g"),
            // Of several lines it goes from the nearer end.
            (&ten, 4, 6, "f"),
            (&ten, 5, 7, "g"),
            (&ten, 2, 8, "f"),
            (&nine, 4, 6, "g"),
            (&nine, 1, 9, "g"),
        ] {
            let told = format!("{first} to {last}");
            assert_eq!(file.under(&[base(first, last)]), [name], "base {told}");
            let in_head = head(first + 1, last + 1);
            assert_eq!(file.under(&[in_head]), [name], "head, from {told}");
        }
    }

    #[test]
    fn what_is_near_is_counted_in_lines_of_the_diff() {
        // Line 3 of the head is two lines from f, and by its number one from g, whose removed
        // lines are above the new one.
        let file = file(
            "
            + f1 | f.body
            = a  |
            = b  |
            = c  |
            - g1 | g.body
            + h1 | h.body
        ",
        );
        assert_eq!(
            file.under(&[head(2, 2), head(3, 3), head(4, 4)]),
            ["f", "g", "g"]
        );
    }

    #[test]
    fn above_the_first_change_and_below_the_last_there_is_only_one() {
        let file = file(&format!("{}+ x | f.body\n{0}", kept(20)));
        let all = [
            base(1, 1),
            base(1, 20),
            base(21, 21),
            base(40, 40),
            head(41, 41),
        ];
        assert_eq!(file.under(&all), ["f"; 5]);
    }

    #[test]
    fn each_has_an_answer_in_the_order_they_were_asked_for() {
        let file = apart(10);
        let noted = [head(11, 11), head(99, 99), head(2, 2), head(11, 11)];
        assert_eq!(file.under(&noted), ["g", "-", "f", "g"]);
    }
}

mod what_is_shown {
    use super::*;

    #[test]
    fn unchanged_lines_far_from_the_change_are_a_run_of_their_own_in_their_place() {
        let far = kept(9);
        let file = file(&format!("{far}- x | f.body\n{far}- y | f.body\n{far}"));
        let near = |first: u32, last: u32| -> Vec<String> {
            (first..=last).map(|n| format!("{n} {n}  k")).collect()
        };
        let numbered = |from: u32, to: u32, less: u32| -> Vec<String> {
            (from..=to)
                .map(|n| format!("{n} {}  k", n - less))
                .collect()
        };
        let gap = || vec!["~".to_owned()];
        let x = [
            near(7, 9),
            vec!["10 . -x [f]".to_owned()],
            numbered(11, 13, 1),
        ]
        .concat();
        let y = [
            numbered(17, 19, 1),
            vec!["20 . -y [f]".to_owned()],
            numbered(21, 23, 2),
        ]
        .concat();
        let told = |noted: &[Lines]| {
            let mut lines = file.lines_with(noted);
            assert_eq!(lines.len(), 1);
            lines.remove(0).1
        };
        assert_eq!(told(&[]), [x.clone(), gap(), y.clone()].concat());
        // Before the first, between the two and after the last, whatever order they come in.
        let all = [base(26, 27), base(15, 15), base(2, 3)];
        let expected = [
            near(2, 3),
            gap(),
            x.clone(),
            gap(),
            numbered(15, 15, 1),
            gap(),
            y.clone(),
            gap(),
            numbered(26, 27, 2),
        ];
        assert_eq!(told(&all), expected.concat());
        // One line more on either side, and all of what is left out.
        let touching = [near(6, 6), x.clone(), gap(), y.clone(), numbered(24, 24, 2)];
        assert_eq!(told(&[base(6, 6), base(24, 24)]), touching.concat());
        let filled = [x, numbered(14, 16, 1), y];
        assert_eq!(told(&[base(14, 16)]), filled.concat());
    }

    #[test]
    fn two_that_overlap_or_are_the_same_show_a_line_once() {
        let file = apart(20);
        let once = file.lines_with(&[head(7, 9)]);
        assert_eq!(file.lines_with(&[head(7, 8), head(8, 9), head(7, 9)]), once);
        let of_f = &once[0].1;
        let shown = [
            ". 1 +f1 [f]",
            "1 2  k",
            "2 3  k",
            "3 4  k",
            "~",
            "6 7  k",
            "7 8  k",
            "8 9  k",
        ];
        assert_eq!(*of_f, shown);
        // Those that are shown anyway add nothing.
        assert_eq!(file.lines_with(&[head(1, 4), head(1, 1)]), file.by_change());
    }

    #[test]
    fn a_line_noted_under_two_changes_stands_under_both() {
        let file = file("+ a | f.body\n+ b | g.body\n= k |\n= l |\n= m |\n= n |");
        let lines = expected(&[
            ("f", &[". 1 +a [f]", "~", "4 6  n"]),
            ("g", &[". 2 +b [g]", "1 3  k", "2 4  l", "3 5  m", "4 6  n"]),
        ]);
        // The first begins at the line of f, and shows the unchanged ones to its end.
        let mut noted = file.lines_with(&[head(1, 6), head(2, 6)]);
        assert_eq!(noted[0].1.len(), 6);
        noted[0].1.drain(2..5);
        assert_eq!(noted, lines);
    }

    #[test]
    fn changed_lines_of_another_change_stay_under_that_one_alone() {
        let file = file(
            "
            = a | f.body
            + b | f.body
            + c | g.body
            = d | g.body
        ",
        );
        let lines = expected(&[
            ("f", &["1 1  a", ". 2 +b [f]", "~", "2 4  d"]),
            ("g", &[". 3 +c [g]", "2 4  d"]),
        ]);
        assert_eq!(file.lines_with(&[head(1, 4)]), lines);
    }

    #[test]
    fn all_runs_of_a_change_share_one_id_also_one_without_a_changed_line() {
        let file = file(&format!("{}+ x | f.body\n{0}+ y | f.body\n{0}", kept(20)));
        let by = file.with(&[head(2, 2), head(30, 30), head(60, 60)]);
        assert_eq!(by.runs.len(), 5);
        let has_none = |run: &&LineRun| run.lines.iter().all(|line| line.mark.change().is_none());
        assert_eq!(by.runs.iter().filter(has_none).count(), 3);
        let ids = by.runs.iter().map(|run| &run.change);
        let ids: Vec<_> = ids.chain(by.under.iter().flatten()).collect();
        assert_eq!(ids.len(), 8);
        assert!(ids.iter().all(|id| Arc::ptr_eq(id, ids[0])));
    }
}

/// Files of the shape of two in Polyphony, with the numbers of their lines.
mod as_in_polyphony {
    use super::*;

    fn first_lines(lines: &[(String, Vec<String>)], name: &str) -> Vec<String> {
        let (_, told) = lines.iter().find(|(its, _)| its == name).unwrap();
        let runs = told.split(|line| line == "~");
        let numbers = runs.map(|run| run[0].split(' ').nth(1).unwrap().to_owned());
        numbers.collect()
    }

    #[test]
    fn in_565_the_line_that_decides_is_shown_with_the_change_under_it() {
        let own = |count| "= k | claims_for_routed.body\n".repeat(count);
        let code = file(&format!(
            "{}
            - d | claims_for_routed.doc
            - d | claims_for_routed.doc
            + n | claims_for_routed.doc
            + n | claims_for_routed.doc
            = e | claims_for_routed.doc
            {}
            - r | claims_for_routed.body
            + a | claims_for_routed.body
            {}
            - r | claims_for_routed.body
            + a | claims_for_routed.body
            {}",
            kept(460),
            own(9),
            own(9),
            own(9),
        ));
        let name = "claims_for_routed";
        assert_eq!(first_lines(&code.by_change(), name), ["458", "470", "480"]);
        let noted = [head(468, 470)];
        assert_eq!(code.under(&noted), [name]);
        let lines = code.lines_with(&noted);
        assert_eq!(first_lines(&lines, name), ["458", "468", "480"]);
        // 466 and 467 are left out as before.
        assert!(!lines[0].1.iter().any(|line| line.contains(" 467 ")));
        assert_eq!(lines[0].1.len(), code.by_change()[0].1.len() + 2);
    }

    #[test]
    fn in_259_a_note_shows_the_line_above_another_change_and_one_that_begins_in_one() {
        let code = file(&format!(
            "{}
            + a | token.revokeGrant.body
            + b | token.body
            + b | token.body
            + b | token.body
            + b | token.body
            {}
            - o | token.revoke.body
            - o | token.body
            + c | token.body
            = k | token.body
            {}",
            kept(183),
            "= k | token.body\n".repeat(17),
            kept(9),
        ));
        let noted = [head(205, 207), head(184, 188)];
        assert_eq!(code.under(&noted), ["token", "token.revokeGrant"]);
        let lines = code.lines_with(&noted);
        let of = |name: &str| {
            let (_, told) = lines.iter().find(|(its, _)| its == name).unwrap();
            told.join("\n")
        };
        let last = "~\n200 205  k\n~\n202 . -o [token]\n. 206 +c [token]\n203 207  k";
        assert!(of("token").contains(last), "{}", of("token"));
        for line in ["185", "186", "187", "188"] {
            assert!(of("token").contains(&format!(". {line} +b [token]")));
            assert!(!of("token.revokeGrant").contains(&format!(" {line} ")));
        }
        assert!(of("token.revokeGrant").contains(". 184 +a [token.revokeGrant]"));
    }
}

mod what_the_file_lacks {
    use super::*;

    #[test]
    fn lines_past_the_end_stand_nowhere_also_if_only_the_last_of_them_is() {
        let file = apart(10);
        // The base has 10 lines and the head 12.
        let last = u32::MAX;
        for lacking in [base(11, 11), base(10, 11), head(13, 13), head(1, 13)] {
            let noted = [lacking.clone(), lacking];
            assert_eq!(file.under(&noted), ["-", "-"]);
            assert_eq!(file.lines_with(&noted), file.by_change());
        }
        assert_eq!(file.under(&[head(1, last), base(last, last)]), ["-", "-"]);
        assert_eq!(file.under(&[base(10, 10), head(12, 12)]), ["g", "g"]);
    }

    #[test]
    fn lines_of_another_file_stand_nowhere() {
        let file = apart(10);
        let noted = [Commit::Base, Commit::Head].map(|side| at(side, "src/b.rs", 6, 6));
        assert_eq!(file.under(&noted), ["-", "-"]);
        // Also beside one that is this File's.
        let all = [noted[0].clone(), head(6, 6), noted[1].clone()];
        assert_eq!(file.under(&all), ["-", "f", "-"]);
        assert_eq!(file.lines_with(&all), file.lines_with(&[head(6, 6)]));
    }

    #[test]
    fn a_renamed_file_has_its_old_path_in_the_base_and_its_new_one_in_the_head() {
        let from = path("src/old.rs");
        let text = rows(&format!("+ x | f.body\n{}", kept(9)));
        let file = file_of(FileStatus::Renamed { from }, &text);
        let noted = [
            at(Commit::Base, "src/old.rs", 9, 9),
            at(Commit::Base, AT, 9, 9),
            at(Commit::Head, "src/old.rs", 9, 9),
            at(Commit::Head, AT, 9, 9),
        ];
        assert_eq!(file.under(&noted), ["f", "-", "-", "f"]);
    }

    #[test]
    fn an_added_file_has_no_line_in_the_base_and_a_deleted_one_none_in_the_head() {
        let added = file_of(FileStatus::Added, &rows("+ a | f.body\n+ b |"));
        assert_eq!(added.under(&[base(1, 1), head(1, 2)]), ["-", "f"]);
        let deleted = file_of(FileStatus::Deleted, &rows("- a | f.body\n- b |"));
        assert_eq!(deleted.under(&[head(1, 1), base(2, 2)]), ["-", "outside"]);
        // Even if somebody hands in a text for a side that the File isn't on.
        let given = diff_lines_by_change(&deleted.changed, &deleted.base, b"", &[head(1, 1)]);
        assert_eq!(given.unwrap().under, [None]);
    }

    #[test]
    fn a_file_without_hunks_has_none_of_them() {
        let same = file("= a |\n= b |");
        let by = same.with(&[head(1, 1), base(1, 2)]);
        assert_eq!(by.under, [None, None]);
        assert_eq!(by.runs, []);
    }
}

mod security {
    use super::*;

    /// Going through the File for each would be 2,000,000,000 lines, which no test waits for.
    #[test]
    fn given_ten_thousand_noted_in_a_large_file_then_it_is_gone_through_only_once() {
        let many = 200_000;
        let mut text: Vec<Row> = vec![('=', b"\n".to_vec(), String::new()); many];
        text.push(('+', b"x\n".to_vec(), "f.body".to_owned()));
        let file = file_of(FileStatus::Modified, &text);
        let noted: Vec<_> = (0..10_000)
            .map(|at| head(at * 20 + 1, at * 20 + 1))
            .collect();
        let by = file.with(&noted);
        assert!(by.under.iter().all(Option::is_some));
        // The three lines above the change are shown anyway, and none of them is noted.
        let lines = by.runs.iter().map(|run| run.lines.len()).sum::<usize>();
        assert_eq!(lines, 10_000 + 4);
        // An enormous range costs nothing: it isn't there.
        assert_eq!(
            file.under(&vec![head(1, u32::MAX); 10_000]),
            vec!["-"; 10_000]
        );
    }

    /// The line is as long as 10,000 letters, and has to be under each of the changes.
    #[test]
    fn given_a_long_line_noted_under_a_hundred_changes_then_it_is_there_once_for_each() {
        let mut text: Vec<Row> = (0..100)
            .map(|at| ('+', b"x\n".to_vec(), format!("f{at}.body")))
            .collect();
        text.push((
            '=',
            [&b"y".repeat(10_000)[..], b"\n"].concat(),
            String::new(),
        ));
        let file = file_of(FileStatus::Modified, &text);
        let noted: Vec<_> = (1..=100).map(|first| head(first, 101)).collect();
        let by = file.with(&noted);
        let lines = by.runs.iter().flat_map(|run| &run.lines);
        let long = lines.filter(|line| line.text.len() == 10_000);
        assert_eq!(long.count(), 100);
    }
}

/// All changes that some lines are about (D-153, D-167).
mod which_they_change {
    use super::*;

    impl File {
        fn changed(&self, lines: Lines) -> Vec<String> {
            let changed = lines.changed_in(&self.changed);
            changed.iter().map(name_of).collect()
        }
    }

    #[test]
    fn it_is_each_with_a_changed_line_of_their_side_among_them() {
        let file = file(
            "
            = a | f.body
            - x | g.body
            - y | h.body
            + b | f.body
            + c | g.body
            = d | g.body
            + e |
        ",
        );
        assert_eq!(file.changed(head(1, 4)), ["f", "g"]);
        assert_eq!(file.changed(head(2, 2)), ["f"]);
        assert_eq!(file.changed(head(3, 3)), ["g"]);
        assert_eq!(file.changed(base(1, 4)), ["g", "h"]);
        assert_eq!(file.changed(base(2, 2)), ["g"]);
        assert_eq!(file.changed(head(5, 5)), ["outside"]);
        assert_eq!(file.changed(head(3, 9)).len(), 2, "past the end");
        // Unchanged, or not there.
        for none in [head(1, 1), head(4, 4), base(1, 1), base(4, 4), head(9, 9)] {
            assert_eq!(file.changed(none), Vec::<String>::new());
        }
    }

    #[test]
    fn a_renamed_file_is_known_by_its_path_on_their_side() {
        let from = path("src/old.rs");
        let text = rows("- x | f.body\n+ y | f.body");
        let file = file_of(FileStatus::Renamed { from }, &text);
        assert_eq!(file.changed(head(1, 1)), ["f"]);
        assert_eq!(file.changed(at(Commit::Base, "src/old.rs", 1, 1)), ["f"]);
        for (side, other) in [(Commit::Base, AT), (Commit::Head, "src/old.rs")] {
            assert_eq!(file.changed(at(side, other, 1, 1)), Vec::<String>::new());
        }
        let deleted = file_of(FileStatus::Deleted, &rows("- a | f.body"));
        assert_eq!(deleted.changed(head(1, 1)), Vec::<String>::new());
    }
}
