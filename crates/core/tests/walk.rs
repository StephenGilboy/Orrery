//! Where you are in a Pull request, what you have marked and what was explained, as events and what they add up to.
#![cfg(test)]

use core_rules::change::kinds::KindRules;
use core_rules::model::{
    BlobId, CommitId, Content, Diff, FileChange, FileEntry, FileStatus, Hunk, LineCount, LineRange,
    Packages, PullRequestId, RepoPath, Side, Snapshot, StepContents, StepFile, StepKey,
};
use core_rules::steps::{StepNumber, steps_of};
use core_rules::walk::Command::{ClearUnderstood, MoveMarker, SetUnderstood};
use core_rules::walk::{
    AnnotationDraft, Command, Event, EventKind, EventTime, MapPlace, Narration, NarratorName,
    OpenedStep, OpenedSteps, Progress, Tour, View, WalkError, Walkthrough,
};
use proptest::prelude::*;

/// A Step's key, by its text.
fn key(text: &str) -> StepKey {
    StepKey::parse(text).unwrap()
}

/// What a Step holds, written as its Files with a `+` between them. `x@3` is a File x with one
/// Hunk that adds lines 1 to 3, and `x` one with no Hunks.
fn contents(written: &str) -> StepContents {
    let files = written.split('+').map(|file| {
        let (name, last) = file.split_once('@').unzip();
        let hunk = last.map(|last| {
            let added = LineRange::new(1, last.parse().unwrap()).unwrap();
            Hunk::new(None, Some(added)).unwrap()
        });
        let path = RepoPath::new(name.unwrap_or(file)).unwrap();
        StepFile::new(path, None, hunk.into_iter().collect()).unwrap()
    });
    StepContents::new(files.collect()).unwrap()
}

fn step_of(at: &str, holds: &str) -> OpenedStep {
    OpenedStep {
        key: key(at),
        contents: contents(holds),
    }
}

/// Steps written as `key=contents`, in order.
fn steps(written: &[&str]) -> OpenedSteps {
    let steps = written.iter().map(|step| {
        let (at, holds) = step.split_once('=').unwrap();
        step_of(at, holds)
    });
    OpenedSteps::new(steps.collect()).unwrap()
}

/// The time counts for nothing in the state, so most tests have one time.
const NOW: EventTime = EventTime::from_millis(1_766_620_800_000);

fn opened(written: &[&str]) -> Event {
    now(EventKind::Opened(steps(written)))
}

fn now(kind: EventKind) -> Event {
    Event { at: NOW, kind }
}

fn number(number: u32) -> StepNumber {
    StepNumber::new(number).unwrap()
}

/// The code of one Package, the tests and the paper trail.
const THREE: [&str; 3] = ["code:a=x", "tests=y", "paper-trail=z"];

/// What the window would show: a row for each Step with its number, key and File, `>` at the
/// Marker, `*` if it is Understood, and its Narration with who wrote it. Then the progress.
fn told(walk: &Walkthrough) -> Vec<String> {
    let rows = walk.steps().iter().map(|step| {
        let marker = if step.number() == walk.marker() {
            ">"
        } else {
            " "
        };
        let mark = if step.understood() { "*" } else { " " };
        let file = step.contents().files()[0].path();
        let narration = step.narration().map(|narration| {
            let by = narration.by().map_or("no name", NarratorName::as_str);
            format!(" \"{}\" by {by}", narration.text())
        });
        let narration = narration.unwrap_or_default();
        format!(
            "{marker}{mark}{} {}={file}{narration}",
            step.number(),
            step.key()
        )
    });
    let Progress { understood, steps } = walk.progress();
    rows.chain([format!("{understood} of {steps}")]).collect()
}

fn narrated(at: &str, text: &str) -> EventKind {
    EventKind::NarrationSet {
        key: key(at),
        narration: Narration::new(text.to_owned(), "n").unwrap(),
    }
}

/// The command that explains a Step.
fn narrate(step: u32, text: &str, by: &str) -> Command {
    Command::SetNarration {
        step: number(step),
        text: text.to_owned(),
        annotations: vec![],
        by: by.to_owned(),
    }
}

fn annotation() -> AnnotationDraft {
    AnnotationDraft {
        side: Side::Head,
        path: "x".to_owned(),
        first: 1,
        last: 1,
        part: None,
        words: "a".to_owned(),
    }
}

/// Views of the System with these words.
fn views(words: &[&str]) -> Vec<View> {
    let place = MapPlace::parse("system:").unwrap();
    let view =
        |words: &&str| View::new(place.clone(), Side::Head, vec![], (*words).to_owned()).unwrap();
    words.iter().map(view).collect()
}

/// The Tour of those Views, by `n`.
fn tour(words: &[&str]) -> Tour {
    Tour::new(views(words), "n").unwrap()
}

/// The command that sets it.
fn set_tour(words: &[&str]) -> Command {
    Command::SetTour {
        views: views(words),
        by: "n".to_owned(),
    }
}

/// A Walkthrough of these Steps, after the commands.
fn after(written: &[&str], commands: &[Command]) -> Walkthrough {
    let start = Walkthrough::fold(&[opened(written)]).unwrap();
    commands.iter().fold(start, |walk, command| {
        walk.with(&walk.command(command.clone(), NOW).unwrap())
    })
}

mod opening {
    use super::*;

