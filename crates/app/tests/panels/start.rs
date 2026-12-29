//! Where the diff of a Step opens: at note 1 the first time, and where you left it after that
//! (D-182, D-202).

use core_rules::walk::AnnotationDraft;
use egui::{Event, Modifiers, MouseWheelUnit, TouchPhase, vec2};

use super::notes::{explained, in_file, long, note};
use super::place::{Line, file};
use super::*;

/// The File of Step 2, which is one of tests.
const TESTS: &str = "tests/b.rs";

/// Two Steps with one File each, both longer than the pane. In the first, lines 21 to 120 are of
/// `f0` and 121 to 220 of `f1`, and in the other lines 11 to 110 are new.
pub(super) fn two_steps() -> Making {
    let mut making = long();
    let mut tests = file(&[(' ', 10), ('+', 100), (' ', 60)], &[]);
    tests.path = TESTS.to_owned();
    making.files.push(tests);
    making
}

/// Seven notes on the first File. The last stands above all others, as in #710.
pub(super) fn seven() -> Vec<AnnotationDraft> {
    let lines = [60, 70, 80, 150, 160, 170, 22];
    let one = |(number, line)| note(line, line, &format!("Words {number}."));
    (1..).zip(lines).map(one).collect()
}

/// One on this line of the File of Step 2.
pub(super) fn on_the_tests(line: u32) -> AnnotationDraft {
    in_file(TESTS, note(line, line, "Tested."))
}

pub(super) fn says(number: u32, notes: &[AnnotationDraft]) -> Command {
    Command::SetNarration {
        step: step(number),
        text: "What changed".to_owned(),
        annotations: notes.to_vec(),
        by: "Claude".to_owned(),
    }
}

/// The Pull request opens with these notes in its two Steps.
fn state_with(making: &Making, first: &[AnnotationDraft], other: &[AnnotationDraft]) -> State {
    let state = after(&making.state(), says(1, first));
    after(&state, says(2, other))
}

type State = PullRequestState;

/// The same with the diff of its first Step there.
pub(super) fn opened(
    making: &Making,
    first: &[AnnotationDraft],
    other: &[AnnotationDraft],
) -> Window {
    let mut window = window(state_with(making, first, other));
    window.serve_diff(making);
    window
}

impl Window {
    /// Goes to the other Step, whose diff comes.
    pub(super) fn go(&mut self, key: Key, making: &Making) {
        self.press(key);
        self.serve();
        self.serve_diff(making);
    }

    /// There and back.
    pub(super) fn there_and_back(&mut self, making: &Making) {
        self.go(Key::ArrowRight, making);
        self.go(Key::ArrowLeft, making);
    }

    /// The number of the note at the top, and how far it is above the bar.
    fn note_at_top(&self) -> Option<(usize, f32)> {
        let top = self.below_the_bar();
        let mut notes = self.notes().into_iter();
        let its = notes.find(|note| note.rows.min.y < top + 1.0 && note.rows.max.y > top + 1.0)?;
        let number = its.name.split(' ').nth(1).unwrap().parse().unwrap();
        Some((number, (top - its.rows.min.y).round()))
    }

    fn assert_note_at_top(&self, number: usize) {
        assert_eq!(self.note_at_top(), Some((number, 0.0)));
    }

    /// What is at the very start of a diff is at the top.
    fn is_at_its_start(&self) -> bool {
        let path = self.all_arrows()[0].0.clone();
        (self.arrow(&path).rect().min.y - self.below_the_bar()).abs() < 1.0
    }

    /// Whether you are at no note: no line is lit and no button leads on.
    fn is_at_none(&mut self) -> bool {
        self.lit().is_empty() && self.at().is_none()
    }

    fn scroll_down(&mut self, times: usize) {
        self.focus_diff();
        self.press_at_once(Key::ArrowDown, times);
    }

    fn at_top(&self) -> (Line, f32) {
        assert_eq!(self.note_at_top(), None);
        self.first()
    }
}

mod the_first_time {
    use super::*;

