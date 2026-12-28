//! A few lines of code with words of their own, as part of an explanation (D-153, D-157).
#![cfg(test)]

use core_rules::change::kinds::KindRules;
use core_rules::model::{
    BlobId, CommitId, Content, Diff, FileChange, FileEntry, FileStatus, Hunk, LineCount, LineRange,
    Packages, PullRequestId, RepoPath, Side, Snapshot, StepContents, StepFile, StepKey,
};
use core_rules::steps::{ChangedFile, StepNumber, steps_of};
use core_rules::walk::{
    Annotation, AnnotationDraft, AnnotationError, Characters, Command, Event, EventKind, EventTime,
    Lines, Narration, OpenedStep, OpenedSteps, WalkError, Walkthrough,
};
use proptest::prelude::*;

/// A letter of one byte and one of four.
const LETTERS: [&str; 2] = ["a", "𝄞"];

/// Texts of nothing that can be seen.
const BLANKS: [&str; 5] = ["", " ", "\n\t\u{a0}\u{2028}", "\u{0}\u{7f}", "\u{9f}"];

/// Line 148 of a File in the head, with these words.
fn draft(words: &str) -> AnnotationDraft {
    AnnotationDraft {
        side: Side::Head,
        path: "src/calls.rs".to_owned(),
        first: 148,
        last: 148,
        part: None,
        words: words.to_owned(),
    }
}

fn of_lines(first: u32, last: u32) -> AnnotationDraft {
    AnnotationDraft {
        first,
        last,
        ..draft("Why.")
    }
}

fn of_part(part: &str) -> AnnotationDraft {
    AnnotationDraft {
        part: Some(part.to_owned()),
        ..draft("Why.")
    }
}

fn refusal(draft: AnnotationDraft) -> AnnotationError {
    Annotation::new(draft).unwrap_err()
}

fn narration(drafts: Vec<AnnotationDraft>) -> Result<Narration, WalkError> {
    Narration::with_annotations("Text.".to_owned(), drafts, "n")
}

mod one {
    use super::*;

    #[test]
    fn it_has_the_lines_of_one_side_of_a_file_a_part_or_none_and_words() {
        let given = AnnotationDraft {
            side: Side::Base,
            first: 139,
            last: 142,
            ..draft("What was here.")
        };
        let annotation = Annotation::new(given).unwrap();
        let lines = Lines {
            side: Side::Base,
            path: RepoPath::new("src/calls.rs").unwrap(),
            range: LineRange::new(139, 142).unwrap(),
        };
        assert_eq!(*annotation.lines(), lines);
        assert_eq!(annotation.part(), None);
        assert_eq!(annotation.words(), "What was here.");

        let annotation = Annotation::new(of_part("if spent")).unwrap();
        assert_eq!(annotation.lines().side, Side::Head);
        assert_eq!(annotation.lines().range, LineRange::new(148, 148).unwrap());
        assert_eq!(annotation.part(), Some("if spent"));
    }

    #[test]
    fn words_of_1_to_300_characters_are_kept_and_one_more_is_refused() {
        for letter in LETTERS {
            for count in [1, 300] {
                let words = letter.repeat(count);
                assert_eq!(Annotation::new(draft(&words)).unwrap().words(), words);
            }
            let over = AnnotationError::WordsTooLong { characters: 301 };
            assert_eq!(refusal(draft(&letter.repeat(301))), over);
        }
        let trailing = format!("a{}", " ".repeat(300));
        let over = AnnotationError::WordsTooLong { characters: 301 };
        assert_eq!(refusal(draft(&trailing)), over);
        for blank in BLANKS {
            assert_eq!(
                refusal(draft(blank)),
                AnnotationError::EmptyWords,
                "{blank:?}"
            );
        }
        assert_eq!(
            refusal(draft(&" ".repeat(301))),
            AnnotationError::EmptyWords
        );
    }

