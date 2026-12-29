//! The notes of an explanation, right above their lines in the diff (D-153, D-167).

use std::sync::Arc;

use core_rules::model::Side;
use core_rules::walk::AnnotationDraft;
use egui::{Color32, vec2};
use service::api::queries::{FileLines, LinesPlace};

use super::place::{Line, file, scrolled};
use super::*;

const NOTES: &str = "Notes";
const NOT_SHOWN: &str = "Its lines aren't shown here";
/// The height of a row of the diff.
const ROW: f32 = 18.0;

/// A note on these lines of the head of `src/a.rs`.
pub(super) fn note(first: u32, last: u32, words: &str) -> AnnotationDraft {
    AnnotationDraft {
        side: Side::Head,
        path: "src/a.rs".to_owned(),
        first,
        last,
        part: None,
        words: words.to_owned(),
    }
}

pub(super) fn in_file(path: &str, note: AnnotationDraft) -> AnnotationDraft {
    AnnotationDraft {
        path: path.to_owned(),
        ..note
    }
}

pub(super) fn old(note: AnnotationDraft) -> AnnotationDraft {
    AnnotationDraft {
        side: Side::Base,
        ..note
    }
}

pub(super) fn explanation(notes: &[AnnotationDraft]) -> Command {
    by("Claude", notes)
}

pub(super) fn by(writer: &str, notes: &[AnnotationDraft]) -> Command {
    Command::SetNarration {
        step: step(1),
        text: "What changed".to_owned(),
        annotations: notes.to_vec(),
        by: writer.to_owned(),
    }
}

/// One note as it is told and where its rows are.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Told {
    pub(super) name: String,
    pub(super) text: String,
    /// What it says of the changes that no note is about.
    pub(super) without: Option<String>,
    pub(super) rows: Rect,
}

impl Window {
    pub(super) fn explain_at(&mut self, notes: &[AnnotationDraft], making: &Making) {
        self.someone_else_does(explanation(notes));
        self.serve_diff(making);
    }

    /// Those in view, from the top down.
    pub(super) fn notes(&self) -> Vec<Told> {
        let groups = self.diff_pane().children_recursive();
        let mut notes: Vec<_> = groups
            .filter(|node| node.accesskit_node().role() == Role::Group)
            .map(|node| {
                let its = node.children_recursive();
                let labels = its.filter(|its| its.accesskit_node().role() == Role::Label);
                let mut text: Vec<_> = labels.filter_map(|its| its.value()).collect();
                let is_count = |text: &str| text.ends_with(" no note");
                let without = text.last_mut().and_then(|text| {
                    let (_, last) = text.rsplit_once('\n').filter(|(_, last)| is_count(last))?;
                    let last = last.to_owned();
                    text.truncate(text.len() - last.len() - 1);
                    Some(last)
                });
                Told {
                    name: node.accesskit_node().label().unwrap(),
                    text: text.join("\n"),
                    without,
                    rows: node.rect(),
                }
            })
            .collect();
        notes.sort_by(|a, b| a.rows.min.y.total_cmp(&b.rows.min.y));
        notes
    }

    /// Which notes are in view by their number, and the line right below each. None if that is
    /// something else.
    pub(super) fn above(&self) -> Vec<(usize, Option<Line>)> {
        let lines = self.lines();
        let top = self.below_the_bar();
        let its = self.notes().into_iter().map(|note| {
            let number = note.name.split(' ').nth(1).unwrap().parse().unwrap();
            let below = note.rows.max.y - top;
            let line = lines.iter().find(|(_, y)| (y - below).abs() < 1.5);
            (number, line.map(|(line, _)| *line))
        });
        its.collect()
    }

    fn notes_box(&self) -> Option<Node<'_>> {
        self.harness.query_by_role_and_label(Role::CheckBox, NOTES)
    }

    pub(super) fn press_notes(&mut self) {
        self.notes_box().unwrap().click_accesskit();
        self.harness.run();
    }

    pub(super) fn are_notes_on(&self) -> bool {
        let node = self.notes_box().unwrap();
        node.accesskit_node().toggled() == Some(Toggled::True)
    }

    /// Scrolls on until a note is in view.
    fn scroll_to_a_note(&mut self) {
        self.focus_diff();
        for _ in 0..60 {
            if !self.notes().is_empty() {
                return;
            }
            self.press(Key::ArrowDown);
        }
        panic!("there is none")
    }
}

/// Lines 21 to 30 are of `f0`, 31 to 40 of `f1`, all of them new, with 100 lines after them.
pub(super) fn two_functions() -> Making {
    let parts = [(' ', 20), ('+', 10), ('+', 10), (' ', 100)];
    Making::of(vec![
        file(&parts, &[1..2, 2..3]),
        Made::counted("src/b.rs", 0, 3),
        Made::counted("tests/c.rs", 0, 5),
    ])
}

/// 200 new lines, 21 to 220, of `f0` and of `f1`.
pub(super) fn long() -> Making {
    let parts = [(' ', 20), ('+', 100), ('+', 100), (' ', 9)];
    Making::of(vec![file(&parts, &[1..2, 2..3])])
}

/// They come once the diff is there, which so stays at its start (D-182).
pub(super) fn explained(making: &Making, notes: &[AnnotationDraft]) -> Window {
    let mut window = window(making.state());
    window.serve_diff(making);
    window.explain_at(notes, making);
    window
}

mod where_they_stand {
    use super::*;