    #[test]
    fn note_1_is_at_the_top_also_with_note_7_above_it_and_you_are_at_none() {
        let making = two_steps();
        let mut window = opened(&making, &seven(), &[]);
        window.assert_note_at_top(1);
        assert_eq!(window.above()[0], (1, Some(60)));
        assert!(window.is_at_none());
        assert_eq!(window.focused().as_deref(), Some("Steps"));
        assert_eq!(window.asked(), []);
        // The seventh is there, further up.
        window.focus_diff();
        window.press_at_once(Key::PageUp, 9);
        assert!(window.is_at_its_start());
        assert_eq!(window.above()[0], (7, Some(22)));
    }

    #[test]
    fn it_is_so_with_whole_file_too() {
        let making = two_steps();
        let mut window = window(state_with(&making, &seven(), &[]));
        window.press_whole();
        window.serve_diff(&making);
        window.assert_note_at_top(1);
        assert_eq!(window.above()[0], (1, Some(60)));
        assert!(window.is_at_none());
    }

    #[test]
    fn it_is_so_in_a_later_step_whoever_moved_the_marker_and_the_focus_stays() {
        let making = two_steps();
        let notes = [on_the_tests(50), on_the_tests(20)];
        for is_yours in [true, false] {
            let mut window = opened(&making, &seven(), &notes);
            window.focus_diff();
            if is_yours {
                window.press(Key::ArrowRight);
                window.serve();
            } else {
                window.someone_else_does(move_to(2));
            }
            let focused = window.focused();
            window.serve_diff(&making);
            window.assert_note_at_top(1);
            assert_eq!(window.above()[0], (1, Some(50)));
            assert!(window.is_at_none());
            assert_eq!(window.focused(), focused);
        }
    }

    /// The first of two at one line stands above the other.
    #[test]
    fn of_two_at_its_line_the_first_is_at_the_top() {
        let making = two_steps();
        let notes = [note(60, 60, "One."), note(60, 61, "Two.")];
        let window = opened(&making, &notes, &[]);
        window.assert_note_at_top(1);
        assert_eq!(window.above(), [(1, None), (2, Some(60))]);
    }

    #[test]
    fn near_the_end_of_the_diff_it_is_as_near_to_the_top_as_the_pane_scrolls() {
        let making = two_steps();
        let mut window = opened(&making, &[note(219, 219, "Last.")], &[]);
        assert_eq!(window.above(), [(1, Some(219))]);
        let first = window.first();
        window.scroll_down(1);
        assert_eq!(window.first(), first, "it is at the end");
    }

    #[test]
    fn without_notes_it_is_the_start() {
        let making = two_steps();
        let mut window = opened(&making, &[], &[]);
        assert!(window.is_at_its_start());
        window.scroll_down(5);
        window.go(Key::ArrowRight, &making);
        assert!(window.is_at_its_start());
    }

    /// Where the pane is made lower or narrower, the note stays at the top.
    #[test]
    fn it_stays_there_in_a_pane_of_another_size() {
        let making = two_steps();
        let mut window = opened(&making, &seven(), &[]);
        window.resize(500.0, 330.0);
        window.assert_note_at_top(1);
    }
}

mod led_there {
    use super::*;

    fn go_to(window: &mut Window, block: &BlockId) {
        let shown = window.harness.state_mut();
        shown.panes.go_to(block, &mut shown.asked);
        window.serve();
    }