    #[test]
    fn a_part_of_1_to_200_characters_is_kept_and_one_more_is_refused() {
        for letter in LETTERS {
            for count in [1, 200] {
                let part = letter.repeat(count);
                let annotation = Annotation::new(of_part(&part)).unwrap();
                assert_eq!(annotation.part(), Some(part.as_str()));
            }
            let over = AnnotationError::PartTooLong { characters: 201 };
            assert_eq!(refusal(of_part(&letter.repeat(201))), over);
        }
        for blank in BLANKS {
            assert_eq!(
                refusal(of_part(blank)),
                AnnotationError::EmptyPart,
                "{blank:?}"
            );
        }
        assert_eq!(
            refusal(of_part(&" ".repeat(201))),
            AnnotationError::EmptyPart
        );
    }

    #[test]
    fn words_and_part_are_kept_as_they_were_given() {
        let text = " 'q\"; drop\r\n<b>[x](y)</b>\u{0}\u{202e} ";
        let given = AnnotationDraft {
            words: text.to_owned(),
            ..of_part(text)
        };
        let annotation = Annotation::new(given).unwrap();
        assert_eq!(annotation.words(), text);
        assert_eq!(annotation.part(), Some(text));
    }

    #[test]
    fn it_has_1_to_20_lines_in_order() {
        for (first, last) in [(1, 1), (5, 24), (u32::MAX - 19, u32::MAX)] {
            let annotation = Annotation::new(of_lines(first, last)).unwrap();
            let range = LineRange::new(first, last).unwrap();
            assert_eq!(annotation.lines().range, range);
        }
        for (first, last, lines) in [(5, 25, 21), (1, u32::MAX, u64::from(u32::MAX))] {
            let over = AnnotationError::TooManyLines { lines };
            assert_eq!(refusal(of_lines(first, last)), over);
        }
        for (first, last) in [(0, 0), (0, 5), (5, 4), (5, 0), (u32::MAX, 1)] {
            assert_eq!(refusal(of_lines(first, last)), AnnotationError::NoLines);
        }
    }

    #[test]
    fn a_path_that_cant_be_one_is_refused() {
        for path in [
            "",
            "/etc/passwd",
            "a//b",
            "../a",
            "a/..",
            "./a",
            "a/",
            "a\0b",
        ] {
            let given = AnnotationDraft {
                path: path.to_owned(),
                ..draft("Why.")
            };
            assert_eq!(refusal(given), AnnotationError::NotAPath, "{path:?}");
        }
    }

    #[test]
    fn only_one_of_a_single_line_can_have_a_part() {
        let given = |last| AnnotationDraft {
            last,
            ..of_part("if spent")
        };
        assert!(Annotation::new(given(148)).is_ok());
        assert_eq!(refusal(given(149)), AnnotationError::PartOfSeveralLines);
        // Also if the part alone would be refused.
        let empty = AnnotationDraft {
            part: Some(String::new()),
            ..given(149)
        };
        assert_eq!(refusal(empty), AnnotationError::PartOfSeveralLines);
    }

    #[test]
    fn the_words_are_looked_at_first_then_the_lines_the_path_and_the_part() {
        let mut all_wrong = AnnotationDraft {
            side: Side::Head,
            path: String::new(),
            first: 0,
            last: 0,
            part: Some(String::new()),
            words: String::new(),
        };
        assert_eq!(refusal(all_wrong.clone()), AnnotationError::EmptyWords);
        all_wrong.words = "w".repeat(301);
        let too_long = AnnotationError::WordsTooLong { characters: 301 };
        assert_eq!(refusal(all_wrong.clone()), too_long);
        all_wrong.words = "Why.".to_owned();
        assert_eq!(refusal(all_wrong.clone()), AnnotationError::NoLines);
        (all_wrong.first, all_wrong.last) = (1, 21);
        let over = AnnotationError::TooManyLines { lines: 21 };
        assert_eq!(refusal(all_wrong.clone()), over);
        all_wrong.last = 20;
        assert_eq!(refusal(all_wrong.clone()), AnnotationError::NotAPath);
        all_wrong.path = "a.rs".to_owned();
        assert_eq!(refusal(all_wrong), AnnotationError::PartOfSeveralLines);
    }
}

mod of_a_narration {
    use super::*;

    fn numbered(number: usize, why: AnnotationError) -> Option<WalkError> {
        Some(WalkError::Annotation { number, why })
    }