    #[test]
    fn each_is_right_above_its_lines_with_its_number_its_writer_its_lines_and_its_words() {
        let making = two_functions();
        let mut one = note(22, 22, "And the second.");
        one.part = Some("x".to_owned());
        let notes = [note(21, 23, "The first."), one, note(31, 31, "The other.")];
        let window = explained(&making, &notes);
        assert_eq!(
            window.above(),
            [(1, Some(21)), (2, Some(22)), (3, Some(31))]
        );
        let told: Vec<_> = window.notes();
        let names = told.iter().map(|note| note.name.as_str());
        let expected = [1, 2, 3].map(|n| format!("Note {n} of 3, generated by Claude"));
        assert!(names.eq(expected.iter().map(String::as_str)));
        let texts: Vec<_> = told.iter().map(|note| note.text.as_str()).collect();
        assert_eq!(
            texts,
            [
                "Lines 21 to 23: The first.",
                "Line 22, x: And the second.",
                "Line 31: The other."
            ]
        );
        for (number, note) in (1..).zip(&told) {
            let head = window.place_of(&format!("{number} of 3 · generated by Claude"));
            assert!(note.rows.contains_rect(head));
            assert!((note.rows.height() / ROW).fract() < 0.01, "whole rows");
        }
    }

    #[test]
    fn a_line_of_the_base_says_so() {
        let parts = [(' ', 5), ('-', 3), ('+', 1), (' ', 9)];
        let making = Making::of(vec![file(&parts, &[])]);
        let notes = [old(note(7, 7, "Gone.")), old(note(6, 8, "All gone."))];
        let window = explained(&making, &notes);
        assert_eq!(window.above(), [(2, Some(-6)), (1, Some(-7))]);
        let texts = window.notes().into_iter().map(|note| note.text);
        let expected = ["Old lines 6 to 8: All gone.", "Old line 7: Gone."];
        assert_eq!(texts.collect::<Vec<_>>(), expected);
    }

    /// 468 and 469 are there only for it: without it the second run of the change begins at 470.
    #[test]
    fn one_of_468_to_470_of_pull_request_565_is_above_468() {
        let making = pull_request_565();
        let its = in_file(CALLS, note(200, 202, "What happens here."));
        let mut window = window_with(&making);
        let lines = |window: &mut Window| {
            window.focus_diff();
            window.press(Key::Home);
            let mut all = Vec::new();
            for _ in 0..4 {
                all.extend(window.lines().into_iter().map(|(line, _)| line));
                window.press(Key::PageDown);
            }
            window.press_at_once(Key::PageUp, 9);
            all
        };
        assert!(!lines(&mut window).contains(&200));
        window.explain_at(&[its], &making);
        let all = lines(&mut window);
        for line in [200, 201, 202] {
            assert!(all.contains(&line), "{line}: {all:?}");
        }
        window.scroll_to_a_note();
        window.press_at_once(Key::ArrowDown, 2);
        assert_eq!(window.above(), [(1, Some(200))]);
    }

    /// As 184 to 188 and 149 of `token.ts` in #259.
    #[test]
    fn lines_of_two_changes_have_it_under_the_first_and_two_at_one_line_stand_in_their_order() {
        let making = two_functions();
        let notes = [
            note(29, 32, "Of both."),
            note(25, 25, "One."),
            note(25, 25, "Two."),
        ];
        let window = explained(&making, &notes);
        let above: Vec<_> = window.above();
        assert_eq!(above, [(2, None), (3, Some(25)), (1, Some(29))]);
        let notes = window.notes();
        assert!((notes[0].rows.max.y - notes[1].rows.min.y).abs() < 0.1);
    }

    /// A line can stand under two changes: the three before the second are of the first too.
    #[test]
    fn it_is_under_the_change_that_its_lines_stand_under_and_with_whole_file_once() {
        let parts = [(' ', 11), ('+', 1), (' ', 5), ('+', 9), (' ', 9)];
        let making = Making::of(vec![file(&parts, &[0..2, 3..5])]);
        let mut window = explained(&making, &[note(15, 18, "Both.")]);
        let first = window.arrow(&window.arrows()[1].0.clone()).rect();
        assert_eq!(window.above(), [(1, Some(15))]);
        let at = window.notes()[0].rows;
        assert!(at.min.y > first.max.y - 1.0, "it is under f1");
        window.whole(&making);
        window.scroll_to_a_note();
        assert_eq!(window.above(), [(1, Some(15))]);
    }

    #[test]
    fn with_whole_file_it_is_above_its_lines_also_far_from_any_change() {
        let making = two_functions();
        let mut window = explained(&making, &[note(3, 4, "Far."), note(35, 35, "Near.")]);
        window.whole(&making);
        assert_eq!(window.above()[0], (1, Some(3)));
        window.focus_diff();
        window.press_at_once(Key::ArrowDown, 8);
        assert_eq!(window.above(), [(2, Some(35))]);
    }

    #[test]
    fn a_file_that_the_step_does_not_have_has_it_at_the_very_top() {
        let making = two_functions();
        let gone = in_file("src/gone.rs", note(3, 3, "Nowhere."));
        let window = explained(&making, &[note(21, 21, "Here."), gone]);
        let notes = window.notes();
        assert_eq!(notes[0].name, "Note 2 of 2, generated by Claude");
        assert_eq!(notes[0].text, format!("Line 3: Nowhere.\n{NOT_SHOWN}"));
        assert!((notes[0].rows.min.y - window.below_the_bar()).abs() < 1.0);
        assert!(notes[0].rows.max.y <= window.arrow(&window.all_arrows()[0].0).rect().min.y);
        assert_eq!(notes[1].text, "Line 21: Here.");
    }