    #[test]
    fn opened_alone_puts_the_marker_on_step_1_with_nothing_understood() {
        let walk = after(&THREE, &[]);
        let rows = ["> 1 code:a=x", "  2 tests=y", "  3 paper-trail=z", "0 of 3"];
        assert_eq!(told(&walk), rows);
    }

    #[test]
    fn no_steps_and_a_key_twice_are_refused() {
        assert_eq!(OpenedSteps::new(vec![]), Err(WalkError::NoSteps));
        let twice = ["code:b", "tests", "code:a", "tests"].map(|at| step_of(at, at));
        assert_eq!(
            OpenedSteps::new(twice.to_vec()),
            Err(WalkError::StepTwice(key("tests")))
        );
    }

    #[test]
    fn the_steps_of_a_pull_request_are_opened_in_their_order() {
        let commit = |digit: &str| CommitId::new(&digit.repeat(40)).unwrap();
        let ends = PullRequestId {
            base: commit("b"),
            head: commit("e"),
        };
        let paths = ["README.md", "a.rs"].map(|at| RepoPath::new(at).unwrap());
        let gone = paths.clone().map(|path| {
            FileChange::new(path, FileStatus::Deleted, Content::Binary, vec![]).unwrap()
        });
        let files = paths.map(|path| {
            let blob = BlobId::new(&"c".repeat(40)).unwrap();
            FileEntry::new(path, blob, Content::Binary, LineCount::new(0)).unwrap()
        });
        let snapshot = |commit: &CommitId, files| {
            let packages = Packages::new(vec![]).unwrap();
            Snapshot::new(commit.clone(), packages, files, vec![], vec![]).unwrap()
        };
        let base = snapshot(&ends.base, files.to_vec());
        let head = snapshot(&ends.head, vec![]);
        let diff = Diff::new(ends, gone.to_vec(), vec![]).unwrap();
        let steps = steps_of(&base, &head, &diff, &KindRules::default()).unwrap();
        assert_eq!(
            OpenedSteps::from(&steps),
            super::steps(&["code:=a.rs", "paper-trail=README.md"])
        );
    }

    #[test]
    fn a_new_step_before_yours_leaves_the_marker_and_the_mark_on_the_step_that_had_them() {
        let walk = after(&THREE, &[MoveMarker(number(2)), SetUnderstood(number(2))]);
        let walk = walk.with(&opened(&[
            "code:a=x",
            "code:b=w",
            "tests=y",
            "paper-trail=z",
        ]));
        assert_eq!(
            told(&walk),
            [
                "  1 code:a=x",
                "  2 code:b=w",
                ">*3 tests=y",
                "  4 paper-trail=z",
                "1 of 4"
            ]
        );
    }

    #[test]
    fn a_step_with_other_contents_loses_its_mark_for_good_and_keeps_the_marker() {
        let both = [
            MoveMarker(number(2)),
            SetUnderstood(number(1)),
            SetUnderstood(number(2)),
        ];
        let walk = after(&THREE, &both);
        let changed = walk.with(&opened(&["code:a=x", "tests=other", "paper-trail=z"]));
        assert_eq!(
            told(&changed),
            [
                " *1 code:a=x",
                "> 2 tests=other",
                "  3 paper-trail=z",
                "1 of 3"
            ]
        );
        assert_eq!(
            told(&changed.with(&opened(&THREE))),
            [" *1 code:a=x", "> 2 tests=y", "  3 paper-trail=z", "1 of 3"]
        );
    }

    #[test]
    fn a_step_with_the_same_files_and_another_hunk_in_any_of_them_is_not_the_same() {
        let one = ["tests=x@3", "tests=x@3+y@5"];
        let other = [
            ["tests=x@4", "tests=x", "tests=x@3+y"],
            ["tests=x@3+y@6", "tests=x@3", "tests=x@4+y@5"],
        ];
        for (before, others) in one.iter().zip(other) {
            let walk = after(&[before], &[SetUnderstood(number(1))]);
            for now in others {
                assert!(!walk.has_steps(&steps(&[now])), "{before} {now}");
                let changed = walk.with(&opened(&[now]));
                assert!(!changed.steps()[0].understood(), "{before} {now}");
                let back = changed.with(&opened(&[before]));
                assert!(!back.steps()[0].understood(), "{before} {now}");
            }
            assert!(walk.with(&opened(&[before])).steps()[0].understood());
        }
    }

    #[test]
    fn a_step_that_is_gone_loses_its_mark_for_good_and_the_marker_goes_to_step_1() {
        let walk = after(&THREE, &[MoveMarker(number(2)), SetUnderstood(number(2))]);
        let gone = walk.with(&opened(&["code:a=x", "paper-trail=z"]));
        assert_eq!(told(&gone), ["> 1 code:a=x", "  2 paper-trail=z", "0 of 2"]);
        assert_eq!(told(&gone.with(&opened(&THREE))), told(&after(&THREE, &[])));
    }

    #[test]
    fn a_mark_follows_the_key_and_not_the_contents() {
        let walk = after(&["code:a=x", "code:b=y"], &[SetUnderstood(number(1))]);
        let swapped = walk.with(&opened(&["code:a=y", "code:b=x"]));
        assert_eq!(told(&swapped), ["> 1 code:a=y", "  2 code:b=x", "0 of 2"]);
    }

    #[test]
    fn the_same_steps_in_another_order_keep_marks_and_marker() {
        let walk = after(&["code:a=x", "code:b=y"], &[SetUnderstood(number(1))]);
        let turned = walk.with(&opened(&["code:b=y", "code:a=x"]));
        assert_eq!(told(&turned), ["  1 code:b=y", ">*2 code:a=x", "1 of 2"]);
    }