    /// The first time and again, and then that is where you left it.
    #[test]
    fn go_to_step_n_opens_at_the_thing_and_not_at_note_1() {
        let mut making = two_steps();
        let mut tests = file(
            &[(' ', 10), ('+', 40), ('+', 100), (' ', 60)],
            &[1..2, 2..3],
        );
        tests.path = TESTS.to_owned();
        making.files[1] = tests;
        let second = making.diff(2).files[0].changes[1].id.clone();
        for block in [second, BlockId::file(&answers::path(TESTS))] {
            let mut window = opened(&making, &seven(), &[on_the_tests(20)]);
            for _ in 0..2 {
                go_to(&mut window, &block);
                window.serve_diff(&making);
                assert_eq!(window.note_at_top(), None);
                assert_eq!(window.marked().len(), 1);
                if block == BlockId::file(&answers::path(TESTS)) {
                    assert!(window.is_at_its_start());
                } else {
                    assert_eq!(window.first(), (51, 0.0));
                }
                let before = window.first();
                window.go(Key::ArrowLeft, &making);
                window.go(Key::ArrowRight, &making);
                assert_eq!(window.first(), before);
                assert_eq!(window.marked(), Vec::<String>::new());
                window.scroll_down(9);
                window.go(Key::ArrowLeft, &making);
            }
        }
    }

    #[test]
    fn a_row_of_this_step_before_its_lines_are_there_is_gone_to() {
        let making = two_steps();
        let mut window = window(state_with(&making, &seven(), &[]));
        let second = ids(&making)[1].clone();
        window.harness.state_mut().panes.open(&second);
        window.harness.run();
        window.serve_diff(&making);
        assert_eq!(window.at_top().0, 121);
    }

    /// Something that no Step shows leads nowhere.
    #[test]
    fn what_is_not_of_this_step_leaves_note_1_at_the_top() {
        let making = two_steps();
        let mut window = window(state_with(&making, &seven(), &[]));
        let other = BlockId::file(&answers::path(TESTS));
        window.harness.state_mut().panes.open(&other);
        window.serve_diff(&making);
        window.assert_note_at_top(1);
    }
}

mod back {
    use super::*;

    #[test]
    fn the_same_line_is_at_the_top_and_you_are_at_none() {
        let making = two_steps();
        for notes in [vec![], seven()] {
            let mut window = opened(&making, &notes, &[on_the_tests(50)]);
            window.scroll_down(4);
            let before = window.at_top();
            window.there_and_back(&making);
            assert_eq!(window.at_top(), before);
            assert!(window.is_at_none());
            // The other Step has a place of its own.
            window.go(Key::ArrowRight, &making);
            window.assert_note_at_top(1);
            window.scroll_down(6);
            let there = window.at_top();
            window.go(Key::ArrowLeft, &making);
            assert_eq!(window.at_top(), before);
            window.go(Key::ArrowRight, &making);
            assert_eq!(window.at_top(), there);
        }
    }

    /// The wheel can leave a part of a row above the edge, of a line or of a note.
    #[test]
    fn it_is_the_same_to_the_part_of_a_row() {
        let making = two_steps();
        let mut window = opened(&making, &seven(), &[]);
        for by in [25.0, 200.0] {
            let at = window.diff_pane().rect().center();
            window.harness.hover_at(at);
            let delta = vec2(0.0, -by);
            window.harness.event(Event::MouseWheel {
                unit: MouseWheelUnit::Point,
                delta,
                source: egui::MouseWheelSource::Unknown,
                phase: TouchPhase::Move,
                modifiers: Modifiers::NONE,
            });
            // The wheel scrolls smoothly.
            window.harness.run_steps(30);
            let before = (window.notes(), window.lines());
            window.there_and_back(&making);
            assert_eq!((window.notes(), window.lines()), before, "{by}");
        }
    }

    #[test]
    fn you_are_at_the_note_you_were_at_and_its_lines_are_lit() {
        let making = two_steps();
        let mut window = opened(&making, &seven(), &[]);
        window.go_through(7);
        window.click("Next, to note 2");
        assert_eq!((window.at(), window.lit()), (Some(2), vec![70]));
        window.there_and_back(&making);
        window.assert_note_at_top(2);
        assert_eq!((window.at(), window.lit()), (Some(2), vec![70]));
        // Also with something else at the top, and the note out of view.
        window.press_at_once(Key::PageUp, 9);
        window.focus_diff();
        window.press_at_once(Key::PageUp, 9);
        window.there_and_back(&making);
        assert!(window.is_at_its_start());
        assert_eq!(window.at(), None, "it is further down");
        window.scroll_down(17);
        assert_eq!((window.at(), window.lit()), (Some(2), vec![70]));
    }