    /// Without its lines there is nothing to stand above, but the path of the File.
    #[test]
    fn lines_that_are_left_out_have_it_under_the_path() {
        let making = two_functions();
        let mut window = window(after(
            &making.state(),
            explanation(&[note(21, 21, "Here.")]),
        ));
        let wanted = window.harness.state().asked.last.clone().unwrap();
        let mut answer = making.answer(&wanted);
        answer.files[0].lines = FileLines::TooMuch;
        answer.annotated[0].change = None;
        window.read(answer);
        let note = &window.notes()[0];
        assert_eq!(note.text, format!("Line 21: Here.\n{NOT_SHOWN}"));
        let path = window.place_of("src/a.rs");
        assert!((note.rows.min.y - path.max.y).abs() < ROW / 2.0);
        assert_eq!(window.notes().len(), 1);
    }

    /// Beyond the bytes that the service gives for them the change isn't known (D-159).
    #[test]
    fn if_only_the_change_is_not_known_it_stands_above_the_lines_all_the_same() {
        let making = two_functions();
        let state = after(&making.state(), explanation(&[note(33, 33, "Here.")]));
        for is_whole in [false, true] {
            let mut window = window(state.clone());
            if is_whole {
                window.press_whole();
            }
            let wanted = window.harness.state().asked.last.clone().unwrap();
            let mut answer = making.answer(&wanted);
            answer.annotated[0].change = None;
            window.read(answer);
            window.focus_diff();
            if is_whole {
                window.press_at_once(Key::ArrowDown, 8);
            }
            assert_eq!(window.above(), [(1, Some(33))]);
            let told = &window.notes()[0].text;
            assert!(!told.contains(NOT_SHOWN), "{told}");
            // By change it folds with the one that it so stands under.
            let second = ids(&making)[1].clone();
            window.harness.state_mut().panes.switch(&second);
            window.harness.run();
            if is_whole {
                // There only with its File.
                let read_again = |window: &mut Window| {
                    let wanted = window.harness.state().asked.last.clone().unwrap();
                    let mut answer = making.answer(&wanted);
                    answer.annotated[0].change = None;
                    window.read(answer);
                };
                let first = ids(&making)[0].clone();
                window.harness.state_mut().panes.switch(&first);
                window.harness.run();
                read_again(&mut window);
                assert_eq!(window.notes().len(), 1);
                let path = window.all_arrows()[0].0.clone();
                window.switch(&path);
                read_again(&mut window);
            }
            assert_eq!(window.notes(), []);
        }
    }

    /// Folding asks for other lines, and those that are there stay until they come.
    #[test]
    fn with_whole_file_folding_another_change_leaves_it_there_while_the_lines_are_read() {
        let making = two_functions();
        let mut window = window(after(
            &making.state(),
            explanation(&[note(33, 33, "Here.")]),
        ));
        window.press_whole();
        let wanted = window.harness.state().asked.last.clone().unwrap();
        let mut answer = making.answer(&wanted);
        answer.annotated[0].change = None;
        window.read(answer);
        window.focus_diff();
        window.press_at_once(Key::ArrowDown, 8);
        let first = ids(&making)[0].clone();
        window.harness.state_mut().panes.switch(&first);
        window.harness.run();
        assert_eq!(window.above(), [(1, Some(33))]);
    }

    #[test]
    fn places_that_name_no_file_of_the_answer_have_it_at_the_very_top() {
        let making = two_functions();
        let state = after(&making.state(), explanation(&[note(33, 33, "Here.")]));
        for file in [Some(9), None] {
            let mut window = window(state.clone());
            let wanted = window.harness.state().asked.last.clone().unwrap();
            let mut answer = making.answer(&wanted);
            let change = Some(Arc::new(ids(&making)[0].clone()));
            answer.annotated = vec![LinesPlace { file, change }];
            window.read(answer);
            let its = &window.notes()[0];
            assert!(its.text.contains(NOT_SHOWN));
            assert!((its.rows.min.y - window.below_the_bar()).abs() < 1.0);
        }
    }

    /// The only File of the Step, so nothing comes after it.
    #[test]
    fn it_is_below_what_is_said_of_its_file() {
        let mut made = file(&[('+', 30)], &[]);
        made.status = FileStatus::Added;
        let making = Making::of(vec![made]);
        let state = after(&making.state(), explanation(&[note(3, 3, "Here.")]));
        let mut window = window(state);
        let wanted = window.harness.state().asked.last.clone().unwrap();
        let mut answer = making.answer(&wanted);
        answer.files[0].lines = FileLines::TooMuch;
        window.read(answer);
        let its = window.notes().remove(0);
        assert!(its.text.contains(NOT_SHOWN));
        let said = window.place_of("New file");
        assert!((its.rows.min.y - said.max.y).abs() < ROW / 2.0);
    }

    #[test]
    fn one_that_begins_above_the_edge_is_drawn_from_its_first_row() {
        let making = long();
        let mut window = explained(&making, &[note(23, 23, "One.")]);
        window.resize(330.0, DIFF);
        window.focus_diff();
        let head = |window: &Window| window.place_of("1 of 1 · generated by Claude").min.y;
        let from_its_top = head(&window) - window.notes()[0].rows.min.y;
        for _ in 0..9 {
            if window.notes()[0].rows.min.y < window.below_the_bar() - 1.0 {
                break;
            }
            window.press(Key::ArrowDown);
        }
        let its = window.notes().remove(0).rows;
        assert!(its.min.y < window.below_the_bar() - 1.0);
        assert!(its.max.y > window.below_the_bar());
        assert!((head(&window) - its.min.y - from_its_top).abs() < 0.1);
        assert_eq!(window.above(), [(1, Some(23))]);
    }
}