    #[test]
    fn the_same_opened_again_changes_nothing() {
        let walk = after(&THREE, &[MoveMarker(number(3)), SetUnderstood(number(2))]);
        assert_eq!(walk.with(&opened(&THREE)), walk);
    }

    #[test]
    fn opened_for_the_first_time_there_is_an_event_to_add_and_nothing_before_it_counts() {
        let first = opened(&THREE);
        let early = now(EventKind::UnderstoodSet(key("tests")));
        for before in [vec![], vec![early]] {
            let (walk, event) = Walkthrough::open(&before, &steps(&THREE), NOW);
            assert_eq!(event.as_ref(), Some(&first));
            assert_eq!(told(&walk), told(&after(&THREE, &[])));
        }
    }

    #[test]
    fn opened_again_with_the_same_steps_it_is_as_it_was_with_nothing_to_add() {
        let mark = now(EventKind::UnderstoodSet(key("tests")));
        let events = [opened(&THREE), mark];
        let given = Walkthrough::open(&events, &steps(&THREE), NOW);
        assert_eq!(given, (Walkthrough::fold(&events).unwrap(), None));
        assert!(given.0.step(number(2)).unwrap().understood());
    }

    #[test]
    fn opened_with_other_steps_it_is_what_the_events_give_with_the_one_to_add() {
        let marks = ["tests", "paper-trail"].map(|at| now(EventKind::UnderstoodSet(key(at))));
        let mut events = [vec![opened(&THREE)], marks.to_vec()].concat();
        let other = ["code:a=x", "tests=other", "paper-trail=z"];
        let at = EventTime::from_millis(-5);
        let (walk, event) = Walkthrough::open(&events, &steps(&other), at);
        let kind = EventKind::Opened(steps(&other));
        assert_eq!(event, Some(Event { at, kind }));
        events.extend(event);
        assert_eq!(Some(&walk), Walkthrough::fold(&events).as_ref());
        let rows = [
            "> 1 code:a=x",
            "  2 tests=other",
            " *3 paper-trail=z",
            "1 of 3",
        ];
        assert_eq!(told(&walk), rows);
    }

    #[test]
    fn only_the_same_keys_in_the_same_order_with_the_same_contents_are_the_steps_that_are_open() {
        let walk = after(&THREE, &[MoveMarker(number(3)), SetUnderstood(number(2))]);
        assert!(walk.has_steps(&steps(&THREE)));
        let others: [&[&str]; 5] = [
            &["tests=y", "code:a=x", "paper-trail=z"],
            &["code:a=x", "tests=y"],
            &["code:a=x", "tests=y", "paper-trail=z", "code:b=w"],
            &["code:a=x", "tests=other", "paper-trail=z"],
            &["code:b=x", "tests=y", "paper-trail=z"],
        ];
        for other in others {
            assert!(!walk.has_steps(&steps(other)), "{other:?}");
        }
    }
}

mod commands {
    use super::*;

    #[test]
    fn only_a_move_of_the_marker_may_go_unkept() {
        let tests = || key("tests");
        let may = |kind| now(kind).may_go_unkept();
        assert!(may(EventKind::MarkerMoved(tests())));
        assert!(!may(EventKind::UnderstoodSet(tests())));
        assert!(!may(EventKind::UnderstoodCleared(tests())));
        assert!(!may(narrated("tests", "why")));
        assert!(!may(EventKind::TourSet(tour(&["a"]))));
        assert!(!opened(&THREE).may_go_unkept());
    }

    #[test]
    fn the_marker_moved_to_2_and_step_1_understood_give_both_and_progress_1_of_3() {
        let walk = after(&THREE, &[MoveMarker(number(2)), SetUnderstood(number(1))]);
        assert_eq!(
            told(&walk),
            [" *1 code:a=x", "> 2 tests=y", "  3 paper-trail=z", "1 of 3"]
        );
        assert_eq!(walk.marker(), number(2));
        assert_eq!(walk.step(number(2)), Some(&walk.steps()[1]));
        assert_eq!(walk.step(number(4)), None);
    }

    #[test]
    fn a_command_gives_an_event_with_its_time_and_the_key_of_its_step() {
        let walk = after(&THREE, &[]);
        let at = EventTime::from_millis(-5);
        let of_step_3 = [
            (
                MoveMarker(number(3)),
                EventKind::MarkerMoved(key("paper-trail")),
            ),
            (
                SetUnderstood(number(3)),
                EventKind::UnderstoodSet(key("paper-trail")),
            ),
            (
                ClearUnderstood(number(3)),
                EventKind::UnderstoodCleared(key("paper-trail")),
            ),
        ];
        for (command, kind) in of_step_3 {
            let event = walk.command(command, at).unwrap();
            assert_eq!(event, Event { at, kind });
            assert_eq!(event.at.millis(), -5);
        }
    }

    #[test]
    fn a_command_for_a_step_that_does_not_exist_is_refused_and_changes_nothing() {
        let walk = after(&THREE, &[MoveMarker(number(2)), SetUnderstood(number(3))]);
        let before = walk.clone();
        for past in [4, u32::MAX].map(number) {
            for command in [
                MoveMarker(past),
                SetUnderstood(past),
                ClearUnderstood(past),
                narrate(past.get(), "text", "n"),
                // The Step is looked for before the text is.
                narrate(past.get(), "", "n"),
            ] {
                assert_eq!(
                    walk.command(command, NOW),
                    Err(WalkError::UnknownStep(past))
                );
            }
        }
        assert_eq!(walk, before);
    }

