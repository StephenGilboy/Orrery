//! Where you are in a Pull request and what you have marked, as events and what they add up to.
#![cfg(test)]

use core_rules::change::kinds::KindRules;
use core_rules::model::{
    BlobId, CommitId, Content, Diff, FileChange, FileEntry, FileStatus, Hunk, LineCount, LineRange,
    Packages, PullRequestId, RepoPath, Snapshot, StepContents, StepFile, StepKey,
};
use core_rules::steps::{StepNumber, steps_of};
use core_rules::walk::Command::{ClearUnderstood, MoveMarker, SetUnderstood};
use core_rules::walk::{
    Command, Event, EventKind, EventTime, OpenedStep, OpenedSteps, Progress, WalkError, Walkthrough,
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
/// Marker, `*` if it is Understood. Then the progress.
fn told(walk: &Walkthrough) -> Vec<String> {
    let rows = walk.steps().iter().map(|step| {
        let marker = if step.number() == walk.marker() {
            ">"
        } else {
            " "
        };
        let mark = if step.understood() { "*" } else { " " };
        let file = step.contents().files()[0].path();
        format!("{marker}{mark}{} {}={file}", step.number(), step.key())
    });
    let Progress { understood, steps } = walk.progress();
    rows.chain([format!("{understood} of {steps}")]).collect()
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
        let other = [["tests=x@4", "tests=x"], ["tests=x@3+y@6", "tests=x@3"]];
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
            for command in [MoveMarker(past), SetUnderstood(past), ClearUnderstood(past)] {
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

mod events_that_do_not_fit {
    use super::*;

    /// Events that name a Step by its key, whether it is there or not.
    fn naming(at: &str) -> [Event; 3] {
        [
            EventKind::MarkerMoved(key(at)),
            EventKind::UnderstoodSet(key(at)),
            EventKind::UnderstoodCleared(key(at)),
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
        let [moved, set, cleared] = naming("code:gone");
        assert_eq!(walk.with(&set), walk);
        assert_eq!(walk.with(&cleared), walk);
        assert_eq!(
            told(&walk.with(&moved)),
            ["> 1 code:a=x", " *2 tests=y", "  3 paper-trail=z", "1 of 3"]
        );
        let back = opened(&["code:a=x", "tests=y", "paper-trail=z", "code:gone=g"]);
        let back = walk.with(&set).with(&back);
        assert_eq!(
            back.progress(),
            Progress {
                understood: 1,
                steps: 4
            }
        );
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
        ];
        let event = (any::<i64>(), kind).prop_map(|(at, kind)| Event {
            at: EventTime::from_millis(at),
            kind,
        });
        prop::collection::vec(event, 0..14)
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

    /// The same state, told by reading the list back from its end: a mark counts if the last word
    /// on it set it and its Step was there with the same contents ever since.
    fn read_back(events: &[Event]) -> Option<(Vec<bool>, usize)> {
        let steps = events.iter().rev().find_map(steps_in)?;
        let marks = steps.iter().map(|OpenedStep { key: at, .. }| {
            let last = events.iter().rposition(|event| {
                matches!(&event.kind, EventKind::UnderstoodSet(one) | EventKind::UnderstoodCleared(one) if one == at)
            });
            last.is_some_and(|last| {
                let holds = holds_since(events, last, at);
                matches!(&events[last].kind, EventKind::UnderstoodSet(_))
                    && holds[0].is_some()
                    && holds.iter().all(|one| *one == holds[0])
            })
        });
        let marks = marks.collect();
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
        Some((marks, marker + 1))
    }

    fn state(walk: &Walkthrough) -> (Vec<bool>, usize) {
        let marks = walk.steps().iter().map(|step| step.understood()).collect();
        (marks, walk.marker().get() as usize)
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
        fn times_count_for_nothing(events in any_events()) {
            let still = events.iter().map(|event| now(event.kind.clone()));
            let still: Vec<_> = still.collect();
            prop_assert_eq!(Walkthrough::fold(&still), Walkthrough::fold(&events));
        }
    }

    #[test]
    fn the_generated_lists_hold_marks_kept_and_lost_and_a_marker_that_moved() {
        use proptest::strategy::ValueTree;
        use proptest::test_runner::TestRunner;
        let mut runner = TestRunner::deterministic();
        let (mut kept, mut lost, mut moved) = (0, 0, 0);
        for _ in 0..1000 {
            let events = any_events().new_tree(&mut runner).unwrap().current();
            let mut walk: Option<Walkthrough> = None;
            for (place, event) in events.iter().enumerate() {
                let next = Walkthrough::fold(&events[..=place]);
                if let (Some(old), Some(next), Some(_)) = (&walk, &next, steps_in(event)) {
                    let (had, has) = (old.progress().understood, next.progress().understood);
                    kept += usize::from(had > 0 && has == had);
                    lost += usize::from(has < had);
                    moved += usize::from(old.marker() != next.marker());
                }
                walk = next;
            }
        }
        assert!(
            kept > 50 && lost > 50 && moved > 50,
            "{kept} {lost} {moved}"
        );
    }
}