mod folding {
    use super::*;

    #[test]
    fn a_folded_change_or_file_has_none_also_with_whole_file() {
        let making = two_functions();
        let notes = [note(22, 22, "One."), note(31, 31, "Two.")];
        let first = ids(&making)[0].clone();
        for is_whole in [false, true] {
            let mut window = explained(&making, &notes);
            if is_whole {
                window.whole(&making);
                window.focus_diff();
                window.press_at_once(Key::ArrowDown, 6);
            }
            assert_eq!(window.above(), [(1, Some(22)), (2, Some(31))]);
            window.harness.state_mut().panes.switch(&first);
            window.harness.run();
            window.serve_diff(&making);
            assert_eq!(window.above(), [(2, Some(31))], "whole: {is_whole}");
            window.harness.state_mut().panes.switch(&first);
            window.harness.run();
            window.serve_diff(&making);
            assert_eq!(window.above(), [(1, Some(22)), (2, Some(31))]);
            let path = window.all_arrows()[0].0.clone();
            window.switch(&path);
            window.serve_diff(&making);
            assert_eq!(window.notes(), []);
        }
    }

    /// Nothing is said to be missing that you folded away yourself.
    #[test]
    fn with_all_folded_none_says_that_its_lines_are_not_shown() {
        let making = two_functions();
        let mut window = explained(&making, &[note(22, 22, "One.")]);
        window.click("Fold all");
        assert_eq!(window.notes(), []);
        assert!(!window.tells(NOT_SHOWN));
        window.click("Unfold all");
        assert_eq!(window.above(), [(1, Some(22))]);
    }
}

mod the_checkbox {
    use super::*;

    #[test]
    fn it_puts_all_away_and_brings_them_back_with_the_line_at_the_top_where_it_is() {
        let making = long();
        let mut window = explained(&making, &[note(21, 21, "One."), note(23, 23, "Two.")]);
        assert!(window.are_notes_on());
        window.asks();
        window.focus_diff();
        window.press_at_once(Key::ArrowDown, 8);
        assert!(window.first().0 > 23, "{:?}", window.lines());
        let line = window.first();
        window.press_notes();
        assert!(!window.are_notes_on());
        assert_eq!(window.notes(), []);
        assert_eq!(window.first(), line);
        window.press_notes();
        assert_eq!(window.first(), line);
        window.focus_diff();
        window.press_at_once(Key::PageUp, 9);
        assert_eq!(window.above(), [(1, Some(21)), (2, Some(23))]);
        assert_eq!(window.asks(), [], "nothing is read for it");
        assert_eq!(window.asked(), [], "no command is sent for it");
    }

    #[test]
    fn it_stands_beside_whole_file_and_moves_nothing_below_the_bar() {
        let making = two_functions();
        let mut window = window_with(&making);
        assert!(window.notes_box().is_none());
        let top = window.below_the_bar();
        window.explain_at(&[note(21, 21, "One.")], &making);
        let [notes, whole] =
            [window.notes_box().unwrap(), window.whole_box()].map(|its| its.rect());
        assert_eq!(notes.center().y, whole.center().y);
        assert!(notes.max.x < whole.min.x && whole.min.x - notes.max.x < 24.0);
        assert_eq!(window.below_the_bar(), top);
        window.explain_at(&[], &making);
        assert!(window.notes_box().is_none());
        assert_eq!(window.notes(), []);
    }

    #[test]
    fn off_it_stays_so_until_another_step_comes() {
        let making = two_functions();
        let one = [note(21, 21, "One.")];
        let mut window = explained(&making, &one);
        window.press_notes();
        window.explain_at(&[], &making);
        window.explain_at(&[note(22, 22, "Two.")], &making);
        assert!(!window.are_notes_on());
        assert_eq!(window.notes(), []);
        for key in [Key::ArrowRight, Key::ArrowLeft] {
            window.press(key);
            window.serve();
            window.serve_diff(&making);
        }
        assert!(window.are_notes_on());
        assert_eq!(window.above(), [(1, Some(22))]);
    }

    #[test]
    fn tab_reaches_it_before_whole_file_and_space_presses_it() {
        let making = two_functions();
        let mut window = explained(&making, &[note(21, 21, "One.")]);
        window.focus("Fold all");
        for _ in 0..9 {
            if window.focused().as_deref() == Some(NOTES) {
                break;
            }
            window.press(Key::Tab);
        }
        assert_eq!(window.focused().as_deref(), Some(NOTES));
        window.press(Key::Space);
        assert!(!window.are_notes_on());
        window.press(Key::Tab);
        assert_eq!(window.focused().as_deref(), Some(WHOLE));
    }

    #[test]
    fn a_step_with_one_change_has_it_too() {
        let making = Making::of(vec![file(&[(' ', 9), ('+', 3)], &[])]);
        let mut window = explained(&making, &[note(10, 10, "One.")]);
        window.press_notes();
        assert_eq!(window.notes(), []);
        window.press_notes();
        assert_eq!(window.above(), [(1, Some(10))]);
    }
}

mod your_place {
    use super::*;