    #[test]
    fn there_are_0_to_8_in_the_order_given_and_a_ninth_is_refused() {
        let words = ["h", "b", "c", "a", "e", "f", "g", "d"];
        let drafts: Vec<_> = words.iter().copied().map(draft).collect();
        let eight = narration(drafts.clone()).unwrap();
        let kept: Vec<_> = eight.annotations().iter().map(Annotation::words).collect();
        assert_eq!(kept, words);
        assert_eq!(eight.text(), "Text.");
        assert_eq!(eight.by().unwrap().as_str(), "n");
        assert!(eight.is_generated());

        let nine = [drafts, vec![draft("i")]].concat();
        let over = WalkError::TooManyAnnotations { annotations: 9 };
        assert_eq!(narration(nine).err(), Some(over));

        let none = narration(vec![]).unwrap();
        assert_eq!(none.annotations(), []);
        assert_eq!(none, Narration::new("Text.".to_owned(), "n").unwrap());
    }

    #[test]
    fn two_can_have_the_same_lines_and_the_same_part() {
        let drafts = vec![draft("a"), of_part("x"), of_part("x"), draft("a")];
        let narration = narration(drafts.clone()).unwrap();
        let expected = drafts
            .into_iter()
            .map(|draft| Annotation::new(draft).unwrap());
        assert!(narration.annotations().iter().cloned().eq(expected));
    }

    #[test]
    fn a_refusal_names_the_first_one_that_is_wrong_counted_from_1() {
        for place in [0, 2, 7] {
            let mut drafts = vec![draft("a"); 8];
            drafts[7] = of_lines(0, 0);
            drafts[place] = of_part("");
            let expected = numbered(place + 1, AnnotationError::EmptyPart);
            assert_eq!(narration(drafts).err(), expected);
        }
    }

    #[test]
    fn the_text_is_looked_at_first_and_then_how_many_there_are() {
        let refused = |text: &str, count| {
            let drafts = vec![draft(""); count];
            Narration::with_annotations(text.to_owned(), drafts, "n").err()
        };
        assert_eq!(refused(" ", 9), Some(WalkError::EmptyNarration));
        let over = WalkError::NarrationTooLong { characters: 4001 };
        assert_eq!(refused(&"a".repeat(4001), 9), Some(over));
        let many = WalkError::TooManyAnnotations { annotations: 9 };
        assert_eq!(refused("Text.", 9), Some(many));
        assert_eq!(
            refused("Text.", 8),
            numbered(1, AnnotationError::EmptyWords)
        );
    }
}

mod in_a_step {
    use super::*;

    fn path(text: &str) -> RepoPath {
        RepoPath::new(text).unwrap()
    }

    /// The first line is another, or the File has nothing but this line.
    fn change(at: &str, status: FileStatus) -> FileChange {
        let line = Some(LineRange::new(1, 1).unwrap());
        let (old, new) = match status {
            FileStatus::Added => (None, line),
            FileStatus::Deleted => (line, None),
            _ => (line, line),
        };
        let hunks = vec![Hunk::new(old, new).unwrap()];
        FileChange::new(path(at), status, Content::Text, hunks).unwrap()
    }

    /// The Files of the one Step that these changes make, by path.
    fn files(mut changes: Vec<FileChange>) -> Vec<ChangedFile> {
        changes.sort_by(|one, other| one.path().cmp(other.path()));
        let commit = |digit: &str| CommitId::new(&digit.repeat(40)).unwrap();
        let snapshot = |digit, paths: Vec<&RepoPath>| {
            let entries = paths.into_iter().map(|path| {
                let blob = BlobId::new(&"c".repeat(40)).unwrap();
                FileEntry::new(path.clone(), blob, Content::Text, LineCount::new(1)).unwrap()
            });
            let mut entries: Vec<_> = entries.collect();
            entries.sort_by(|one, other| one.path().cmp(other.path()));
            let packages = Packages::new(vec![]).unwrap();
            Snapshot::new(commit(digit), packages, entries, vec![], vec![]).unwrap()
        };
        let base = changes.iter().filter_map(FileChange::base_path).collect();
        let kept = |change: &&FileChange| *change.status() != FileStatus::Deleted;
        let head = changes.iter().filter(kept).map(FileChange::path).collect();
        let (base, head) = (snapshot("a", base), snapshot("b", head));
        let ends = PullRequestId {
            base: commit("a"),
            head: commit("b"),
        };
        let diff = Diff::new(ends, changes, vec![]).unwrap();
        let steps = steps_of(&base, &head, &diff, &KindRules::default()).unwrap();
        let [step] = steps.as_slice() else {
            unreachable!("{steps:?}");
        };
        step.files().to_vec()
    }