    #[test]
    fn understood_twice_equals_once_and_clearing_removes_that_mark_alone() {
        let once = after(
            &THREE,
            &[SetUnderstood(number(1)), SetUnderstood(number(2))],
        );
        let twice = after(
            &THREE,
            &[
                SetUnderstood(number(1)),
                SetUnderstood(number(2)),
                SetUnderstood(number(2)),
            ],
        );
        assert_eq!(once, twice);
        let clear = once.command(ClearUnderstood(number(2)), NOW).unwrap();
        let cleared = once.with(&clear);
        assert_eq!(cleared, after(&THREE, &[SetUnderstood(number(1))]));
        assert_eq!(cleared.with(&clear), cleared);
    }
}

mod narration {
    use super::*;

    fn refusal(text: &str) -> WalkError {
        let walk = after(&THREE, &[narrate(1, "before", "n")]);
        walk.command(narrate(1, text, "n"), NOW).unwrap_err()
    }

    fn by(name: &str) -> Option<String> {
        let walk = after(&THREE, &[narrate(1, "text", name)]);
        let by = walk.steps()[0].narration().unwrap().by();
        by.map(|by| by.as_str().to_owned())
    }

    #[test]
    fn it_stands_on_its_step_with_who_wrote_it_and_leaves_the_marker_and_the_marks() {
        let before = [
            MoveMarker(number(3)),
            SetUnderstood(number(1)),
            SetUnderstood(number(2)),
        ];
        let walk = after(&THREE, &before);
        let set = walk.command(narrate(2, "Why.", "client"), NOW).unwrap();
        let narration = Narration::new("Why.".to_owned(), "client").unwrap();
        assert!(narration.is_generated());
        assert_eq!(
            set.kind,
            EventKind::NarrationSet {
                key: key("tests"),
                narration
            }
        );
        assert_eq!(
            told(&walk.with(&set)),
            [
                " *1 code:a=x",
                " *2 tests=y \"Why.\" by client",
                "> 3 paper-trail=z",
                "2 of 3"
            ]
        );
    }

    #[test]
    fn a_second_one_takes_the_place_of_the_first_on_its_step_alone() {
        let both = [narrate(1, "one", "n"), narrate(2, "two", "n")];
        let walk = after(&THREE, &both);
        let set = walk.command(narrate(1, "new", "other"), NOW).unwrap();
        let once = walk.with(&set);
        assert_eq!(
            told(&once),
            [
                "> 1 code:a=x \"new\" by other",
                "  2 tests=y \"two\" by n",
                "  3 paper-trail=z",
                "0 of 3"
            ]
        );
        assert_eq!(once.with(&set), once);
    }

    #[test]
    fn marks_and_the_marker_leave_it_as_it_was() {
        let walk = after(
            &THREE,
            &[
                narrate(1, "one", "n"),
                SetUnderstood(number(1)),
                ClearUnderstood(number(1)),
                MoveMarker(number(2)),
            ],
        );
        assert_eq!(told(&walk)[0], "  1 code:a=x \"one\" by n");
    }

    #[test]
    fn it_moves_with_its_step_and_is_gone_for_good_once_the_step_holds_something_else() {
        let walk = after(&THREE, &[narrate(2, "why", "n")]);
        let moved = walk.with(&opened(&["code:a=x", "code:b=w", "tests=y"]));
        assert_eq!(told(&moved)[2], "  3 tests=y \"why\" by n");
        for other in [&["code:a=x", "tests=y@3"][..], &["code:a=x"]] {
            let changed = walk.with(&opened(other));
            assert!(
                changed
                    .steps()
                    .iter()
                    .all(|step| step.narration().is_none())
            );
            assert_eq!(changed.with(&opened(&THREE)), after(&THREE, &[]));
        }
    }

    #[test]
    fn up_to_4000_characters_are_kept_as_they_were_given_and_one_more_is_refused() {
        // One letter of one byte and one of four.
        for letter in ["a", "𝄞"] {
            let most = letter.repeat(4000);
            let walk = after(&THREE, &[narrate(1, &most, "n")]);
            assert_eq!(walk.steps()[0].narration().unwrap().text(), most);
            let over = refusal(&letter.repeat(4001));
            assert_eq!(over, WalkError::NarrationTooLong { characters: 4001 });
            assert!(!over.to_string().contains(letter.repeat(2).as_str()));
        }
        // Blanks at its end count too.
        let trailing = format!("a{}", " ".repeat(4000));
        assert_eq!(
            refusal(&trailing),
            WalkError::NarrationTooLong { characters: 4001 }
        );
        let text = " 'q\"; drop\r\n<b>[x](y)</b>\u{0}\u{202e} ";
        let walk = after(&THREE, &[narrate(1, text, "n")]);
        assert_eq!(walk.steps()[0].narration().unwrap().text(), text);
    }

    #[test]
    fn empty_or_only_blanks_is_refused_however_long() {
        let long = " ".repeat(4001);
        for blank in [
            "",
            " ",
            "\n\t\u{a0}\u{2028}",
            "\u{0}\u{7f}",
            "\u{9f}",
            &long,
        ] {
            assert_eq!(refusal(blank), WalkError::EmptyNarration, "{blank:?}");
        }
        for seen in [" .", "\u{202e}"] {
            let walk = after(&THREE, &[narrate(1, seen, "n")]);
            assert_eq!(walk.steps()[0].narration().unwrap().text(), seen);
        }
    }