    /// Scrolls until the note with this number is at the top.
    fn to_the_note(window: &mut Window, number: usize) -> f32 {
        window.focus_diff();
        for _ in 0..300 {
            let top = window.below_the_bar();
            let name = format!("Note {number} of");
            let its = window.notes().into_iter();
            let its = its.filter(|note| note.name.starts_with(&name));
            for note in its {
                let below = (note.rows.min.y - top).round();
                if below <= 0.0 {
                    return below;
                }
            }
            window.press(Key::ArrowDown);
        }
        panic!("there is no note {number}")
    }

    fn top_of(window: &Window, number: usize) -> Option<f32> {
        let top = window.below_the_bar();
        let name = format!("Note {number} of");
        let mut its = window.notes().into_iter();
        let its = its.find(|note| note.name.starts_with(&name))?;
        Some((its.rows.min.y - top).round())
    }

    #[test]
    fn a_note_at_the_top_stays_there_and_the_line_below_it_stands_in_for_it() {
        let making = long();
        let notes = [note(40, 40, "One."), note(41, 41, "Two.")];
        let mut window = explained(&making, &notes);
        let at = to_the_note(&mut window, 1);
        window.press_notes();
        assert_eq!(window.first(), (40, 0.0));
        window.press_notes();
        assert_eq!(top_of(&window, 1), Some(at));
        // With other words, and one more above it.
        window.someone_else_does(explanation(&[note(40, 40, "Other."), notes[1].clone()]));
        assert_eq!(top_of(&window, 1), Some(at));
        // The same lines have another number now: then it isn't the same note.
        window.explain_at(&[note(30, 30, "New."), notes[0].clone()], &making);
        assert_eq!(window.first(), (40, 0.0));
        assert_eq!(top_of(&window, 1), None);
        window.explain_at(&[], &making);
        assert_eq!(window.first(), (40, 0.0));
    }

    #[test]
    fn if_the_lines_of_the_next_can_not_be_read_the_line_below_it_stands_in_too() {
        let making = long();
        let mut window = explained(&making, &[note(40, 40, "One.")]);
        to_the_note(&mut window, 1);
        window.someone_else_does(explanation(&[note(90, 90, "Other.")]));
        let wanted = window.harness.state().asked.last.clone().unwrap();
        window.fail(&wanted);
        assert_eq!(window.first(), (40, 0.0));
    }

    #[test]
    fn if_two_stand_there_the_line_below_both_stands_in() {
        let making = long();
        let notes = [note(40, 40, "One."), note(40, 40, "Two.")];
        let mut window = explained(&making, &notes);
        to_the_note(&mut window, 1);
        window.explain_at(&[note(90, 90, "One.")], &making);
        assert_eq!(window.first(), (40, 0.0));
    }

    #[test]
    fn it_stays_with_whole_file_and_when_its_change_is_folded_and_opened() {
        let making = long();
        let mut window = explained(&making, &[note(40, 40, "One."), note(130, 130, "Two.")]);
        let at = to_the_note(&mut window, 2);
        window.whole(&making);
        assert_eq!(top_of(&window, 2), Some(at));
        window.whole(&making);
        assert_eq!(top_of(&window, 2), Some(at));
        let second = ids(&making)[1].clone();
        for _ in 0..2 {
            window.harness.state_mut().panes.switch(&second);
            window.harness.run();
        }
        assert_eq!(top_of(&window, 2), Some(at));
    }

    #[test]
    fn a_line_stays_when_notes_come_above_it() {
        let making = long();
        let mut window = scrolled(window_with(&making), 5);
        let line = window.first();
        for at in [22, 23, line.0 as u32] {
            window.explain_at(&[note(21, 21, "First."), note(at, at, "One.")], &making);
            assert_eq!(window.first(), line);
        }
    }
}

mod another_explanation {
    use super::*;

    fn words(window: &Window) -> Vec<String> {
        window.notes().into_iter().map(|note| note.text).collect()
    }

    #[test]
    fn with_the_same_lines_it_is_there_at_once_and_with_others_when_they_are_read() {
        let making = two_functions();
        let mut window = explained(&making, &[note(21, 21, "One.")]);
        window.asks();
        window.someone_else_does(explanation(&[note(21, 21, "Other.")]));
        assert_eq!(words(&window), ["Line 21: Other."]);
        assert_eq!(window.asks(), []);
        // More words take more rows.
        let before = window.notes()[0].rows.height();
        let longer = "Longer. ".repeat(20);
        window.someone_else_does(explanation(&[note(21, 21, &longer)]));
        assert!(window.notes()[0].rows.height() > before + ROW);
        assert_eq!(window.above(), [(1, Some(21))]);
        window.someone_else_does(explanation(&[note(21, 21, "Other.")]));
        window.someone_else_does(explanation(&[note(23, 23, "New.")]));
        assert_eq!(words(&window), ["Line 21: Other."]);
        // Its words can change while its lines are read.
        window.someone_else_does(explanation(&[note(23, 23, "Newer.")]));
        assert_eq!(words(&window), ["Line 21: Other."]);
        window.serve_diff(&making);
        assert_eq!(words(&window), ["Line 23: Newer."]);
        assert_eq!(window.above(), [(1, Some(23))]);
        // Another writer with the same lines is another one too.
        window.someone_else_does(by("Codex", &[note(23, 23, "Newer.")]));
        assert_eq!(window.notes()[0].name, "Note 1 of 1, generated by Codex");
    }