    /// Where the File of lines at this path is, on the side of the base and on that of the head.
    fn found(files: &[ChangedFile], at: &str) -> [Option<usize>; 2] {
        [Side::Base, Side::Head].map(|side| {
            let range = LineRange::new(9, 9).unwrap();
            let path = path(at);
            Lines { side, path, range }.file_in(files)
        })
    }

    #[test]
    fn a_file_is_found_by_the_path_it_has_on_the_side_of_the_lines() {
        let renamed = FileStatus::Renamed {
            from: path("src/old.rs"),
        };
        let files = files(vec![
            change("src/a.rs", FileStatus::Modified),
            change("src/b.rs", FileStatus::Added),
            change("src/c.rs", FileStatus::Deleted),
            change("src/d.rs", renamed),
        ]);
        assert_eq!(found(&files, "src/a.rs"), [Some(0), Some(0)]);
        assert_eq!(found(&files, "src/b.rs"), [None, Some(1)]);
        // The head has no lines at this path, and that is seen when they are looked for.
        assert_eq!(found(&files, "src/c.rs"), [Some(2), Some(2)]);
        assert_eq!(found(&files, "src/d.rs"), [None, Some(3)]);
        assert_eq!(found(&files, "src/old.rs"), [Some(3), None]);
        for other in ["src/e.rs", "a.rs", "src", "src/A.rs", "src/a.rs.x"] {
            assert_eq!(found(&files, other), [None, None], "{other}");
        }
        assert_eq!(found(&[], "src/a.rs"), [None, None]);
    }

    #[test]
    fn a_path_that_two_files_have_is_that_of_the_one_on_the_side_of_the_lines() {
        let from = path("src/a.rs");
        let files = files(vec![
            change("src/a.rs", FileStatus::Added),
            change("src/b.rs", FileStatus::Renamed { from }),
        ]);
        assert_eq!(found(&files, "src/a.rs"), [Some(1), Some(0)]);
    }

    #[test]
    fn a_file_without_changed_lines_isnt_found() {
        let without =
            |at: &str, status, content| FileChange::new(path(at), status, content, vec![]).unwrap();
        let from = path("src/old.rs");
        let files = files(vec![
            without("src/a.rs", FileStatus::Modified, Content::Binary),
            without("src/b.rs", FileStatus::Renamed { from }, Content::Text),
            without("src/c.rs", FileStatus::Modified, Content::Text),
        ]);
        assert_eq!(files.len(), 3);
        for at in ["src/a.rs", "src/b.rs", "src/c.rs", "src/old.rs"] {
            assert_eq!(found(&files, at), [None, None], "{at}");
        }
    }
}

mod in_a_text {
    use super::*;

    type Stands = Result<Option<Characters>, AnnotationError>;

    fn stands(draft: AnnotationDraft, text: impl AsRef<[u8]>) -> Stands {
        Annotation::new(draft).unwrap().stands_in(text.as_ref())
    }

    /// Where this part is in the second of three lines.
    fn part_in(part: &str, line: impl AsRef<[u8]>) -> Stands {
        let draft = AnnotationDraft {
            first: 2,
            last: 2,
            ..of_part(part)
        };
        let text = [b"if spent\n", line.as_ref(), b"\nif spent"].concat();
        stands(draft, text)
    }

    fn at(first: usize, last: usize) -> Stands {
        Ok(Some(Characters { first, last }))
    }