    #[test]
    fn everything_is_open_and_the_notes_are_on() {
        let making = two_steps();
        let mut window = opened(&making, &seven(), &[]);
        window.press_notes();
        window.click("Fold all");
        window.there_and_back(&making);
        assert!(window.arrows().iter().all(|(_, is_open)| *is_open));
        assert!(window.are_notes_on());
    }

    /// A line far from any change is only there with the whole File. The next one stands in for it.
    #[test]
    fn a_line_that_is_not_shown_any_more_has_the_next_one_there() {
        let mut making = two_steps();
        let function = 1..2;
        let parts = [(' ', 100), ('+', 100), (' ', 9)];
        making.files[0] = file(&parts, std::slice::from_ref(&function));
        let mut window = opened(&making, &[], &[]);
        window.whole(&making);
        window.scroll_down(10);
        assert_eq!(window.first().0, 28);
        window.go(Key::ArrowRight, &making);
        window.whole(&making);
        window.go(Key::ArrowLeft, &making);
        assert!(!window.is_whole());
        assert_eq!(window.first(), (98, 0.0));
    }

    /// While you were away Claude explained anew. A note counts if its number has the same lines.
    #[test]
    fn another_explanation_meanwhile() {
        let making = two_steps();
        let same_lines = {
            let mut notes = seven();
            notes[1].words = "Other words.".to_owned();
            notes[4] = note(165, 165, "Elsewhere.");
            notes
        };
        let other_lines = {
            let mut notes = seven();
            notes[1] = note(100, 100, "Elsewhere.");
            notes
        };
        for (notes, is_at) in [
            (same_lines, true),
            (other_lines, false),
            (seven()[..1].to_vec(), false),
            (vec![], false),
        ] {
            let mut window = opened(&making, &seven(), &[]);
            window.go_through(7);
            window.click("Next, to note 2");
            window.go(Key::ArrowRight, &making);
            window.someone_else_does(says(1, &notes));
            window.go(Key::ArrowLeft, &making);
            if is_at {
                window.assert_note_at_top(2);
                assert_eq!((window.at(), window.lit()), (Some(2), vec![70]));
            } else {
                assert_eq!(window.at_top(), (70, 0.0), "{notes:?}");
                assert!(window.is_at_none());
            }
        }
    }

    /// The lines of its notes were given up, and it is there with other numbers.
    #[test]
    fn notes_whose_lines_could_not_be_read_keep_you_at_yours_too() {
        let making = two_steps();
        let mut window = opened(&making, &seven()[..1], &[]);
        window.someone_else_does(says(1, &seven()));
        let wanted = window.harness.state().asked.last.clone().unwrap();
        window.fail(&wanted);
        window.go_through(7);
        window.click("Next, to note 2");
        assert_eq!(window.at(), Some(2));
        window.there_and_back(&making);
        window.assert_note_at_top(2);
        assert_eq!((window.at(), window.lit()), (Some(2), vec![70]));
    }

    #[test]
    fn there_and_back_between_two_frames_changes_nothing() {
        let making = two_steps();
        let mut window = opened(&making, &seven(), &[on_the_tests(50)]);
        window.go_through(7);
        window.click("Next, to note 2");
        window.asks();
        let shown = window.harness.state_mut();
        for number in [2, 1] {
            shown.state = after(&shown.state, move_to(number));
            shown.update(shown.state.clone());
        }
        window.harness.run();
        window.assert_note_at_top(2);
        assert_eq!((window.at(), window.lit()), (Some(2), vec![70]));
        assert_eq!(window.asks(), []);
        // The other one was only passed, so it is the first time there.
        window.go(Key::ArrowRight, &making);
        window.assert_note_at_top(1);
    }