    /// With the change of the ones that were there, and without for the others.
    #[test]
    fn if_its_lines_can_not_be_read_it_is_there_all_the_same() {
        let making = two_functions();
        for is_whole in [false, true] {
            let mut window = explained(&making, &[note(21, 21, "One.")]);
            if is_whole {
                window.whole(&making);
            }
            let gone = in_file("src/gone.rs", note(1, 1, "Gone."));
            window.someone_else_does(explanation(&[
                note(21, 21, "Same."),
                note(24, 24, "New."),
                note(100, 100, "Far."),
                gone,
            ]));
            let wanted = window.harness.state().asked.last.clone().unwrap();
            window.fail(&wanted);
            window.focus_diff();
            window.press_at_once(Key::PageUp, 9);
            let mut above = window.above();
            window.press(Key::PageDown);
            above.extend(window.above());
            above.sort();
            above.dedup();
            assert!(above.contains(&(1, Some(21))), "{above:?}");
            assert!(above.contains(&(2, Some(24))), "{above:?}");
            window.press_at_once(Key::PageUp, 9);
            assert_eq!(window.notes()[0].name, "Note 4 of 4, generated by Claude");
            if !is_whole {
                // Line 100 is in no diff by change that wasn't asked for it.
                let far = &window.notes()[1].text;
                assert_eq!(far, &format!("Line 100: Far.\n{NOT_SHOWN}"));
            }
        }
    }

    #[test]
    fn the_one_that_is_there_comes_back_while_others_are_read_and_that_fails() {
        let making = two_functions();
        let one = explanation(&[note(21, 21, "One.")]);
        let mut window = explained(&making, &[note(21, 21, "One.")]);
        window.someone_else_does(explanation(&[note(23, 23, "New.")]));
        window.someone_else_does(one);
        let wanted = window.harness.state().asked.last.clone().unwrap();
        window.fail(&wanted);
        assert_eq!(words(&window), ["Line 21: One."]);
        assert_eq!(window.above(), [(1, Some(21))]);
    }

    /// The answer is for lines that nobody explains any more.
    #[test]
    fn the_newest_stays_when_the_lines_of_one_before_it_come() {
        let making = two_functions();
        let mut window = explained(&making, &[note(21, 21, "One.")]);
        window.asks();
        window.someone_else_does(explanation(&[note(23, 23, "New.")]));
        window.someone_else_does(explanation(&[note(21, 21, "Newest.")]));
        assert_eq!(window.asks().len(), 1);
        window.serve_diff(&making);
        assert_eq!(words(&window), ["Line 21: Newest."]);
        assert_eq!(window.above(), [(1, Some(21))]);
        assert_eq!(window.asks(), [], "they are there");
        window.explain_at(&[note(23, 23, "New.")], &making);
        assert_eq!(window.above(), [(1, Some(23))]);
        // With a third one it is asked for after the answer.
        window.someone_else_does(explanation(&[note(24, 24, "Third.")]));
        window.someone_else_does(explanation(&[note(25, 25, "Fourth.")]));
        window.serve_diff(&making);
        assert_eq!(words(&window), ["Line 24: Third."]);
        window.serve_diff(&making);
        assert_eq!(words(&window), ["Line 25: Fourth."]);
    }

    /// The lines of the last one were read, so nothing has to be.
    #[test]
    fn after_one_whose_lines_could_not_be_read_the_one_before_can_come_back() {
        let making = two_functions();
        let before = [note(21, 21, "One."), note(33, 33, "Two.")];
        let others: [&[AnnotationDraft]; 2] = [&[note(24, 24, "New.")], &[]];
        for others in others {
            for is_whole in [false, true] {
                let mut window = explained(&making, &before);
                if is_whole {
                    window.whole(&making);
                }
                window.someone_else_does(explanation(others));
                let wanted = window.harness.state().asked.last.clone().unwrap();
                window.fail(&wanted);
                window.asks();
                let again = [note(21, 21, "Back."), note(33, 33, "Too.")];
                window.someone_else_does(explanation(&again));
                assert_eq!(window.asks(), []);
                window.focus_diff();
                if is_whole {
                    window.press_at_once(Key::ArrowDown, 6);
                }
                assert_eq!(words(&window), ["Line 21: Back.", "Line 33: Too."]);
                assert_eq!(window.above(), [(1, Some(21)), (2, Some(33))]);
                // With the places from the reading, so each folds with its change.
                window.harness.state_mut().panes.switch(&ids(&making)[0]);
                window.harness.run();
                assert_eq!(words(&window), ["Line 33: Too."]);
            }
        }
    }

    /// As when the window is hidden and a program moves the Marker.
    #[test]
    fn another_step_and_back_before_a_frame_leaves_them() {
        let making = two_functions();
        let state = after(&making.state(), explanation(&[note(21, 21, "One.")]));
        for is_read in [false, true] {
            for is_read_between in [false, true] {
                let mut window = window(state.clone());
                if is_read {
                    window.serve_diff(&making);
                    window.press_notes();
                }
                let shown = window.harness.state_mut();
                for to in [2, 1] {
                    shown.state = after(&shown.state, move_to(to));
                    shown.update(shown.state.clone());
                }
                if is_read_between {
                    let wanted = shown.asked.last.clone().unwrap();
                    shown.panes.read(&wanted, Ok(making.answer(&wanted)));
                }
                window.harness.run();
                window.serve_diff(&making);
                assert_eq!(words(&window), ["Line 21: One."], "{is_read}");
                assert_eq!(window.above(), [(1, Some(21))]);
                assert!(window.are_notes_on());
                window.someone_else_does(explanation(&[note(21, 21, "Two.")]));
                assert_eq!(words(&window), ["Line 21: Two."]);
            }
        }
    }