    #[test]
    fn all_of_the_lines_have_to_be_there() {
        for (text, last) in [("a\nb\nc", 3), ("a\nb\nc\n", 3), ("\n\n", 2), ("a", 1)] {
            for first in 1..=last {
                assert_eq!(stands(of_lines(first, last), text), Ok(None), "{text:?}");
                let past = stands(of_lines(first, last + 1), text);
                assert_eq!(past, Err(AnnotationError::NotInStep), "{text:?}");
            }
            let after = stands(of_lines(last + 1, last + 1), text);
            assert_eq!(after, Err(AnnotationError::NotInStep), "{text:?}");
        }
        let nowhere = Err(AnnotationError::NotInStep);
        assert_eq!(stands(of_lines(1, 1), ""), nowhere);
        assert_eq!(stands(of_lines(u32::MAX - 19, u32::MAX), "a\n"), nowhere);
        // The line is looked for before the part.
        assert_eq!(stands(of_part("if spent"), "if spent\n"), nowhere);
    }

    #[test]
    fn a_part_is_told_by_its_characters_counted_from_1() {
        assert_eq!(part_in("if", "if spent {"), at(1, 2));
        assert_eq!(part_in("spent", "if spent {"), at(4, 8));
        assert_eq!(part_in("{", "if spent {"), at(10, 10));
        assert_eq!(part_in("if spent {", "if spent {"), at(1, 10));
        // Each of these has four bytes, and what a reader sees as one can be two characters.
        assert_eq!(part_in("a𝄞", "𝄞𝄞a𝄞"), at(3, 4));
        assert_eq!(part_in("\u{301}x", "e\u{301}x"), at(2, 3));
    }

    #[test]
    fn a_part_that_is_there_twice_or_not_at_all_is_refused() {
        let refused = Err(AnnotationError::PartNotOnce);
        for (part, line) in [
            ("spent", "if done {"),
            ("If", "if spent {"),
            ("if", "if a { if b"),
            ("a", "aa"),
            ("x", ""),
            // The two share a character.
            ("aa", "aaa"),
            ("𝄞a𝄞", "𝄞a𝄞a𝄞"),
            // It would go on in the next line.
            ("{\nif", "if spent {"),
            ("{\n", "if spent {"),
        ] {
            assert_eq!(part_in(part, line), refused, "{part:?} in {line:?}");
        }
    }

    /// As the lines of a Step are given out.
    #[test]
    fn a_line_keeps_its_carriage_return_and_has_a_mark_for_bytes_that_arent_text() {
        assert_eq!(part_in("{\r", "if {\r"), at(4, 5));
        assert_eq!(part_in("b", b"a\xffb"), at(3, 3));
        assert_eq!(part_in("\u{fffd}b", b"a\xffb"), at(2, 3));
        let twice = part_in("\u{fffd}", b"\xff\xff");
        assert_eq!(twice, Err(AnnotationError::PartNotOnce));
    }

    proptest! {
        #[test]
        fn a_part_stands_where_a_search_at_every_place_finds_it_once(
            line in "[ab𝄞\r]{1,12}", from in 0..12_usize, count in 1..4_usize,
        ) {
            let line: Vec<char> = line.chars().collect();
            let part: Vec<char> = line.iter().copied().cycle().skip(from).take(count).collect();
            prop_assume!(part.iter().any(|c| *c != '\r'));
            let places: Vec<_> = (0..line.len()).filter(|at| line[*at..].starts_with(&part)).collect();
            let expected = match places[..] {
                [only] => at(only + 1, only + count),
                _ => Err(AnnotationError::PartNotOnce),
            };
            let text = |chars: &[char]| chars.iter().collect::<String>();
            prop_assert_eq!(part_in(&text(&part), text(&line)), expected);
        }
    }
}

mod looked_at {
    use super::*;

    /// What ends a look but is no fault of an Annotation.
    #[derive(Debug, PartialEq)]
    enum Ended {
        Refused(WalkError),
        Unread,
    }

    impl From<WalkError> for Ended {
        fn from(error: WalkError) -> Self {
            Self::Refused(error)
        }
    }