    #[test]
    fn the_name_of_the_writer_is_cut_to_100_characters() {
        assert_eq!(by(" local agent "), Some(" local agent ".to_owned()));
        let long = format!("{}bc", "é".repeat(99));
        assert_eq!(by(&long), Some(format!("{}b", "é".repeat(99))));
    }

    #[test]
    fn control_characters_are_left_out_of_the_name_before_it_is_cut() {
        let bidi = "\u{61c}\u{200e}\u{200f}\u{202a}\u{202b}\u{202c}\u{202d}\u{202e}\
                    \u{2066}\u{2067}\u{2068}\u{2069}";
        let controls = format!("\0\n\r\t\u{1b}\u{7f}\u{85}\u{9f}\u{2028}\u{2029}{bidi}");
        for control in controls.chars() {
            assert_eq!(
                by(&format!("a{control}b")),
                Some("ab".to_owned()),
                "{control:?}"
            );
        }
        let first = format!("{}name", "\n".repeat(100));
        assert_eq!(by(&first), Some("name".to_owned()));
        // Neighbours of the ranges, which show or join letters.
        let near = "a\u{200b}\u{2010}\u{2027}\u{61d}\u{200d}\u{202f}\u{2065}\u{206a}\u{61b}";
        assert_eq!(by(near), Some(near.to_owned()));
    }

    #[test]
    fn a_name_of_which_nothing_can_be_seen_is_no_name() {
        let late = format!("{}name", " ".repeat(100));
        for name in ["", "  ", "\n\u{202e}", &late] {
            assert_eq!(by(name), None, "{name:?}");
        }
    }
}

mod tours {
    use super::*;

    #[test]
    fn without_one_there_is_none() {
        assert_eq!(after(&THREE, &[]).tour(), None);
    }

    #[test]
    fn setting_one_gives_one_event_with_its_time_and_leaves_marker_marks_and_narrations() {
        let before = [
            MoveMarker(number(2)),
            SetUnderstood(number(1)),
            narrate(3, "why", "n"),
        ];
        let walk = after(&THREE, &before);
        let at = EventTime::from_millis(-5);
        let event = walk.command(set_tour(&["a", "b"]), at).unwrap();
        let kind = EventKind::TourSet(tour(&["a", "b"]));
        assert_eq!(event, Event { at, kind });
        let toured = walk.with(&event);
        assert_eq!(toured.tour(), Some(&tour(&["a", "b"])));
        assert_eq!(told(&toured), told(&walk));
        assert_ne!(toured, walk);
    }

    #[test]
    fn the_newest_counts_and_the_same_one_twice_is_as_once() {
        let once = after(&THREE, &[set_tour(&["a"])]);
        assert_eq!(after(&THREE, &[set_tour(&["a"]), set_tour(&["a"])]), once);
        let newer = after(&THREE, &[set_tour(&["a", "b"]), set_tour(&["c"])]);
        assert_eq!(newer.tour(), Some(&tour(&["c"])));
        assert_eq!(newer, after(&THREE, &[set_tour(&["c"])]));
    }

    #[test]
    fn no_other_command_changes_it() {
        let others = [
            set_tour(&["a"]),
            MoveMarker(number(2)),
            SetUnderstood(number(1)),
            ClearUnderstood(number(1)),
            narrate(1, "why", "n"),
        ];
        assert_eq!(after(&THREE, &others).tour(), Some(&tour(&["a"])));
    }

    #[test]
    fn one_of_no_views_or_too_many_is_refused_with_its_own_error() {
        let walk = after(&THREE, &[set_tour(&["a"])]);
        let refusal = |words: &[&str]| walk.command(set_tour(words), NOW).unwrap_err();
        assert_eq!(refusal(&[]), WalkError::NoViews);
        assert_eq!(refusal(&["a"; 21]), WalkError::TooManyViews { views: 21 });
    }

    #[test]
    fn opened_again_with_the_same_or_other_steps_it_stays() {
        let walk = after(&THREE, &[set_tour(&["a"])]);
        for steps in [&THREE[..], &["code:a=other", "tests=y"], &["code:b=w"]] {
            let again = walk.with(&opened(steps));
            assert_eq!(again.tour(), Some(&tour(&["a"])), "{steps:?}");
        }
        let set = now(EventKind::TourSet(tour(&["a"])));
        let events = [opened(&THREE), set];
        for written in [&THREE[..], &["code:b=w"]] {
            let (walk, _) = Walkthrough::open(&events, &steps(written), NOW);
            assert_eq!(walk.tour(), Some(&tour(&["a"])), "{written:?}");
        }
    }

    #[test]
    fn before_the_first_opened_it_counts_for_nothing() {
        let events = [now(EventKind::TourSet(tour(&["a"]))), opened(&THREE)];
        assert_eq!(Walkthrough::fold(&events[..1]), None);
        assert_eq!(Walkthrough::fold(&events), Some(after(&THREE, &[])));
        let (walk, _) = Walkthrough::open(&events[..1], &steps(&THREE), NOW);
        assert_eq!(walk.tour(), None);
    }
}

mod events_that_do_not_fit {
    use super::*;