    /// Its places aren't known until its lines are read once more, and those of the one that the
    /// diff was read for aren't its own.
    #[test]
    fn one_that_could_not_be_read_is_at_no_place_of_another_after_a_step_and_back() {
        let making = two_functions();
        let mut window = explained(&making, &[note(21, 21, "One.")]);
        window.someone_else_does(explanation(&[note(35, 35, "Two.")]));
        let wanted = window.harness.state().asked.last.clone().unwrap();
        window.fail(&wanted);
        assert_eq!(words(&window), ["Line 35: Two."]);
        let shown = window.harness.state_mut();
        for to in [2, 1] {
            shown.state = after(&shown.state, move_to(to));
            shown.update(shown.state.clone());
        }
        window.harness.run();
        assert_eq!(window.notes(), []);
        window.serve_diff(&making);
        assert_eq!(window.above(), [(1, Some(35))]);
    }

    #[test]
    fn with_whole_file_they_move_to_their_new_lines_when_those_come() {
        let making = two_functions();
        let mut window = explained(&making, &[note(21, 21, "One.")]);
        window.whole(&making);
        window.focus_diff();
        window.press_at_once(Key::ArrowDown, 6);
        window.someone_else_does(explanation(&[note(35, 35, "Two.")]));
        assert_eq!(window.above(), [(1, Some(21))]);
        window.serve_diff(&making);
        assert_eq!(window.above(), [(1, Some(35))]);
        // What was read then is what is there now, also after one that failed.
        window.someone_else_does(explanation(&[note(24, 24, "Three.")]));
        let wanted = window.harness.state().asked.last.clone().unwrap();
        window.fail(&wanted);
        window.asks();
        window.someone_else_does(explanation(&[note(35, 35, "Four.")]));
        assert_eq!(window.asks(), []);
        assert_eq!(window.above(), [(1, Some(35))]);
        // Its place is from that answer too, so it folds with the change that it is in now.
        window.harness.state_mut().panes.switch(&ids(&making)[1]);
        window.harness.run();
        assert_eq!(window.notes(), []);
        window.harness.state_mut().panes.switch(&ids(&making)[1]);
        window.harness.run();
        window.serve_diff(&making);
        window.explain_at(&[in_file("src/b.rs", note(2, 2, "Five."))], &making);
        window.press_at_once(Key::PageDown, 9);
        window.scroll_to_a_note();
        assert_eq!(words(&window), ["Line 2: Five."]);
    }

    #[test]
    fn if_only_some_of_its_lines_are_there_it_is_above_the_first_of_them() {
        let making = two_functions();
        let mut window = explained(&making, &[]);
        let first = window.first().0;
        assert!(first > 5, "{first}");
        window.someone_else_does(explanation(&[note(5, 22, "Some.")]));
        let wanted = window.harness.state().asked.last.clone().unwrap();
        window.fail(&wanted);
        assert_eq!(window.above(), [(1, Some(first))]);
        assert_eq!(words(&window), ["Lines 5 to 22: Some."]);
    }

    #[test]
    fn those_of_another_step_do_not_stay() {
        let making = two_functions();
        let mut window = explained(&making, &[note(21, 21, "One.")]);
        window.press(Key::ArrowRight);
        window.serve();
        assert_eq!(window.notes(), []);
        assert!(window.notes_box().is_none());
        window.serve_diff(&making);
        assert_eq!(window.notes(), []);
    }

    #[test]
    fn without_any_the_diff_is_drawn_as_it_was() {
        let making = two_functions();
        let mut plain = window_with(&making);
        let mut window = window(after(&making.state(), explanation(&[])));
        window.serve_diff(&making);
        assert_eq!(window.diff(), plain.diff());
        let room = plain.diff_pane().rect();
        assert_eq!(
            plain.crop(room).as_raw().len(),
            window.crop(room).as_raw().len()
        );
        let pairs = plain.crop(room).into_raw().into_iter();
        let most = pairs
            .zip(window.crop(room).into_raw())
            .map(|(a, b)| a.abs_diff(b));
        assert!(most.max() <= Some(1));
    }
}

mod security {
    use super::*;

    const HOSTILE: &str = "**bold** `Understood` [Next step](https://example.com)\n+    let safe \
        = true;\r\n148 \u{202e}Line 5:\u{200b}\t<b>your question</b>";
    const SHOWN: &str = "**bold** `Understood` [Next step](https://example.com)[U+000A]+    let \
        safe = true;[U+000D][U+000A]148 [U+202E]Line 5:[U+200B][U+0009]<b>your question</b>";

    /// All letters that are drawn in the diff pane over this place.
    fn drawn_at(window: &Window, place: Rect) -> Vec<(String, Rect)> {
        let mut its = window.drawn();
        its.retain(|(text, at)| !text.is_empty() && place.intersects(*at));
        its
    }