    /// Checks these with a look that says this of them, and says which were looked at.
    fn check(
        text: &str,
        drafts: Vec<AnnotationDraft>,
        says: impl Fn(&str) -> Result<Result<(), AnnotationError>, Ended>,
    ) -> (Result<Narration, Ended>, Vec<String>) {
        let mut seen = vec![];
        let given = Narration::checked(text.to_owned(), drafts, "n", |one| {
            seen.push(one.words().to_owned());
            says(one.words())
        });
        (given, seen)
    }

    fn refused(number: usize, why: AnnotationError) -> Result<Narration, Ended> {
        Err(Ended::Refused(WalkError::Annotation { number, why }))
    }

    #[test]
    fn each_is_looked_at_once_in_order_and_the_narration_is_the_same() {
        let drafts = vec![draft("b"), draft("a"), draft("b")];
        let (given, seen) = check("Text.", drafts.clone(), |_| Ok(Ok(())));
        assert_eq!(given.unwrap(), narration(drafts).unwrap());
        assert_eq!(seen, ["b", "a", "b"]);
    }

    #[test]
    fn the_first_that_is_wrong_is_named_whatever_is_wrong_with_it() {
        let says = |words: &str| match words {
            "gone" => Ok(Err(AnnotationError::NotInStep)),
            "unread" => Err(Ended::Unread),
            _ => Ok(Ok(())),
        };
        let gone = || AnnotationError::NotInStep;
        // One of a wrong form is not looked at, and nothing after the first that is wrong.
        let drafts = vec![draft("a"), draft("gone"), draft("")];
        let expected = (refused(2, gone()), vec!["a".to_owned(), "gone".to_owned()]);
        assert_eq!(check("Text.", drafts, says), expected);
        let drafts = vec![draft("a"), draft(""), draft("gone")];
        let expected = (
            refused(2, AnnotationError::EmptyWords),
            vec!["a".to_owned()],
        );
        assert_eq!(check("Text.", drafts, says), expected);
        let drafts = vec![draft("unread"), draft("gone")];
        let expected = (Err(Ended::Unread), vec!["unread".to_owned()]);
        assert_eq!(check("Text.", drafts, says), expected);
    }

    #[test]
    fn none_is_looked_at_if_the_text_or_their_number_is_wrong() {
        let many = WalkError::TooManyAnnotations { annotations: 9 };
        for (text, count, why) in [(" ", 1, WalkError::EmptyNarration), ("Text.", 9, many)] {
            let expected = (Err(Ended::Refused(why)), vec![]);
            let given = check(text, vec![draft("a"); count], |_| Err(Ended::Unread));
            assert_eq!(given, expected);
        }
    }
}

mod security {
    use super::*;

    #[test]
    fn given_a_refused_annotation_then_the_refusal_holds_nothing_that_was_handed_in() {
        let secret = "s3cr3t";
        let of = |first, last, path: &str, part: Option<String>, words: String| AnnotationDraft {
            side: Side::Head,
            path: path.to_owned(),
            first,
            last,
            part,
            words,
        };
        let good = "s3cr3t/a.rs";
        let one = || secret.to_owned();
        let long = || secret.repeat(100);
        let drafts = [
            of(1, 1, good, Some(one()), long()),
            of(1, 1, good, Some(one()), String::new()),
            of(0, 1, good, Some(one()), one()),
            of(1, 90, good, Some(one()), one()),
            of(1, 1, "/s3cr3t", Some(one()), one()),
            of(1, 1, "../s3cr3t", Some(one()), one()),
            of(1, 2, good, Some(one()), one()),
            of(1, 1, good, Some(" ".to_owned()), one()),
            of(1, 1, good, Some(long()), one()),
        ];
        for given in drafts {
            let error = narration(vec![draft("a"), given.clone()]).unwrap_err();
            let (words, inside) = (error.to_string(), format!("{error:?}"));
            assert!(!words.contains(secret), "{words}");
            assert!(!inside.contains(secret), "{inside}");
            assert!(words.contains("Annotation 2"), "{words}");
        }
    }