    /// Events that name a Step by its key, whether it is there or not.
    fn naming(at: &str) -> [Event; 4] {
        [
            EventKind::MarkerMoved(key(at)),
            EventKind::UnderstoodSet(key(at)),
            EventKind::UnderstoodCleared(key(at)),
            narrated(at, "text"),
        ]
        .map(now)
    }

    #[test]
    fn before_the_first_opened_there_is_no_walkthrough_and_nothing_counts() {
        assert_eq!(Walkthrough::fold(&[]), None);
        let mut events = naming("tests").to_vec();
        assert_eq!(Walkthrough::fold(&events), None);
        events.push(opened(&THREE));
        assert_eq!(Walkthrough::fold(&events), Some(after(&THREE, &[])));
    }

    #[test]
    fn an_event_for_a_step_that_is_not_there_gives_no_mark_and_sends_the_marker_to_step_1() {
        let walk = after(&THREE, &[MoveMarker(number(2)), SetUnderstood(number(2))]);
        let [moved, set, cleared, narrated] = naming("code:gone");
        assert_eq!(walk.with(&set), walk);
        assert_eq!(walk.with(&cleared), walk);
        assert_eq!(walk.with(&narrated), walk);
        assert_eq!(
            told(&walk.with(&moved)),
            ["> 1 code:a=x", " *2 tests=y", "  3 paper-trail=z", "1 of 3"]
        );
        let back = opened(&["code:a=x", "tests=y", "paper-trail=z", "code:gone=g"]);
        let back = walk.with(&set).with(&narrated).with(&back);
        assert_eq!(back.steps()[3].narration(), None);
        assert_eq!(
            back.progress(),
            Progress {
                understood: 1,
                steps: 4
            }
        );
    }
}

mod what_the_store_needs {
    use super::*;

    /// Reads the JSON back as an event, or gives the refusal.
    fn read(json: &str) -> Result<Event, String> {
        serde_json::from_str(json).map_err(|error| error.to_string())
    }