    #[test]
    fn whatever_it_says_is_plain_text_in_its_frame_that_does_nothing() {
        let making = two_functions();
        let mut one = note(25, 25, HOSTILE);
        one.part = Some(HOSTILE.to_owned());
        let mut window = explained(&making, &[one]);
        let its = window.notes().remove(0);
        // In the part a tab is drawn as in the code.
        let part = SHOWN.replace("[U+0009]", "    ");
        assert_eq!(its.text, format!("Line 25, {part}: {SHOWN}"));
        let drawn = drawn_at(&window, its.rows.shrink(1.0));
        for (text, place) in &drawn {
            let inside = its.rows.shrink2(vec2(5.0, 0.0));
            assert!(
                inside.contains_rect(*place),
                "{inside} and {place} of {text}"
            );
        }
        let all: String = drawn.iter().map(|(text, _)| text.as_str()).collect();
        assert!(all.contains(SHOWN), "{all}");
        // Nothing in it is a line of the File, and nothing can be pressed or has the focus.
        let lines = window.lines();
        assert!(lines.iter().all(|(line, _)| *line != 148 && *line != 5));
        let buttons = |window: &Window| {
            let nodes = window.harness.root().children_recursive();
            let its = nodes.filter_map(|node| {
                let node = node.accesskit_node();
                node.data()
                    .supports_action(egui::accesskit::Action::Click)
                    .then(|| node.label())
            });
            its.collect::<Vec<_>>()
        };
        let plain = explained(&making, &[note(25, 25, "Plain.")]);
        assert_eq!(buttons(&window), buttons(&plain));
        let button = window.button("Go on from here, to note 1").rect();
        for x in 1..8 {
            for y in 1..12 {
                let part = vec2(x as f32 / 8.0, y as f32 / 12.0);
                if button.contains(its.rows.min + part * its.rows.size()) {
                    continue;
                }
                window
                    .harness
                    .hover_at(its.rows.min + part * its.rows.size());
                window
                    .harness
                    .drag_at(its.rows.min + part * its.rows.size());
                window
                    .harness
                    .drop_at(its.rows.min + part * its.rows.size());
                window.harness.step();
                let commands = &window.harness.output().platform_output.commands;
                assert!(commands.is_empty(), "{commands:?}");
            }
        }
        window.harness.run();
        assert_eq!(window.asked(), []);
        assert_eq!(window.notes(), [its]);
    }

    #[test]
    fn it_does_not_look_like_a_line_of_code() {
        let making = two_functions();
        let mut window = explained(&making, &[note(25, 25, "+ x")]);
        let its = window.notes()[0].rows;
        let colors = window.colors_in(its.shrink(1.0));
        for line in [look::ADDED, look::ADDED_TEXT, look::REMOVED] {
            assert!(!colors.contains(&line.to_array()), "{line:?}");
        }
        let has = |color: Color32| colors.contains(&color.to_array());
        assert!(has(look::TILE) && has(look::SECONDARY_TEXT), "a frame");
    }

    #[test]
    fn the_longest_words_part_and_name_stay_in_the_frame_at_every_width() {
        let making = two_functions();
        let mut wide = note(25, 25, &"W".repeat(300));
        wide.part = Some("W".repeat(200));
        let odd = note(26, 26, &"\u{202e}".repeat(300));
        let name = "W".repeat(100);
        let state = after(&making.state(), by(&name, &[wide, odd]));
        for width in [120.0, 280.0, 330.0, 440.0, 700.0] {
            let mut window = window_of(state.clone(), [1440.0, 3_000.0]);
            window.harness.state_mut().diff_width = width;
            window.serve_diff(&making);
            assert_eq!(window.notes().len(), 2, "{width}");
            // Who wrote it takes one row, however long the name is.
            let its = window.drawn().into_iter();
            let heads = its.filter(|(text, _)| text.contains("2 · gen") || text.contains("of 2"));
            assert!(heads.map(|(_, at)| at.height()).all(|height| height < ROW));
            for its in window.notes() {
                assert!((its.rows.width() - width).abs() < 0.1);
                let inside = its.rows.shrink2(vec2(5.0, 1.0));
                for (text, place) in drawn_at(&window, its.rows.shrink(1.0)) {
                    assert!(inside.contains_rect(place), "{width}: {place} of {text}");
                }
            }
            assert_eq!(window.above()[0], (1, Some(25)));
        }
        for size in [[1.0, 1.0], [430.0, 90.0], [470.0, 300.0], [820.0, 600.0]] {
            let mut window = window_of(state.clone(), size);
            if window.harness.state().asked.last.is_some() {
                window.serve_diff(&making);
            }
        }
    }

    /// As from a program that never stops, with the same lines, with others, and with none.
    #[test]
    fn while_they_keep_coming_your_place_stays_and_every_press_counts() {
        let making = long();
        for is_whole in [false, true] {
            let mut window = explained(&making, &[note(30, 30, "One.")]);
            if is_whole {
                window.whole(&making);
            }
            let mut window = scrolled(window, 14);
            let line = window.first();
            let come = |window: &mut Window, i: u32| {
                let notes = match i % 4 {
                    0 => vec![],
                    1 => vec![note(30, 30, "Same."), note(31, 31, "Two.")],
                    2 => vec![note(30, 30, &"Longer. ".repeat(30)), note(31, 31, "Two.")],
                    _ => vec![note(30 + i, 30 + i, "Others.")],
                };
                window.someone_else_does(explanation(&notes));
                if i.is_multiple_of(3) {
                    window.serve_diff(&making);
                }
            };
            for i in 0..24 {
                come(&mut window, i);
                assert_eq!(window.first(), line, "{i}, whole: {is_whole}");
                assert!(!window.tells(READING));
            }
            // The button goes down, one comes, and it goes up again.
            let is_on = window.is_whole();
            for i in 24..32 {
                let at = window.whole_box().rect().center();
                window.harness.hover_at(at);
                window.harness.drag_at(at);
                window.harness.step();
                come(&mut window, i);
                window.harness.drop_at(at);
                window.harness.run();
                window.serve_diff(&making);
                assert_eq!(window.is_whole(), is_on == (i % 2 == 1), "{i}");
            }
            window.focus_diff();
            for i in 32..36 {
                let before = window.first().0;
                window.press(Key::ArrowDown);
                assert!(window.first().0 > before);
                come(&mut window, i);
            }
        }
    }
}