    #[test]
    fn away_again_before_the_lines_came_loses_nothing() {
        let making = two_steps();
        let mut window = opened(&making, &seven(), &[on_the_tests(50)]);
        window.go_through(7);
        window.click("Next, to note 2");
        window.scroll_down(1);
        let before = (window.note_at_top(), window.first());
        for _ in 0..3 {
            for number in [2, 1] {
                window.someone_else_does(move_to(number));
            }
        }
        window.serve_diff(&making);
        assert_eq!((window.note_at_top(), window.first()), before);
        assert_eq!((window.at(), window.lit()), (Some(2), vec![70]));
    }

    /// Away again while it had none, and before its lines came.
    #[test]
    fn notes_that_went_and_are_back_when_you_come_are_still_the_ones_you_were_at() {
        let making = two_steps();
        for is_read in [false, true] {
            let mut window = opened(&making, &seven(), &[]);
            window.go_through(7);
            window.click("Next, to note 2");
            window.someone_else_does(move_to(2));
            window.someone_else_does(says(1, &[]));
            window.someone_else_does(move_to(1));
            if is_read {
                window.serve_diff(&making);
                assert_eq!(window.at_top(), (70, 0.0));
                // Those that come now are others, and leave the line at the top.
                window.explain_at(&seven(), &making);
                assert_eq!(window.at_top(), (70, 0.0));
                assert!(window.is_at_none());
                window.explain_at(&[], &making);
            }
            window.someone_else_does(move_to(2));
            window.someone_else_does(says(1, &seven()));
            window.go(Key::ArrowLeft, &making);
            let at = if is_read { None } else { Some(2) };
            assert_eq!(
                window.at(),
                at,
                "it was gone while you were there: {is_read}"
            );
        }
    }

    /// Without a reading in between, as when a followed value stands in front of the diff.
    #[test]
    fn notes_that_come_back_before_anything_is_asked_for_are_still_the_ones_you_were_at() {
        let making = two_steps();
        let mut window = opened(&making, &seven(), &[]);
        window.go_through(7);
        window.click("Next, to note 2");
        window.someone_else_does(move_to(2));
        window.serve_diff(&making);
        for command in [says(1, &[]), move_to(1), says(1, &seven())] {
            let shown = window.harness.state_mut();
            shown.state = after(&shown.state, command);
            shown.update(shown.state.clone());
        }
        window.harness.run();
        window.serve_diff(&making);
        assert_eq!((window.at(), window.lit()), (Some(2), vec![70]));
    }

    /// What was kept counts once, and from then on what is there.
    #[test]
    fn after_coming_back_a_note_goes_by_the_explanation_that_was_there_last() {
        let making = two_steps();
        let mut window = opened(&making, &seven(), &[]);
        window.go_through(7);
        window.click("Next, to note 2");
        window.there_and_back(&making);
        let mut others = seven();
        others[1] = note(100, 100, "Elsewhere.");
        window.explain_at(&others, &making);
        window.go_through(7);
        window.click("Next, to note 2");
        assert_eq!((window.at(), window.lit()), (Some(2), vec![100]));
        window.explain_at(&seven(), &making);
        assert!(window.is_at_none());
    }

    /// Nobody has seen its lines yet.
    #[test]
    fn a_step_that_you_only_passed_is_one_that_you_have_not_been_to() {
        let making = two_steps();
        let mut window = opened(&making, &seven(), &[on_the_tests(50)]);
        window.someone_else_does(move_to(2));
        window.someone_else_does(move_to(1));
        window.serve_diff(&making);
        window.go(Key::ArrowRight, &making);
        window.assert_note_at_top(1);
    }

    /// Notes that it has by then don't take your place from you (D-202).
    #[test]
    fn a_step_that_had_no_notes_opens_where_you_left_it_when_it_has_some() {
        let making = two_steps();
        let mut window = opened(&making, &[], &[]);
        window.scroll_down(2);
        let before = window.at_top();
        window.go(Key::ArrowRight, &making);
        window.someone_else_does(says(1, &seven()));
        window.go(Key::ArrowLeft, &making);
        assert_eq!(window.at_top(), before);
        assert!(window.is_at_none());
    }
}