    fn refused(kind: &str, reason: &str) {
        let error = read(&format!(r#"{{"at":1,"kind":{kind}}}"#)).unwrap_err();
        assert!(error.contains(reason), "{kind}: {error}");
    }

    #[test]
    fn the_stored_json_of_each_kind_of_event_never_changes() {
        let narrated = |by: &str| EventKind::NarrationSet {
            key: key("tests"),
            narration: Narration::new("Why.".to_owned(), by).unwrap(),
        };
        let stored = [
            (
                EventKind::Opened(steps(&["code:a=x", "paper-trail=y@3"])),
                r#"{"Opened":[{"key":"code:a","contents":[{"path":"x","old_path":null,"hunks":[]}]},{"key":"paper-trail","contents":[{"path":"y","old_path":null,"hunks":[{"old":null,"new":{"first":1,"last":3}}]}]}]}"#,
            ),
            (
                EventKind::MarkerMoved(key("code:")),
                r#"{"MarkerMoved":"code:"}"#,
            ),
            (
                EventKind::UnderstoodSet(key("code:a")),
                r#"{"UnderstoodSet":"code:a"}"#,
            ),
            (
                EventKind::UnderstoodCleared(key("tests")),
                r#"{"UnderstoodCleared":"tests"}"#,
            ),
            (
                narrated("client"),
                r#"{"NarrationSet":{"key":"tests","narration":{"text":"Why.","by":"client","generated":true}}}"#,
            ),
            (
                narrated(""),
                r#"{"NarrationSet":{"key":"tests","narration":{"text":"Why.","by":null,"generated":true}}}"#,
            ),
            (
                EventKind::TourSet(tour(&["Why."])),
                r#"{"TourSet":{"views":[{"place":"system:","side":"head","lit":[],"words":"Why."}],"by":"n","generated":true}}"#,
            ),
        ];
        for (kind, json) in stored {
            let event = Event {
                at: EventTime::from_millis(-1),
                kind,
            };
            let json = format!(r#"{{"at":-1,"kind":{json}}}"#);
            assert_eq!(serde_json::to_string(&event).unwrap(), json);
            assert_eq!(read(&json), Ok(event));
        }
    }

    #[test]
    fn json_of_an_event_that_breaks_a_rule_is_refused() {
        refused(r#"{"MarkerMoved":"code"}"#, "not a Step's key");
        refused(r#"{"MarkerMoved":2}"#, "invalid type");
        refused(r#"{"Closed":"tests"}"#, "unknown variant");
        refused(r#"{"Opened":[]}"#, "no Steps");
        let empty = r#"{"TourSet":{"views":[],"by":null,"generated":true}}"#;
        refused(empty, "no Views");
        let step = r#"{"key":"tests","contents":[{"path":"x","old_path":null,"hunks":[]}]}"#;
        refused(
            &format!(r#"{{"Opened":[{step},{step}]}}"#),
            "tests is there twice",
        );
        refused(
            r#"{"Opened":[{"key":"tests","contents":[]}]}"#,
            "holds nothing",
        );
        assert!(
            read(r#"{"kind":{"MarkerMoved":"tests"}}"#)
                .unwrap_err()
                .contains("missing field `at`")
        );
    }

    #[test]
    fn json_of_a_narration_that_breaks_a_rule_is_refused() {
        let narration = |fields: &str| {
            format!(r#"{{"NarrationSet":{{"key":"tests","narration":{{{fields}}}}}}}"#)
        };
        let text =
            |text: &str| narration(&format!(r#""text":"{text}","by":null,"generated":true"#));
        refused(&text(" "), "Narration is empty");
        refused(&text(&"a".repeat(4001)), "4001 characters");
        refused(
            &narration(r#""text":"a","by":null,"generated":false"#),
            "generated",
        );
        refused(
            &narration(r#""text":"a","by":null"#),
            "missing field `generated`",
        );
        refused(
            &narration(r#""text":"a","generated":true"#),
            "missing field `by`",
        );
        let long = "a".repeat(101);
        for by in ["", " ", r"a\nb", r"a\u202eb", &long] {
            let by = narration(&format!(r#""text":"a","by":"{by}","generated":true"#));
            refused(&by, "name of a Narrator");
        }
    }

    #[test]
    fn every_event_but_an_opened_has_a_subject_with_one_text() {
        let subject = |kind| now(kind).subject().map(|subject| subject.to_string());
        let told = |text: &str| Some(text.to_owned());
        assert_eq!(subject(EventKind::Opened(steps(&THREE))), None);
        assert_eq!(
            subject(EventKind::MarkerMoved(key("tests"))),
            told("marker")
        );
        assert_eq!(subject(EventKind::TourSet(tour(&["a"]))), told("tour"));
        for (at, text) in [
            ("code:", "code:"),
            ("code:a/b", "code:a/b"),
            ("tests", "tests"),
        ] {
            let mark = told(&format!("understood:{text}"));
            assert_eq!(subject(EventKind::UnderstoodSet(key(at))), mark);
            assert_eq!(subject(EventKind::UnderstoodCleared(key(at))), mark);
            assert_eq!(
                subject(narrated(at, "text")),
                told(&format!("narration:{text}"))
            );
        }
    }
}

mod any_list {
    use super::*;

    const KEYS: [&str; 4] = ["code:", "code:a", "tests", "paper-trail"];

    /// Some of the keys in some order, each with one of two contents.
    fn any_opened() -> impl Strategy<Value = EventKind> {
        let keys = Just(KEYS.to_vec()).prop_shuffle();
        (keys, 1..=KEYS.len(), prop::array::uniform4(0..5_u8)).prop_map(|(keys, count, holds)| {
            let steps = keys.into_iter().zip(holds).take(count);
            // Mostly the same contents, so that marks are often kept.
            let steps =
                steps.map(|(at, holds)| step_of(at, if holds == 0 { "other" } else { "same" }));
            EventKind::Opened(OpenedSteps::new(steps.collect()).unwrap())
        })
    }

    fn any_events() -> impl Strategy<Value = Vec<Event>> {
        let at = || prop::sample::select(KEYS.to_vec()).prop_map(key);
        let kind = prop_oneof![
            2 => any_opened(),
            2 => at().prop_map(EventKind::MarkerMoved),
            4 => at().prop_map(EventKind::UnderstoodSet),
            1 => at().prop_map(EventKind::UnderstoodCleared),
            3 => (at(), "[ab]", "[mn]", 0..3_usize).prop_map(|(key, text, by, annotations)| {
                let annotations = vec![annotation(); annotations];
                let narration = Narration::with_annotations(text, annotations, &by).unwrap();
                EventKind::NarrationSet { key, narration }
            }),
            1 => prop::sample::select(vec!["a", "b", "c"])
                .prop_map(|words| EventKind::TourSet(tour(&[words]))),
        ];
        let event = (any::<i64>(), kind).prop_map(|(at, kind)| Event {
            at: EventTime::from_millis(at),
            kind,
        });
        prop::collection::vec(event, 0..20)
    }

    fn steps_in(event: &Event) -> Option<&[OpenedStep]> {
        match &event.kind {
            EventKind::Opened(steps) => Some(steps.as_slice()),
            _ => None,
        }
    }

    /// What a key holds in each Opened that matters to an event at this place in the list: the
    /// one that was open then, and every one after it.
    fn holds_since<'a>(
        events: &'a [Event],
        place: usize,
        at: &StepKey,
    ) -> Vec<Option<&'a StepContents>> {
        let open = (0..place).rfind(|&one| steps_in(&events[one]).is_some());
        let Some(open) = open else {
            return vec![None];
        };
        let since = events[open..].iter().filter_map(steps_in);
        since
            .map(|steps| {
                steps
                    .iter()
                    .find(|step| step.key == *at)
                    .map(|step| &step.contents)
            })
            .collect()
    }

    /// What a test compares of a state: each Step's mark and Narration, the Marker, and the Tour.
    type Seen = (Vec<(bool, Option<Narration>)>, usize, Option<Tour>);

    /// The last event that says something of this kind about a Step, if it counts: the Step was
    /// there when it came, with the same contents ever since.
    fn last_word<'a>(
        events: &'a [Event],
        at: &StepKey,
        about: impl Fn(&EventKind) -> Option<&StepKey>,
    ) -> Option<&'a EventKind> {
        let last = events
            .iter()
            .rposition(|event| about(&event.kind) == Some(at))?;
        let holds = holds_since(events, last, at);
        let counts = holds[0].is_some() && holds.iter().all(|one| *one == holds[0]);
        counts.then_some(&events[last].kind)
    }

    /// The same state, told by reading the list back from its end.
    fn read_back(events: &[Event]) -> Option<Seen> {
        let steps = events.iter().rev().find_map(steps_in)?;
        let said = steps.iter().map(|OpenedStep { key: at, .. }| {
            let mark = last_word(events, at, |kind| match kind {
                EventKind::UnderstoodSet(key) | EventKind::UnderstoodCleared(key) => Some(key),
                _ => None,
            });
            let narration = last_word(events, at, |kind| match kind {
                EventKind::NarrationSet { key, .. } => Some(key),
                _ => None,
            });
            let narration = narration.and_then(|kind| match kind {
                EventKind::NarrationSet { narration, .. } => Some(narration.clone()),
                _ => None,
            });
            (matches!(mark, Some(EventKind::UnderstoodSet(_))), narration)
        });
        let said = said.collect();
        // The Marker starts on a Step and is sent to the first one whenever its Step isn't there.
        let mut at: Option<&StepKey> = None;
        let mut open: &[OpenedStep] = &[];
        for event in events {
            match &event.kind {
                EventKind::Opened(steps) => open = steps.as_slice(),
                EventKind::MarkerMoved(to) if !open.is_empty() => at = Some(to),
                _ => {}
            }
            if !open.iter().any(|step| Some(&step.key) == at) {
                at = open.first().map(|step| &step.key);
            }
        }
        let marker = steps.iter().position(|step| Some(&step.key) == at)?;
        // The last one since the first Opened, whatever was opened after it.
        let first = events.iter().position(|event| steps_in(event).is_some())?;
        let tour = events[first..]
            .iter()
            .rev()
            .find_map(|event| match &event.kind {
                EventKind::TourSet(tour) => Some(tour.clone()),
                _ => None,
            });
        Some((said, marker + 1, tour))
    }

    fn state(walk: &Walkthrough) -> Seen {
        let said = walk.steps().iter();
        let said = said.map(|step| (step.understood(), step.narration().cloned()));
        let marker = walk.marker().get() as usize;
        (said.collect(), marker, walk.tour().cloned())
    }

    proptest! {
        #[test]
        fn folding_twice_gives_equal_states(events in any_events()) {
            prop_assert_eq!(Walkthrough::fold(&events), Walkthrough::fold(&events.clone()));
        }

        #[test]
        fn the_state_is_what_reading_the_list_back_gives(events in any_events()) {
            let walk = Walkthrough::fold(&events);
            prop_assert_eq!(walk.as_ref().map(state), read_back(&events));
            if let Some(walk) = walk {
                let last = events.iter().rev().find_map(steps_in).unwrap();
                prop_assert!(walk.has_steps(&OpenedSteps::new(last.to_vec()).unwrap()));
                for (place, step) in walk.steps().iter().enumerate() {
                    prop_assert_eq!((step.key(), step.contents()), (&last[place].key, &last[place].contents));
                    prop_assert_eq!(step.number().get() as usize, place + 1);
                }
            }
        }

        #[test]
        fn dropping_what_later_events_replace_gives_the_same_state(events in any_events()) {
            // As the store does it: each event takes out the earlier ones with its subject.
            let mut kept: Vec<Event> = Vec::new();
            for (place, event) in events.iter().enumerate() {
                let subject = event.subject();
                kept.retain(|old| subject.is_none() || old.subject() != subject);
                kept.push(event.clone());
                prop_assert_eq!(Walkthrough::fold(&kept), Walkthrough::fold(&events[..=place]));
            }
            let opened = |events: &[Event]| events.iter().filter_map(steps_in).count();
            prop_assert_eq!(opened(&kept), opened(&events));
            // The Marker, the Tour, and a mark and a Narration for each key.
            prop_assert!(kept.len() - opened(&kept) <= 2 + 2 * KEYS.len());
        }

        #[test]
        fn an_event_comes_back_from_its_json(events in any_events()) {
            let json = serde_json::to_string(&events).unwrap();
            prop_assert_eq!(serde_json::from_str::<Vec<Event>>(&json).unwrap(), events);
        }

        #[test]
        fn times_count_for_nothing(events in any_events()) {
            let still = events.iter().map(|event| now(event.kind.clone()));
            let still: Vec<_> = still.collect();
            prop_assert_eq!(Walkthrough::fold(&still), Walkthrough::fold(&events));
        }
    }

    #[test]
    fn the_generated_lists_hold_marks_and_narration_kept_and_lost_and_a_marker_that_moved() {
        use proptest::strategy::ValueTree;
        use proptest::test_runner::TestRunner;
        let mut runner = TestRunner::deterministic();
        let (mut kept, mut lost, mut moved) = (0, 0, 0);
        let (mut told, mut untold) = (0, 0);
        let narrations = |walk: &Walkthrough| {
            walk.steps()
                .iter()
                .filter(|step| step.narration().is_some())
                .count()
        };
        for _ in 0..1000 {
            let events = any_events().new_tree(&mut runner).unwrap().current();
            let mut walk: Option<Walkthrough> = None;
            for (place, event) in events.iter().enumerate() {
                let next = Walkthrough::fold(&events[..=place]);
                if let (Some(old), Some(next), Some(_)) = (&walk, &next, steps_in(event)) {
                    let (had, has) = (old.progress().understood, next.progress().understood);
                    kept += usize::from(had > 0 && has == had);
                    lost += usize::from(has < had);
                    let (had, has) = (narrations(old), narrations(next));
                    told += usize::from(had > 0 && has == had);
                    untold += usize::from(has < had);
                    moved += usize::from(old.marker() != next.marker());
                }
                walk = next;
            }
        }
        assert!(
            kept > 50 && lost > 50 && moved > 50,
            "{kept} {lost} {moved}"
        );
        assert!(told > 50 && untold > 50, "{told} {untold}");
    }
}