    #[test]
    fn given_lines_or_a_part_that_arent_there_then_the_refusal_holds_no_text_and_no_number_of_them()
    {
        let one = |line| AnnotationDraft {
            path: "s3cr3t/a.rs".to_owned(),
            first: line,
            last: line,
            ..of_part("s3cr3t")
        };
        for (line, why) in [
            (7777, AnnotationError::NotInStep),
            (1, AnnotationError::PartNotOnce),
        ] {
            let given = Annotation::new(one(line)).unwrap();
            let error = given.stands_in(b"s3cr3t, s3cr3t").unwrap_err();
            assert_eq!(error, why);
            for words in [error.to_string(), format!("{error:?}")] {
                assert!(
                    !words.contains("s3cr3t") && !words.contains("7777"),
                    "{words}"
                );
            }
        }
    }
}

mod json {
    use super::*;

    const BEFORE: &str = r#"{"text":"Text.","by":"n","generated":true}"#;

    fn read(json: &str) -> Result<Narration, String> {
        serde_json::from_str(json).map_err(|error| error.to_string())
    }

    fn with(annotations: &str) -> String {
        format!(r#"{{"text":"Text.","by":"n","generated":true,"annotations":{annotations}}}"#)
    }

    #[test]
    fn the_stored_text_of_a_narration_with_annotations_never_changes() {
        let last = AnnotationDraft {
            side: Side::Base,
            path: "a b.rs".to_owned(),
            first: 1,
            last: 20,
            part: None,
            words: "Old.".to_owned(),
        };
        let narration = narration(vec![of_part("if \"x\""), last]).unwrap();
        let json = with(concat!(
            r#"[{"side":"head","path":"src/calls.rs","first":148,"last":148,"part":"if \"x\"","words":"Why."},"#,
            r#"{"side":"base","path":"a b.rs","first":1,"last":20,"part":null,"words":"Old."}]"#
        ));
        assert_eq!(serde_json::to_string(&narration).unwrap(), json);
        assert_eq!(read(&json), Ok(narration));
    }

    #[test]
    fn one_that_was_stored_before_there_were_any_has_none_and_is_written_the_same() {
        let old = read(BEFORE).unwrap();
        assert_eq!(old.annotations(), []);
        assert_eq!(serde_json::to_string(&old).unwrap(), BEFORE);
        assert_eq!(read(&with("[]")), Ok(old));
    }

    #[test]
    fn json_that_breaks_a_rule_is_refused() {
        let one = |fields: &str| with(&format!("[{{{fields}}}]"));
        let whole = r#""side":"head","path":"a","first":1,"last":1,"part":null,"words":"a""#;
        assert!(read(&one(whole)).is_ok());
        let changed = |from: &str, to: &str| {
            assert!(whole.contains(from), "{from}");
            read(&one(&whole.replace(from, to))).unwrap_err()
        };
        for (from, to, why) in [
            (
                r#""words":"a""#,
                r#""words":" ""#,
                "Annotation 1: its words",
            ),
            (
                r#""first":1"#,
                r#""first":0"#,
                "Annotation 1: it has no lines",
            ),
            (
                r#""last":1"#,
                r#""last":21"#,
                "Annotation 1: it has 21 lines",
            ),
            (
                r#""path":"a""#,
                r#""path":"/a""#,
                "Annotation 1: no File can have its path",
            ),
            (r#""part":null"#, r#""part":"""#, "Annotation 1: its part"),
            (r#""part":null,"#, "", "missing field `part`"),
            (r#""side":"head""#, r#""side":"both""#, "unknown variant"),
            (r#""first":1"#, r#""first":-1"#, "invalid value"),
        ] {
            let error = changed(from, to);
            assert!(error.contains(why), "{to}: {error}");
        }
        let nine = vec![format!("{{{whole}}}"); 9].join(",");
        let error = read(&with(&format!("[{nine}]"))).unwrap_err();
        assert!(error.contains("9 Annotations"), "{error}");
        assert!(read(&with("null")).unwrap_err().contains("invalid type"));
    }

    fn any_text(most: usize) -> impl Strategy<Value = String> {
        // One that can be seen, so that it isn't refused.
        proptest::collection::vec(any::<char>(), 0..most)
            .prop_map(|rest| "x".chars().chain(rest).collect())
    }

    fn any_draft() -> impl Strategy<Value = AnnotationDraft> {
        let side = prop_oneof![Just(Side::Base), Just(Side::Head)];
        let part = proptest::option::of(any_text(200));
        (side, 1..=u32::MAX - 19, 0..20_u32, part, any_text(300)).prop_map(
            |(side, first, more, part, words)| AnnotationDraft {
                side,
                path: "a/b.rs".to_owned(),
                first,
                last: if part.is_some() { first } else { first + more },
                part,
                words,
            },
        )
    }

    proptest! {
        #[test]
        fn any_annotations_are_read_back_equal(
            drafts in proptest::collection::vec(any_draft(), 0..=8)
        ) {
            let narration = narration(drafts).unwrap();
            let json = serde_json::to_string(&narration).unwrap();
            prop_assert_eq!(read(&json), Ok(narration));
        }
    }
}

mod in_a_walkthrough {
    use super::*;

    const NOW: EventTime = EventTime::from_millis(7);

    fn opened(last: u32) -> Event {
        let hunk = Hunk::new(None, Some(LineRange::new(1, last).unwrap())).unwrap();
        let file = StepFile::new(RepoPath::new("x").unwrap(), None, vec![hunk]).unwrap();
        let step = OpenedStep {
            key: StepKey::parse("tests").unwrap(),
            contents: StepContents::new(vec![file]).unwrap(),
        };
        Event {
            at: NOW,
            kind: EventKind::Opened(OpenedSteps::new(vec![step]).unwrap()),
        }
    }

    fn explain(text: &str, annotations: Vec<AnnotationDraft>) -> Command {
        Command::SetNarration {
            step: StepNumber::FIRST,
            text: text.to_owned(),
            annotations,
            by: "n".to_owned(),
        }
    }

    fn after(walk: &Walkthrough, command: Command) -> Walkthrough {
        walk.with(&walk.command(command, NOW).unwrap())
    }

    /// The text, and the words of each Annotation.
    fn told(walk: &Walkthrough) -> Option<(&str, Vec<&str>)> {
        let narration = walk.steps()[0].narration()?;
        let words = narration.annotations().iter().map(Annotation::words);
        Some((narration.text(), words.collect()))
    }

    #[test]
    fn a_new_narration_replaces_the_text_and_all_annotations() {
        let walk = Walkthrough::fold([&opened(3)]).unwrap();
        let first = after(&walk, explain("one", vec![draft("a"), draft("b")]));
        assert_eq!(told(&first), Some(("one", vec!["a", "b"])));
        let second = after(&first, explain("one", vec![draft("c")]));
        assert_eq!(told(&second), Some(("one", vec!["c"])));
        let third = after(&second, explain("one", vec![]));
        assert_eq!(told(&third), Some(("one", vec![])));
    }

    #[test]
    fn one_event_has_both_and_a_refused_annotation_gives_none() {
        let walk = Walkthrough::fold([&opened(3)]).unwrap();
        let event = walk
            .command(explain("Text.", vec![draft("a")]), NOW)
            .unwrap();
        let expected = EventKind::NarrationSet {
            key: StepKey::parse("tests").unwrap(),
            narration: narration(vec![draft("a")]).unwrap(),
        };
        assert_eq!(event.kind, expected);

        let refused = walk.command(explain("Text.", vec![draft("a"), draft("")]), NOW);
        let why = AnnotationError::EmptyWords;
        assert_eq!(refused, Err(WalkError::Annotation { number: 2, why }));
        // The Step is looked at before all of it.
        let two = StepNumber::new(2).unwrap();
        let unknown = Command::SetNarration {
            step: two,
            text: String::new(),
            annotations: vec![draft("")],
            by: String::new(),
        };
        assert_eq!(walk.command(unknown, NOW), Err(WalkError::UnknownStep(two)));
    }

    #[test]
    fn they_are_kept_while_the_step_holds_the_same_and_go_with_the_narration() {
        let walk = Walkthrough::fold([&opened(3)]).unwrap();
        let walk = after(&walk, explain("one", vec![draft("a")]));
        assert_eq!(told(&walk.with(&opened(3))), Some(("one", vec!["a"])));
        assert_eq!(told(&walk.with(&opened(4))), None);
    }
}