mod notes_that_come {
    use super::*;

    #[test]
    fn while_you_are_in_the_step_they_leave_the_top_as_it_is() {
        let making = two_steps();
        for times in [0, 4] {
            let mut window = opened(&making, &[], &[]);
            window.scroll_down(times);
            let before = window.first();
            window.explain_at(&seven(), &making);
            assert_eq!(window.first(), before);
            assert_eq!(window.is_at_its_start(), times == 0);
            window.explain_at(&seven()[1..], &making);
            assert_eq!(window.first(), before);
        }
    }

    /// The first answer is without them, and is drawn while they are asked for.
    fn between_ask_and_answer(making: &Making) -> Window {
        let mut window = window(making.state());
        let first = window.harness.state().asked.last.clone().unwrap();
        window.someone_else_does(says(1, &seven()));
        window.answer(&first, making);
        assert!(window.is_at_its_start());
        window
    }

    #[test]
    fn during_the_first_reading_they_count() {
        let making = two_steps();
        let mut window = between_ask_and_answer(&making);
        window.serve_diff(&making);
        window.assert_note_at_top(1);
        assert_eq!(window.above()[0], (1, Some(60)));
        assert!(window.is_at_none());
        assert_eq!(window.focused().as_deref(), Some("Steps"));
    }

    #[test]
    fn during_the_first_reading_they_count_also_if_their_lines_can_not_be_read() {
        let making = two_steps();
        let mut window = between_ask_and_answer(&making);
        let wanted = window.harness.state().asked.last.clone().unwrap();
        window.fail(&wanted);
        window.assert_note_at_top(1);
        assert_eq!(window.above()[0], (1, Some(60)));
    }

    /// Whatever you do in between, you stay there.
    #[test]
    fn during_the_first_reading_what_you_do_counts_more() {
        let making = two_steps();
        let ways: [fn(&mut Window); 5] = [
            |window| window.scroll_down(1),
            // It is in view, so nothing scrolls. A jump would take what has the focus away.
            |window| {
                let first = window.arrows()[0].0.clone();
                window.arrow(&first).focus();
                window.harness.run();
                assert!(window.is_at_its_start());
            },
            |window| {
                let second = window.arrows()[1].0.clone();
                window.arrow(&second).focus();
                window.harness.run();
            },
            |window| {
                let first = window.arrows()[0].0.clone();
                window.switch(&first);
            },
            |window| window.click("Next change"),
        ];
        for (at, way) in ways.into_iter().enumerate() {
            let mut window = between_ask_and_answer(&making);
            way(&mut window);
            let before = window.first();
            window.serve_diff(&making);
            assert_eq!(window.first(), before, "way {at}");
            assert_ne!(window.note_at_top().map(|(note, _)| note), Some(1), "{at}");
        }
    }

    /// It was drawn without its notes, but where it opens wasn't settled yet.
    #[test]
    fn after_leaving_during_the_first_reading_it_is_the_first_time_again() {
        let making = two_steps();
        let mut window = between_ask_and_answer(&making);
        window.there_and_back(&making);
        window.assert_note_at_top(1);
    }

    /// The panes are drawn without the diff, as while the description has its room.
    #[test]
    fn before_the_diff_is_drawn_they_count() {
        let making = two_steps();
        let mut window = window(making.state());
        let first = window.harness.state().asked.last.clone().unwrap();
        let shown = window.harness.state_mut();
        shown.panes.read(&first, Ok(making.answer(&first)));
        shown.state = after(&shown.state, says(1, &seven()));
        shown.update(shown.state.clone());
        window.harness.run();
        window.serve_diff(&making);
        window.assert_note_at_top(1);
    }
}

/// Whoever hands in notes after the diff is there finds them from the top on.
#[test]
fn the_other_tests_of_the_notes_start_at_the_top() {
    let window = explained(&two_steps(), &seven());
    assert!(window.is_at_its_start());
}
