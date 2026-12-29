//! The way through the notes of an explanation, and the lines of the one that you are at (D-153,
//! D-167).

use std::ops::Range;

use core_rules::walk::AnnotationDraft;
use egui::{Event, Modifiers, PointerButton, Pos2, vec2};

use super::notes::{Told, by, explained, explanation, in_file, long, note, old, two_functions};
use super::place::{Line, Part, file};
use super::*;

const GO_ON: &str = "Go on from here";
/// The height of a row of the diff.
const ROW: f32 = 18.0;

impl Window {
    pub(super) fn go_through(&mut self, notes: usize) {
        self.click(&format!("Go through the code ({notes})"));
    }

    /// The names of all buttons of the notes, from the top down.
    fn its_buttons(&self) -> Vec<String> {
        let nodes = self.diff_pane().children_recursive();
        let is_it = |name: &String| {
            let parts = ["Next", "Back", GO_ON];
            let its = parts.iter().any(|part| name == part);
            its || name.contains(", to note ")
        };
        let mut its: Vec<_> = nodes
            .filter(|node| node.accesskit_node().role() == Role::Button)
            .filter_map(|node| Some((node.rect().min, node.accesskit_node().label()?)))
            .filter(|(_, name)| is_it(name))
            .collect();
        let place = |at: &Pos2| (at.y, at.x);
        its.sort_by(|(a, _), (b, _)| place(a).partial_cmp(&place(b)).unwrap());
        its.into_iter().map(|(_, name)| name).collect()
    }

    /// Where this button of a note is.
    fn its_button(&self, name: &str) -> Rect {
        let nodes = self.diff_pane().children_recursive();
        let is_it = |node: &Node<'_>| node.accesskit_node().label().as_deref() == Some(name);
        nodes.into_iter().find(is_it).unwrap().rect()
    }

    /// The number of the note in view that you are at, which alone has `Next` and `Back`.
    pub(super) fn at(&self) -> Option<usize> {
        let its = self.diff_pane();
        let nodes = its.children_recursive();
        let next = nodes.into_iter().find(|node| {
            let node = node.accesskit_node();
            let name = node.label().unwrap_or_default();
            node.role() == Role::Button && (name == "Next" || name.starts_with("Next, to note"))
        })?;
        let at = next.rect().center();
        let mut notes = self.notes().into_iter();
        let its = notes.find(|note| note.rows.contains(at)).unwrap();
        Some(number_of(&its))
    }

    /// The lines in view that are lit up.
    pub(super) fn lit(&mut self) -> Vec<Line> {
        let top = self.below_the_bar();
        let right = WINDOW[0];
        let bottom = self.diff_pane().rect().max.y;
        let picture = self.picture();
        let lines = self.lines().into_iter().filter(|(_, y)| {
            let middle = top + y + ROW / 2.0;
            // Behind all of a row, on its right, where nothing is written.
            let at = [right - 30.0, middle].map(|at| at.round() as u32);
            y + ROW > 0.0
                && middle < bottom
                && picture.get_pixel(at[0], at[1]).0 == look::LIT.to_array()
        });
        lines.map(|(line, _)| line).collect()
    }

    fn down_on(&mut self, name: &str) -> Pos2 {
        let at = self.button(name).rect().center();
        self.harness.hover_at(at);
        self.harness.drag_at(at);
        self.harness.step();
        at
    }

    fn up_at(&mut self, at: Pos2) {
        self.harness.drop_at(at);
        self.harness.run();
    }

    /// How many rows of code are in view below the note that you are at.
    fn code_below(&self) -> usize {
        let at = self.at().unwrap();
        let its = self.notes();
        let its = its.iter().find(|note| number_of(note) == at).unwrap();
        let bottom = self.diff_pane().rect().max.y;
        let from = its.rows.max.y - 1.0 - self.below_the_bar();
        let lines = self.lines().into_iter();
        let below = self.below_the_bar();
        lines
            .filter(|(_, y)| *y > from && below + y + ROW <= bottom)
            .count()
    }
}

/// The File with these lines and one Function, from one part to another.
fn with_one(parts: &[Part], function: Range<usize>) -> Made {
    file(parts, std::slice::from_ref(&function))
}

/// The same File at another path.
fn at(path: &str, mut made: Made) -> Made {
    made.path = path.to_owned();
    made
}

fn number_of(note: &Told) -> usize {
    note.name.split(' ').nth(1).unwrap().parse().unwrap()
}

/// Six notes over two Files, not in the order of their lines, and one of an old line.
fn six() -> (Making, Vec<AnnotationDraft>) {
    let first = [
        (' ', 20),
        ('+', 30),
        (' ', 60),
        ('-', 5),
        ('+', 30),
        (' ', 60),
    ];
    let second = [(' ', 20), ('+', 40), (' ', 90)];
    let making = Making::of(vec![
        file(&first, &[1..2, 3..5]),
        at("src/b.rs", with_one(&second, 1..2)),
        at("src/c.rs", file(&[('+', 60)], &[])),
    ]);
    let notes = vec![
        note(120, 121, "One."),
        in_file("src/b.rs", note(30, 32, "Two.")),
        note(21, 21, "Three."),
        old(note(81, 82, "Four.")),
        in_file("src/b.rs", note(55, 55, "Five.")),
        note(45, 45, "Six."),
    ];
    (making, notes)
}

/// The line right below each note in view, with its number.
fn below(window: &Window, number: usize) -> Option<Line> {
    let its = window.above().into_iter().find(|(its, _)| *its == number);
    its.unwrap().1
}

mod through_all {
    use super::*;

    const LINES: [&[Line]; 6] = [&[120, 121], &[30, 31, 32], &[21], &[-81, -82], &[55], &[45]];

    fn assert_at(window: &mut Window, number: usize) {
        assert_eq!(window.at(), Some(number));
        let lines = LINES[number - 1];
        assert_eq!(below(window, number), Some(lines[0]));
        assert_eq!(window.lit(), lines, "of {number}");
        let its = window.notes();
        let its = its.iter().find(|note| number_of(note) == number).unwrap();
        let top = its.rows.min.y - window.below_the_bar();
        assert!(top.abs() < 1.0, "{number}: {top}");
    }

    #[test]
    fn next_goes_through_six_notes_over_two_files_in_their_order_and_back_goes_back() {
        let (making, notes) = six();
        let ways: [fn(&mut Window, &str); 3] = [
            |window, name| window.click(name),
            |window, _| window.press(Key::Enter),
            |window, _| window.press(Key::Space),
        ];
        for way in ways {
            let mut window = explained(&making, &notes);
            window.asks();
            window.focus("Go through the code (6)");
            way(&mut window, "Go through the code (6)");
            for number in 1..6 {
                assert_at(&mut window, number);
                let next = format!("Next, to note {}", number + 1);
                assert_eq!(window.focused(), Some(next.clone()));
                way(&mut window, &next);
            }
            assert_at(&mut window, 6);
            for number in (1..6).rev() {
                let back = format!("Back, to note {number}");
                if number == 5 {
                    assert_eq!(window.focused(), Some(back.clone()), "at the last");
                }
                window.focus(&back);
                way(&mut window, &back);
                assert_at(&mut window, number);
            }
            assert_eq!(window.asked(), [], "no command is sent");
            assert_eq!(window.asks(), [], "nothing is read");
            assert_eq!(window.harness.state().went_to, [], "the map stays");
        }
    }

    #[test]
    fn with_whole_file_it_is_the_same() {
        let (making, notes) = six();
        let mut window = explained(&making, &notes);
        window.whole(&making);
        window.go_through(6);
        window.asks();
        for number in 1..6 {
            assert_at(&mut window, number);
            window.click(&format!("Next, to note {}", number + 1));
        }
        assert_at(&mut window, 6);
        assert_eq!(window.asks(), []);
    }

    #[test]
    fn go_on_from_here_makes_it_the_one_you_are_at() {
        let making = two_functions();
        let notes = [
            note(21, 21, "One."),
            note(33, 33, "Two."),
            note(39, 39, "Three."),
        ];
        let mut window = explained(&making, &notes);
        let from_here = |n| format!("{GO_ON}, to note {n}");
        assert_eq!(window.its_buttons(), [1, 2, 3].map(from_here));
        assert_eq!(window.at(), None);
        assert!(window.lit().is_empty());
        window.click(&from_here(2));
        assert_eq!(window.at(), Some(2));
        assert_eq!(window.lit(), [33]);
        let next = "Next, to note 3".to_owned();
        assert_eq!(window.focused(), Some(next.clone()));
        window.press_at_once(Key::PageUp, 9);
        let all = [
            from_here(1),
            "Back, to note 1".to_owned(),
            next,
            from_here(3),
        ];
        assert_eq!(window.its_buttons(), all);
    }

    #[test]
    fn a_single_one_has_both_buttons_and_they_do_nothing() {
        let making = two_functions();
        let mut window = explained(&making, &[note(33, 33, "One.")]);
        window.go_through(1);
        assert_eq!(window.its_buttons(), ["Back", "Next"]);
        assert_eq!(window.focused().as_deref(), Some("Back"));
        let place = window.first();
        for name in ["Back", "Next"] {
            let at = window.its_button(name).center();
            window.harness.hover_at(at);
            window.harness.drag_at(at);
            window.harness.step();
            window.up_at(at);
            window.press(Key::Enter);
            assert_eq!(window.first(), place);
            assert_eq!(window.at(), Some(1));
        }
    }

    #[test]
    fn the_button_is_there_only_with_notes() {
        let making = two_functions();
        let mut window = explained(&making, &[]);
        assert!(
            !window
                .drawn()
                .iter()
                .any(|(text, _)| text.starts_with("Go through"))
        );
        window.explain_at(&[note(33, 33, "One.")], &making);
        let its = window.button("Go through the code (1)").rect();
        let words = window.place_of("What changed");
        assert!(its.min.y > words.max.y + 11.0, "below the frame");
        assert!((its.width() - (STEPS - 48.0)).abs() < 1.0);
        window.explain_at(&[], &making);
        assert!(
            !window
                .drawn()
                .iter()
                .any(|(text, _)| text.starts_with("Go through"))
        );
    }

    #[test]
    fn tab_goes_from_note_to_note_and_the_arrows_from_the_top_down() {
        let making = two_functions();
        let notes = [note(22, 22, "One."), note(33, 33, "Two.")];
        let mut window = explained(&making, &notes);
        window.click(&format!("{GO_ON}, to note 1"));
        window.press_at_once(Key::PageUp, 9);
        window.whole_box().focus();
        window.harness.run();
        let mut names = Vec::new();
        for _ in 0..9 {
            window.press(Key::Tab);
            names.push(window.focused().unwrap_or_default());
        }
        let at = |start: &str| {
            let its = names.iter().position(|name| name.starts_with(start));
            its.unwrap_or_else(|| panic!("{start}: {names:?}"))
        };
        let order = [at("Back"), at("Next, to"), at("function f1"), at(GO_ON)];
        assert!(order.is_sorted(), "{names:?}");
        assert!(at("function f0") < at("Back") || !names.contains(&"function f0".to_owned()));
    }
}

mod what_opens {
    use super::*;

    #[test]
    fn its_file_and_the_changes_of_its_lines_are_opened_and_nothing_else() {
        let making = two_functions();
        // Lines of both Functions, then one that didn't change.
        let notes = [
            note(29, 32, "Both."),
            note(35, 35, "One."),
            note(50, 50, "Near."),
        ];
        for is_whole in [false, true] {
            let mut window = explained(&making, &notes);
            if is_whole {
                window.whole(&making);
            }
            window.click("Fold all");
            window.serve_diff(&making);
            let files = window.all_arrows();
            let path = files[0].0.clone();
            window.switch(&path);
            window.serve_diff(&making);
            window.go_through(3);
            window.serve_diff(&making);
            assert_eq!(window.at(), Some(1), "whole: {is_whole}");
            assert_eq!(window.lit(), [29, 30, 31, 32]);
            if is_whole {
                // Its place is known only once the lines are there.
                let top = window.notes()[0].rows.min.y - window.below_the_bar();
                assert!(top.abs() < 1.0, "{top}");
            }
            window.press_at_once(Key::PageUp, 9);
            let now = window.all_arrows();
            let open: Vec<_> = now.iter().map(|its| its.2).collect();
            // The path and both, and in the two other Files all as it was.
            assert_eq!(open[..3], [true; 3], "{now:?}");
            assert!(now[3..].iter().all(|its| files.contains(its)), "{now:?}");
        }
    }

    /// The service leaves the change out if it read too many lines to say it (D-159).
    #[test]
    fn a_change_that_is_only_known_from_the_lines_there_is_opened_too() {
        let parts = [(' ', 20), ('+', 5), (' ', 5), (' ', 30)];
        let making = Making::of(vec![
            with_one(&parts, 1..3),
            Made::counted("src/b.rs", 0, 3),
        ]);
        let mut window = super::super::window(after(
            &making.state(),
            explanation(&[note(27, 27, "Not changed.")]),
        ));
        let mut answer = making.answer(window.harness.state().asked.last.as_ref().unwrap());
        assert!(answer.annotated[0].change.take().is_some());
        window.read(answer);
        window.click("Fold all");
        assert_eq!(window.notes(), []);
        window.go_through(1);
        assert_eq!((window.at(), window.lit()), (Some(1), vec![27]));

        // With every line of the File there nothing says which change it is. Its File is opened.
        let far = after(&making.state(), explanation(&[note(50, 50, "Far.")]));
        let mut window = super::super::window(far);
        window.press_whole();
        let answer = |window: &mut Window| {
            let wanted = window.harness.state().asked.last.clone().unwrap();
            let mut answer = making.answer(&wanted);
            answer.annotated[0].change = None;
            window.read(answer);
        };
        answer(&mut window);
        let path = window.all_arrows()[0].0.clone();
        window.switch(&path);
        answer(&mut window);
        window.go_through(1);
        answer(&mut window);
        assert_eq!((window.at(), window.lit()), (Some(1), vec![50]));
    }

    #[test]
    fn the_other_changes_of_its_file_stay_folded() {
        let making = two_functions();
        let mut window = explained(&making, &[note(35, 35, "One.")]);
        window.click("Fold all");
        window.go_through(1);
        assert_eq!(window.at(), Some(1));
        window.press_at_once(Key::PageUp, 9);
        let open: Vec<_> = window.arrows().into_iter().map(|its| its.1).collect();
        assert_eq!(open[..2], [false, true]);
    }

    #[test]
    fn it_turns_the_notes_on_and_puts_the_description_away() {
        let making = two_functions();
        let mut window = explained(&making, &[note(35, 35, "One.")]);
        window.press_notes();
        window.click(ABOUT);
        window.go_through(1);
        assert!(window.are_notes_on());
        assert_eq!(window.at(), Some(1));
        assert_eq!(window.lit(), [35]);
        assert_eq!(window.focused().as_deref(), Some("Back"));
        assert_eq!(window.asked(), []);
        // Also if you are at it already.
        window.press_notes();
        assert_eq!(window.lit(), [] as [Line; 0]);
        window.go_through(1);
        assert_eq!(window.lit(), [35]);
        let second = ids(&making)[1].clone();
        window.harness.state_mut().panes.switch(&second);
        window.harness.run();
        assert_eq!(window.lit(), [] as [Line; 0]);
        window.go_through(1);
        assert_eq!(window.lit(), [35]);
    }

    /// The steps pane is low, and the explanation is above it.
    #[test]
    fn with_tab_the_button_comes_into_view() {
        let making = two_functions();
        let mut window = explained(&making, &[note(35, 35, "One.")]);
        window.resize(330.0, DIFF);
        let button = "Go through the code (1)";
        let is_in_view = |window: &Window| {
            let its = window.button(button).rect();
            its.min.y >= 60.0 && its.max.y <= window.button("Next step").rect().min.y
        };
        assert!(!is_in_view(&window));
        for _ in 0..12 {
            if window.focused().as_deref() != Some(button) {
                window.press(Key::Tab);
            }
        }
        assert_eq!(window.focused().as_deref(), Some(button));
        assert!(is_in_view(&window), "{}", window.button(button).rect());
    }

    #[test]
    fn pressed_before_the_diff_is_there_it_goes_there_when_it_comes() {
        let making = two_functions();
        let notes = [note(35, 35, "One."), note(21, 21, "Two.")];
        let mut window = window(after(&making.state(), explanation(&notes)));
        window.go_through(2);
        assert_eq!(window.notes(), []);
        window.serve_diff(&making);
        assert_eq!(window.at(), Some(1));
        assert_eq!(window.lit(), [35]);
        assert_eq!(window.focused().as_deref(), Some("Next, to note 2"));
        // Pressed at other words about the same lines, which came while those were read.
        let mut window = super::super::window(after(&making.state(), explanation(&notes)));
        window.someone_else_does(explanation(&[note(35, 35, "Other."), notes[1].clone()]));
        window.go_through(2);
        window.serve_diff(&making);
        assert_eq!(window.at(), Some(1));
        // Pressed at other lines, which are read after those of the one before.
        let mut window = super::super::window(after(&making.state(), explanation(&notes)));
        window.someone_else_does(explanation(&[note(24, 24, "Other."), notes[1].clone()]));
        window.go_through(2);
        window.serve_diff(&making);
        assert_eq!((window.at(), window.notes().len()), (None, 2));
        window.serve_diff(&making);
        assert_eq!((window.at(), window.lit()), (Some(1), vec![24]));
    }

    #[test]
    fn it_goes_there_also_if_the_lines_can_not_be_read_or_are_not_there() {
        let making = two_functions();
        let mut window = explained(&making, &[]);
        let gone = in_file("src/gone.rs", note(3, 3, "Nowhere."));
        window.someone_else_does(explanation(&[note(35, 35, "One."), gone]));
        window.go_through(2);
        assert_eq!(window.at(), None);
        let wanted = window.harness.state().asked.last.clone().unwrap();
        window.fail(&wanted);
        assert_eq!(window.at(), Some(1));
        assert_eq!(window.lit(), [35]);
        window.click("Next, to note 2");
        assert_eq!(window.at(), Some(2));
        assert!(window.lit().is_empty());
        let its = window.notes().remove(0);
        assert_eq!(its.name, "Note 2 of 2, generated by Claude");
        assert!((its.rows.min.y - window.below_the_bar()).abs() < 1.0);
    }

    #[test]
    fn scrolling_or_folding_before_it_is_there_calls_it_off() {
        let making = two_functions();
        let notes = [note(35, 35, "One.")];
        for key in [Key::ArrowDown, Key::PageDown] {
            let mut window = explained(&making, &[note(22, 22, "Old.")]);
            window.someone_else_does(explanation(&notes));
            window.go_through(1);
            window.focus_diff();
            window.press(key);
            let line = window.first().0;
            window.serve_diff(&making);
            assert_eq!(window.first().0, line);
            assert_eq!(window.at(), None);
            assert!(window.lit().is_empty());
        }
    }
}

mod the_focus {
    use super::*;

    #[test]
    fn it_stays_where_you_put_it_meanwhile() {
        let making = two_functions();
        let mut window = explained(&making, &[]);
        window.someone_else_does(explanation(&[note(35, 35, "One.")]));
        window.go_through(1);
        window.whole_box().focus();
        window.harness.run();
        window.serve_diff(&making);
        assert_eq!(window.at(), Some(1));
        assert_eq!(window.focused().as_deref(), Some(WHOLE));
    }

    /// The button that you pressed can go away before the note is there.
    #[test]
    fn it_gets_there_also_if_what_you_pressed_is_gone() {
        let making = two_functions();
        let mut window = explained(&making, &[note(21, 21, "Old.")]);
        window.someone_else_does(explanation(&[note(35, 35, "One.")]));
        window.focus("Go through the code (1)");
        window.press(Key::Enter);
        window.someone_else_does(explanation(&[]));
        assert_eq!(window.focused().as_deref(), Some("Steps"));
        let wanted = window.harness.state().asked.last.clone().unwrap();
        window.answer(&wanted, &making);
        assert_eq!(window.at(), Some(1));
        assert_eq!(window.focused().as_deref(), Some("Back"));
    }

    #[test]
    fn it_goes_to_the_diff_when_its_note_goes_and_stays_when_only_its_words_do() {
        let making = two_functions();
        let notes = [note(33, 33, "One."), note(35, 35, "Two.")];
        type Does = fn(&mut Window, &Making);
        let cases: [(&str, Does); 4] = [
            ("scrolled away", |window, _| {
                window.press_at_once(Key::PageDown, 9)
            }),
            ("folded", |window, making| {
                let second = ids(making)[1].clone();
                window.harness.state_mut().panes.switch(&second);
                window.harness.run();
            }),
            ("put away", |window, _| window.press_notes()),
            ("replaced", |window, making| window.explain_at(&[], making)),
        ];
        for (name, does) in cases {
            let mut window = explained(&making, &notes);
            window.go_through(2);
            assert_eq!(window.focused().as_deref(), Some("Next, to note 2"));
            window.resize(330.0, DIFF);
            window.someone_else_does(explanation(&[
                note(33, 33, "Other."),
                note(35, 35, "Words."),
            ]));
            assert_eq!(window.focused().as_deref(), Some("Next, to note 2"));
            does(&mut window, &making);
            let focused = window.focused().unwrap();
            let to = if name == "put away" { "Notes" } else { "Diff" };
            assert!(focused.starts_with(to), "{name}: {focused}");
        }
    }

    /// Of the two buttons one is left, and it can be told by its id, so that the focus stays.
    #[test]
    fn next_or_back_becomes_go_on_from_here_and_keeps_it() {
        let making = two_functions();
        let notes = [
            note(33, 33, "One."),
            note(35, 35, "Two."),
            note(37, 37, "Three."),
        ];
        for name in ["Next, to note 3", "Back, to note 1"] {
            let mut window = explained(&making, &notes);
            window.go_through(3);
            window.click("Next, to note 2");
            window.focus(name);
            // The line of the second is another one, so you are at none.
            let mut others = notes.clone();
            others[1] = note(36, 36, "Two.");
            window.explain_at(&others, &making);
            assert_eq!(window.at(), None);
            let expected = format!("{GO_ON}, to note 2");
            assert_eq!(window.focused(), Some(expected), "{name}");
        }
    }

    /// Tab goes there from the arrow above it, with more and more of the note below the edge.
    #[test]
    fn a_button_that_gets_it_brings_its_note_into_view() {
        let making = two_functions();
        let mut cut_off = 0;
        for height in (300..480).step_by(18) {
            let mut window = explained(&making, &[note(24, 24, "One.")]);
            window.resize(height as f32, DIFF);
            window.focus_diff();
            let bottom = window.diff_pane().rect().max.y;
            let before = window.notes();
            let is_there =
                |window: &Window| window.focused().unwrap_or_default().starts_with(GO_ON);
            for _ in 0..12 {
                if !is_there(&window) {
                    window.press(Key::Tab);
                }
            }
            // Out of view it isn't among them (D-95).
            if !is_there(&window) {
                assert_eq!(before.len(), 0, "{height}");
                continue;
            }
            let its = window.notes()[0].rows;
            assert!(its.max.y <= bottom + 0.5, "{height}: {its}");
            assert!(its.min.y >= window.below_the_bar() - 0.5, "{height}: {its}");
            cut_off += usize::from(before.iter().any(|its| its.rows.max.y > bottom + 0.5));
        }
        assert!(cut_off > 1);
    }
}

/// How long you are at a note, and with that what is lit up.
mod at_it {
    use super::*;

    fn at_the_second() -> (Making, Window) {
        let making = two_functions();
        let notes = [
            note(22, 22, "One."),
            note(33, 34, "Two."),
            note(100, 100, "Three."),
        ];
        let mut window = explained(&making, &notes);
        window.click(&format!("{GO_ON}, to note 2"));
        assert_eq!(window.lit(), [33, 34]);
        (making, window)
    }

    #[test]
    fn with_the_notes_off_or_its_change_folded_nothing_is_lit_and_both_come_back() {
        let (making, mut window) = at_the_second();
        window.press_notes();
        assert_eq!((window.at(), window.lit()), (None, vec![]));
        window.press_notes();
        assert_eq!((window.at(), window.lit()), (Some(2), vec![33, 34]));
        let second = ids(&making)[1].clone();
        for is_there in [false, true] {
            window.harness.state_mut().panes.switch(&second);
            window.harness.run();
            assert_eq!(window.at().is_some(), is_there);
            assert_eq!(window.lit().is_empty(), !is_there);
        }
    }

    #[test]
    fn scrolling_next_change_and_whole_file_do_not_end_it() {
        let (making, mut window) = at_the_second();
        window.focus_diff();
        window.press(Key::ArrowDown);
        window.whole(&making);
        assert_eq!(window.lit(), [33, 34]);
        window.whole(&making);
        assert_eq!(window.lit(), [33, 34]);
        window.click("Next change");
        // It folded the change that it left.
        window.click("Unfold all");
        window.focus_diff();
        window.press_at_once(Key::PageUp, 9);
        assert_eq!((window.at(), window.lit()), (Some(2), vec![33, 34]));
    }

    /// A cut one is lower than it will be, so where it stood says nothing of what comes.
    #[test]
    fn another_explanation_while_a_cut_note_is_at_the_top_leaves_the_line_below_there() {
        let making = long();
        let mut window = explained(&making, &[note(33, 33, "One."), note(36, 36, "Two.")]);
        window.go_through(2);
        window.focus_diff();
        let is_at_top = |window: &Window| {
            let its = window.notes();
            let is_it = |first: &Told| {
                number_of(first) == 2 && first.rows.min.y - window.below_the_bar() < 0.5
            };
            its.first().is_some_and(is_it)
        };
        for _ in 0..40 {
            if !is_at_top(&window) {
                window.press(Key::ArrowDown);
            }
        }
        assert!(is_at_top(&window));
        window.explain_at(&[note(90, 90, "Other.")], &making);
        assert_eq!(window.lines()[0].0, 36);
        assert!(window.lines()[0].1.abs() < 1.0, "{:?}", window.lines()[0]);
    }

    /// By the bar and from the map alike.
    #[test]
    fn a_change_that_you_go_to_has_the_notes_above_its_first_line_in_view() {
        let making = long();
        let first = 121;
        let notes = [
            note(first, first, "One."),
            note(first + 1, first + 1, "Two."),
            note(first, first + 2, "Three."),
        ];
        let numbers = |window: &Window| -> Vec<_> {
            let its = window.notes();
            its.iter()
                .map(|its| (number_of(its), its.rows.min.y - window.below_the_bar()))
                .collect()
        };
        let mut window = explained(&making, &notes);
        window.click("Next change");
        window.click("Next change");
        let there = numbers(&window);
        assert_eq!(there[0].0, 1);
        assert!(there[0].1.abs() < 1.0, "{there:?}");
        assert_eq!(there[1].0, 3);
        let mut window = explained(&making, &notes);
        let second = ids(&making)[1].clone();
        window.harness.state_mut().panes.select(&second);
        window.harness.run();
        assert_eq!(numbers(&window)[0], there[0]);
    }

    /// With nothing of its note in view its lines are lit all the same.
    #[test]
    fn its_lines_stay_lit_when_the_note_is_scrolled_away() {
        let (_, mut window) = at_the_second();
        window.focus_diff();
        window.resize(330.0, DIFF);
        for _ in 0..9 {
            if window.at().is_some() {
                window.press(Key::ArrowDown);
            }
        }
        assert_eq!(window.at(), None, "{:?}", window.lines());
        assert!(window.lit().contains(&34));
    }

    #[test]
    fn another_explanation_keeps_you_at_it_if_its_lines_are_the_same() {
        let (making, mut window) = at_the_second();
        let one = note(22, 22, "Other.");
        let two = note(33, 34, "Other.");
        window.explain_at(&[one.clone(), two.clone()], &making);
        assert_eq!((window.at(), window.lit()), (Some(2), vec![33, 34]));
        assert!(window.its_buttons().contains(&"Next".to_owned()));
        // The same with other words at once.
        window.someone_else_does(explanation(&[one.clone(), note(33, 34, "New.")]));
        assert_eq!(window.at(), Some(2));
        // At another number it is another one.
        window.explain_at(&[two, one.clone()], &making);
        assert_eq!((window.at(), window.lit()), (None, vec![]));
        window.explain_at(&[one.clone(), note(33, 34, "Two.")], &making);
        assert_eq!(window.at(), None, "it doesn't come back by itself");
        window.click(&format!("{GO_ON}, to note 2"));
        window.explain_at(&[one], &making);
        assert_eq!((window.at(), window.lit()), (None, vec![]));
    }

    /// To free a large one takes longer than a frame (FU-0141).
    #[test]
    fn the_diff_of_the_step_before_is_for_another_thread_to_free() {
        let (making, mut window) = at_the_second();
        assert_eq!(window.harness.state().asked.freed, []);
        let there = making.answer(window.harness.state().asked.last.as_ref().unwrap());
        window.press(Key::ArrowRight);
        window.serve();
        assert_eq!(window.harness.state().asked.freed, [there]);
    }

    #[test]
    fn another_step_ends_it() {
        let (making, mut window) = at_the_second();
        for key in [Key::ArrowRight, Key::ArrowLeft] {
            window.press(key);
            window.serve();
            window.serve_diff(&making);
        }
        assert_eq!((window.at(), window.lit()), (None, vec![]));
        assert!(!window.notes().is_empty());
    }

    /// The name above the diff would be of a Function that isn't on the screen.
    #[test]
    fn what_the_map_led_to_is_not_named_any_more() {
        let making = two_functions();
        let mut window = explained(&making, &[note(33, 33, "One.")]);
        let first = ids(&making)[0].clone();
        window.harness.state_mut().panes.select(&first);
        window.harness.run();
        assert_ne!(window.marked(), Vec::<String>::new());
        window.go_through(1);
        assert_eq!(window.marked(), Vec::<String>::new());
    }

    #[test]
    fn lit_lines_have_dark_letters_a_bar_and_their_own_sign() {
        let parts = [(' ', 5), ('-', 2), ('+', 2), (' ', 9)];
        let making = Making::of(vec![file(&parts, &[])]);
        let notes = [note(5, 7, "New."), old(note(5, 7, "Old."))];
        let mut window = explained(&making, &notes);
        window.go_through(2);
        assert_eq!(window.lit(), [5, 6, 7]);
        assert_eq!(window.color_of("+"), look::ADDED_TEXT);
        let place = |window: &Window, line: Line| {
            let its = window.lines().into_iter().find(|(its, _)| *its == line);
            window.below_the_bar() + its.unwrap().1
        };
        let y = place(&window, 6);
        let left = WINDOW[0] - DIFF;
        let bar = Rect::from_min_size(pos2(left, y + 2.0), vec2(3.0, 14.0));
        assert_eq!(
            window.colors_in(bar).into_iter().collect::<Vec<_>>(),
            [look::TEXT.to_array()]
        );
        let y = place(&window, 8);
        let bar = Rect::from_min_size(pos2(left, y + 2.0), vec2(3.0, 14.0));
        assert!(!window.colors_in(bar).contains(&look::TEXT.to_array()));
        window.click("Next, to note 2");
        assert_eq!(window.lit(), [5, -6, -7]);
        assert_eq!(window.color_of("-"), look::REMOVED_TEXT);
    }

    /// A line with the same number in another File isn't one of its own.
    #[test]
    fn no_line_of_another_file_is_lit() {
        let small = [(' ', 2), ('+', 2), (' ', 2)];
        let making = Making::of(vec![
            with_one(&small, 1..2),
            at("src/b.rs", with_one(&small, 1..2)),
        ]);
        let mut window = explained(&making, &[note(3, 3, "One.")]);
        window.go_through(1);
        assert_eq!(
            window.lines().iter().filter(|(line, _)| *line == 3).count(),
            2
        );
        assert_eq!(window.lit(), [3]);
    }
}

mod code_in_view {
    use super::*;

    const LOW: [f32; 2] = [1440.0, 560.0 + BAR];

    /// Notes at 148, 149, 149 and 150 as those of #259, each as long as they get.
    #[test]
    fn six_rows_of_code_at_least_are_below_the_note_you_are_at() {
        let parts = [(' ', 140), ('+', 30), (' ', 60)];
        let making = Making::of(vec![
            with_one(&parts, 1..2),
            Made::counted("src/b.rs", 0, 3),
        ]);
        let words = "What happens here, in words. ".repeat(11);
        let words = &words[..300];
        let one = |first, last| note(first, last, words);
        let at = [one(148, 148), one(149, 149), one(149, 149), one(150, 150)];
        // That is how the Claude app calls itself.
        let writers = ["Claude", "Claude (local-agent-mode-orrery)"];
        let each = writers.map(|writer| [(writer, false), (writer, true)]);
        for (writer, is_whole) in each.into_iter().flatten() {
            let state = after(&making.state(), by(writer, &at));
            let mut window = window_of(state, LOW);
            window.serve_diff(&making);
            if is_whole {
                window.whole(&making);
            }
            window.go_through(4);
            for number in 1..=4 {
                assert_eq!(window.at(), Some(number));
                let rows = window.code_below();
                assert!(rows >= 6, "{rows} at {number}, whole: {is_whole}, {writer}");
                if number < 4 {
                    window.click(&format!("Next, to note {}", number + 1));
                }
            }
        }
    }

    fn heights(window: &Window) -> Vec<(usize, f32)> {
        let notes = window.notes();
        let its = notes.iter();
        its.map(|its| (number_of(its), (its.rows.height() / ROW).round()))
            .collect()
    }

    /// Those above it, those further down and all of them while you are at none are whole.
    #[test]
    fn only_those_among_its_lines_or_near_below_are_cut_to_their_first_line() {
        let making = two_functions();
        let notes = [
            note(21, 21, "Above."),
            note(22, 22, "Yours."),
            note(22, 22, "Same."),
            note(32, 32, "The twelfth row below stands under this one."),
            note(33, 33, "The one after it."),
            note(34, 34, "Before the thirteenth."),
        ];
        let mut window = super::super::window_of(
            after(&making.state(), explanation(&notes)),
            [1440.0, 1_600.0],
        );
        window.serve_diff(&making);
        let whole = heights(&window);
        assert!(whole.iter().all(|(_, rows)| *rows > 2.0), "{whole:?}");
        window.click(&format!("{GO_ON}, to note 2"));
        let cut: Vec<_> = heights(&window)
            .into_iter()
            .filter(|(_, rows)| *rows == 2.0)
            .map(|(number, _)| number)
            .collect();
        // From 22 on the twelfth row of code is 33.
        assert_eq!(cut, [3, 4, 5]);
        // Whoever can't see it hears all of one that is cut, and it can be gone to.
        let told = window.notes();
        assert_eq!(told[2].text, "Line 22: Same.");
        assert!(
            !window
                .drawn()
                .iter()
                .any(|(text, _)| text.contains("Same."))
        );
        window.click(&format!("{GO_ON}, to note 3"));
        assert!(
            window
                .drawn()
                .iter()
                .any(|(text, _)| text.contains("Same."))
        );
    }

    #[test]
    fn each_row_of_a_long_line_counts() {
        let long = format!("+{}", "x".repeat(400));
        let rows = [&long[..], &long, "+x", "+x", "+x", "+x"];
        let making = Making::of(vec![Made::new("src/a.rs", 40, &[(11, &rows)])]);
        let notes = [
            note(11, 11, "Yours."),
            note(12, 12, "Near."),
            note(14, 14, "Far."),
        ];
        let mut window = explained(&making, &notes);
        window.go_through(3);
        let heights = heights(&window);
        assert_eq!(heights[1], (2, 2.0));
        assert!(heights[2].1 > 2.0, "{heights:?}");
    }

    #[test]
    fn lines_with_the_same_numbers_in_the_next_file_are_not_its_own() {
        let small = [(' ', 2), ('+', 20), (' ', 2)];
        let making = Making::of(vec![
            with_one(&small, 1..2),
            at("src/b.rs", with_one(&small, 1..2)),
        ]);
        let notes = [
            note(20, 22, "Yours."),
            in_file("src/b.rs", note(20, 20, "Far.")),
        ];
        let mut window = super::super::window_of(
            after(&making.state(), explanation(&notes)),
            [1440.0, 1_600.0],
        );
        window.serve_diff(&making);
        window.go_through(2);
        assert!(heights(&window)[1].1 > 2.0, "{:?}", heights(&window));
    }

    #[test]
    fn one_inside_its_lines_is_cut_however_far_down() {
        let making = two_functions();
        let notes = [
            note(21, 38, "Long."),
            note(37, 37, "In."),
            note(39, 39, "After."),
        ];
        let mut window = super::super::window_of(
            after(&making.state(), explanation(&notes)),
            [1440.0, 1_600.0],
        );
        window.serve_diff(&making);
        window.go_through(3);
        let heights: Vec<_> = heights(&window).into_iter().map(|(_, rows)| rows).collect();
        assert_eq!(heights[1], 2.0);
        assert!(heights[2] > 2.0, "{heights:?}");
    }

    /// It has as much room as `2 of 2 · generated by Claude` takes, and a letter more.
    #[test]
    fn a_long_name_sends_the_buttons_below_hardly_sooner_than_a_short_one() {
        let making = two_functions();
        let notes = [note(22, 22, "One."), note(33, 33, "Two.")];
        let first_beside = |writer| {
            let state = after(&making.state(), by(writer, &notes));
            let mut window = window_of(state, [1440.0, 900.0 + BAR]);
            window.serve_diff(&making);
            let mut widths = (56..90).map(|fives| fives as f32 * 5.0);
            let is_beside = |width: &f32| {
                window.resize(900.0, *width);
                let its = window.notes().remove(0);
                let button = window.its_button(&format!("{GO_ON}, to note 1"));
                button.min.y - its.rows.min.y < 12.0
            };
            widths.find(is_beside).unwrap()
        };
        let [short, long] = ["Claude", "Claude (local-agent-mode-orrery)"].map(first_beside);
        assert!((5.0..=15.0).contains(&(long - short)), "{short}, {long}");
    }

    /// In a narrow pane who wrote it can be read all the same.
    #[test]
    fn the_buttons_go_below_the_first_line_if_they_do_not_fit() {
        let making = two_functions();
        let notes = [note(22, 22, "One."), note(33, 33, "Two.")];
        for width in [280.0, 330.0, 440.0, 700.0] {
            let mut window = explained(&making, &notes);
            window.resize(900.0, width);
            window.click(&format!("{GO_ON}, to note 1"));
            window.press_at_once(Key::PageUp, 9);
            let head = window.place_of("1 of 2 · generated by Claude");
            let frame = window.notes()[0].rows.shrink2(vec2(5.0, 4.0));
            for name in ["Back", "Next, to note 2"] {
                let its = window.its_button(name);
                assert!(frame.contains_rect(its), "{width}: {its} in {frame}");
                assert!(!its.intersects(head), "{width}");
            }
        }
        // A long name gives way to them, but not its start.
        let state = after(
            &making.state(),
            by("Claude (local-agent-mode-orrery)", &notes),
        );
        for (width, is_beside) in [(280.0, false), (440.0, true)] {
            let mut window = window_of(state.clone(), [1440.0, 900.0 + BAR]);
            window.serve_diff(&making);
            window.resize(900.0, width);
            window.go_through(2);
            window.press_at_once(Key::PageUp, 9);
            let its = window.notes().remove(1);
            assert_eq!(
                its.name,
                "Note 2 of 2, generated by Claude (local-agent-mode-orrery)"
            );
            let button = window.its_button(&format!("{GO_ON}, to note 2"));
            assert_eq!(button.min.y - its.rows.min.y < 12.0, is_beside, "{width}");
            let head = window.place_of("2 of 2 · generated by Claude (local-agent-mode-orrery)");
            assert!(!button.intersects(head), "{width}: {button}, {head}");
            assert!(!is_beside || button.min.x - head.max.x >= 7.5, "{width}");
        }
        // With no room for both they are below each other.
        let mut window = explained(&making, &notes);
        window.resize(900.0, 120.0);
        window.go_through(2);
        window.press_at_once(Key::PageUp, 9);
        let frame = window.notes()[0].rows.shrink2(vec2(5.0, 4.0));
        let [back, next] = ["Back", "Next, to note 2"].map(|name| window.its_button(name));
        assert!(frame.contains_rect(back) && frame.contains_rect(next));
        assert!(back.max.y < next.min.y, "{back}, {next}");
    }
}

/// With the note that you are at, one above it, one that is cut, and lines that are lit: new, gone
/// and unchanged.
#[test]
fn given_an_explanation_with_notes_when_you_are_at_one_then_the_panes_match_the_stored_image() {
    let parts = [(' ', 14), ('-', 2), ('+', 4), (' ', 30)];
    let making = Making::of(vec![with_one(&parts, 1..3)]);
    let mut one = note(12, 12, "The way in: what comes here was looked at before.");
    one.part = Some("line".to_owned());
    let notes = [
        one,
        note(
            14,
            16,
            "Here it is decided. If it isn't found, the next line is never reached.",
        ),
        old(note(15, 16, "This is how it was before.")),
        note(18, 18, "And this gives it back."),
    ];
    let mut window = explained(&making, &notes);
    window.go_through(4);
    window.click("Next, to note 2");
    window.focus_diff();
    window.press_at_once(Key::PageUp, 9);
    let picture = window.picture();
    assert_matches_stored(&picture, window.is_the_gates_driver, "notes");
}

mod security {
    use super::*;

    const BUTTONS: [&str; 4] = [
        "Go through the code (3)",
        "Next, to note 3",
        "Back, to note 1",
        "Go on from here, to note 3",
    ];

    fn notes(words: &str) -> [AnnotationDraft; 3] {
        [22, 33, 38].map(|line| note(line, line, words))
    }

    /// You are at the second and see all three.
    fn at_the_second(making: &Making) -> Window {
        let mut window = explained(making, &notes("One."));
        window.click(&format!("{GO_ON}, to note 2"));
        window.focus_diff();
        window.press_at_once(Key::PageUp, 9);
        assert_eq!(window.notes().len(), 3);
        window
    }

    /// With the pointer it is for what was there when the button went down, whatever comes
    /// before it goes up.
    #[test]
    fn a_press_goes_where_the_button_led_when_it_went_down() {
        let making = two_functions();
        let same: &[AnnotationDraft] = &notes("Other.");
        let longer: &[AnnotationDraft] = &notes(&"Longer. ".repeat(30));
        for (name, to) in BUTTONS.into_iter().zip([1, 3, 1, 3]) {
            for comes in [same, longer] {
                let mut window = at_the_second(&making);
                let at = window.down_on(name);
                window.someone_else_does(explanation(comes));
                window.up_at(at);
                window.serve_diff(&making);
                assert_eq!(window.at(), Some(to), "{name}");
                assert_eq!(window.asked(), []);
            }
        }
    }

    /// With other lines the note with that number is another one, and it goes there once it
    /// stands. If there is none, nothing happens.
    #[test]
    fn a_press_leads_to_the_note_with_its_number_or_nowhere() {
        let making = two_functions();
        let others = [24, 31, 39].map(|line| note(line, line, "New."));
        for (name, to) in BUTTONS.into_iter().zip([1, 3, 1, 3]) {
            let mut window = at_the_second(&making);
            let at = window.down_on(name);
            window.explain_at(&others, &making);
            window.up_at(at);
            assert_eq!(window.at(), Some(to), "{name}");
            assert_eq!(window.lit(), [[24, 31, 39][to - 1]]);

            let mut window = at_the_second(&making);
            let place = window.first();
            let at = window.down_on(name);
            window.explain_at(&[], &making);
            window.up_at(at);
            assert_eq!(window.at(), None, "{name}");
            assert_eq!(window.first(), place);
            assert_eq!(window.asked(), []);
            window.explain_at(&notes("One."), &making);
            assert_eq!(window.at(), None, "{name}: it isn't waited for");
        }
    }

    /// The Step that comes has as many notes, and the same buttons at the same places.
    #[test]
    fn a_press_that_another_step_comes_into_leads_nowhere() {
        let making = two_functions();
        let in_tests = [11, 12, 13].map(|line| in_file("tests/c.rs", note(line, line, "Tests.")));
        for name in BUTTONS {
            let mut window = at_the_second(&making);
            window.someone_else_does(Command::SetNarration {
                step: step(2),
                text: "What changed".to_owned(),
                annotations: in_tests.to_vec(),
                by: "Claude".to_owned(),
            });
            let at = window.down_on(name);
            window.someone_else_does(move_to(2));
            window.serve_diff(&making);
            assert_eq!(window.notes().len(), 3, "{name}");
            window.up_at(at);
            assert_eq!(window.at(), None, "{name}");
        }
    }

    /// Not even the name of what you came to from the map goes.
    #[test]
    fn with_fewer_notes_a_press_for_one_that_is_gone_changes_nothing() {
        let making = two_functions();
        let mut window = at_the_second(&making);
        let at = window.down_on(BUTTONS[1]);
        let second = ids(&making)[1].clone();
        window.harness.state_mut().panes.select(&second);
        window.explain_at(&[note(24, 24, "New.")], &making);
        let marked = window.marked();
        assert_ne!(marked, Vec::<String>::new());
        window.up_at(at);
        assert_eq!((window.at(), window.marked()), (None, marked));
    }

    #[test]
    fn letting_go_elsewhere_does_nothing() {
        let making = two_functions();
        for name in BUTTONS {
            let mut window = at_the_second(&making);
            let place = window.first();
            window.down_on(name);
            window.up_at(pos2(700.0, 500.0));
            assert_eq!((window.at(), window.first()), (Some(2), place), "{name}");
            // And the next press anywhere isn't one on it.
            let at = window.button(name).rect().center();
            window.harness.hover_at(pos2(700.0, 500.0));
            window.harness.drag_at(pos2(700.0, 500.0));
            window.harness.step();
            window.up_at(at);
            assert_eq!((window.at(), window.first()), (Some(2), place), "{name}");
        }
    }

    #[test]
    fn the_other_button_of_the_mouse_does_nothing() {
        let making = two_functions();
        for name in BUTTONS {
            let mut window = at_the_second(&making);
            let pos = window.button(name).rect().center();
            window.harness.hover_at(pos);
            for pressed in [true, false] {
                window.harness.event(Event::PointerButton {
                    pos,
                    button: PointerButton::Secondary,
                    pressed,
                    modifiers: Modifiers::NONE,
                });
                window.harness.step();
            }
            window.harness.run();
            assert_eq!(window.at(), Some(2), "{name}");
        }
    }

    #[test]
    fn return_and_space_count_after_an_explanation_that_came() {
        let making = two_functions();
        for key in [Key::Enter, Key::Space] {
            for (name, to) in BUTTONS.into_iter().zip([1, 3, 1, 3]) {
                let mut window = at_the_second(&making);
                window.focus(name);
                window.someone_else_does(explanation(&notes("Other.")));
                assert_eq!(window.focused().as_deref(), Some(name));
                window.press(key);
                assert_eq!(window.at(), Some(to), "{name}");
            }
        }
    }

    /// Ten a second, with the same lines, others, and other words, by change and in the whole
    /// File: the way through is as it is without them.
    #[test]
    fn while_they_keep_coming_the_way_through_is_the_same() {
        let making = two_functions();
        for is_whole in [false, true] {
            let mut window = explained(&making, &notes("One."));
            if is_whole {
                window.whole(&making);
            }
            let names = [
                BUTTONS[0],
                "Next, to note 2",
                "Next, to note 3",
                "Back, to note 2",
            ];
            for (i, (name, to)) in (0..).zip(names.into_iter().zip([1, 2, 3, 2])) {
                let words = format!("Words {i}. ").repeat(1 + i % 3);
                let at = window.down_on(name);
                window.someone_else_does(explanation(&notes(&words)));
                window.up_at(at);
                assert_eq!(window.at(), Some(to), "{name}, whole: {is_whole}");
                window.someone_else_does(explanation(&notes("Again.")));
                assert_eq!(window.at(), Some(to));
                assert_eq!(window.lit(), [[22, 33, 38][to - 1]]);
            }
            assert_eq!(window.asked(), []);
        }
    }

    /// One without notes in turn takes them away, and a press leads to one or nowhere.
    #[test]
    fn with_none_in_turn_a_press_leads_to_the_note_or_nowhere_and_does_nothing_else() {
        let making = two_functions();
        let mut window = explained(&making, &notes("One."));
        let open = window.all_arrows();
        let mut went = Vec::new();
        for i in 0..8 {
            window.explain_at(&notes("One."), &making);
            let at = window.down_on(BUTTONS[0]);
            window.someone_else_does(explanation(&[]));
            if i % 2 == 0 {
                window.serve_diff(&making);
            } else {
                window.someone_else_does(explanation(&notes("Back.")));
            }
            window.up_at(at);
            window.serve_diff(&making);
            went.push(window.at());
            window.explain_at(&[], &making);
        }
        assert_eq!(went, [None, Some(1)].repeat(4));
        assert_eq!(window.all_arrows(), open);
        assert_eq!(window.asked(), []);
    }

    #[test]
    fn the_name_of_a_writer_can_not_be_taken_for_a_button() {
        let making = two_functions();
        let state = after(
            &making.state(),
            by("Next", &[note(22, 22, "Go on from here")]),
        );
        let mut window = window(state);
        window.serve_diff(&making);
        assert_eq!(window.its_buttons(), ["Go on from here, to note 1"]);
        assert_eq!(window.notes()[0].name, "Note 1 of 1, generated by Next");
        window.place_of("1 of 1 · generated by Next");
    }
}

/// The part of a line that a note is about.
mod part {
    use super::*;

    /// What stands light on dark in the code, with its place. `Next` does so too.
    fn dark(window: &Window) -> Vec<(String, Rect)> {
        let shapes = window.harness.output().shapes.iter();
        let texts = shapes.filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(shape) => {
                let color = shape.galley.job.sections.first()?.format.color;
                let text = shape.galley.text().to_owned();
                let is_it = color == look::PANE && shape.pos.x > WINDOW[0] - DIFF;
                (is_it && !["", "Next"].contains(&text.as_str()))
                    .then(|| (text, shape.visual_bounding_rect()))
            }
            _ => None,
        });
        texts.collect()
    }

    fn texts(window: &Window) -> Vec<String> {
        dark(window).into_iter().map(|(text, _)| text).collect()
    }

    fn at_part(rows: &[&str], part: &str) -> Window {
        let making = Making::of(vec![Made::new("src/a.rs", 40, &[(11, rows)])]);
        let its = AnnotationDraft {
            part: Some(part.to_owned()),
            ..note(11, 11, "One.")
        };
        let mut window = explained(&making, &[its, note(12, 12, "Two.")]);
        assert_eq!(texts(&window), [""; 0]);
        window.go_through(2);
        window
    }

    #[test]
    fn it_is_light_on_dark_where_it_stands_and_only_at_its_note() {
        let mut window = at_part(&["+let limit = 3;", "+let limit = 4;"], "limit");
        assert_eq!(window.lit(), [11]);
        assert_eq!(texts(&window), ["limit"]);
        // Dark is as wide as its letters, and what is before and after stays as it was.
        let place = dark(&window)[0].1;
        let dark = look::TEXT.to_array();
        let around = |x: f32| Rect::from_min_size(pos2(x, place.min.y), vec2(2.0, 14.0));
        assert!(window.colors_in(around(place.min.x)).contains(&dark));
        assert_eq!(window.color_of("let "), look::TEXT);
        assert_eq!(window.color_of(" = 3;"), look::TEXT);
        assert!(window.place_of("let ").max.x <= place.min.x + 0.5);
        assert!(window.place_of(" = 3;").min.x >= place.max.x - 0.5);
        assert!(window.colors_in(around(place.max.x - 2.0)).contains(&dark));
        assert!(!window.colors_in(around(place.max.x + 1.0)).contains(&dark));
        // The other line has the same word.
        window.click("Next, to note 2");
        assert_eq!(window.lit(), [12]);
        assert_eq!(texts(&window), [""; 0]);
    }

    #[test]
    fn the_dark_goes_as_far_as_its_letters_with_a_tab_among_them() {
        let mut window = at_part(&["+let a\tlimit;", "+x"], "a\tlimit");
        let its = dark(&window);
        let (first, last) = (its[0].1, its[its.len() - 1].1);
        for x in [first.min.x, first.min.x + 14.0, last.max.x - 2.0] {
            let there = Rect::from_min_size(pos2(x, first.min.y), vec2(2.0, 14.0));
            let is_dark = window.colors_in(there).contains(&look::TEXT.to_array());
            assert!(is_dark, "{x} of {its:?}");
        }
    }

    #[test]
    fn a_reader_hears_the_line_as_it_is() {
        let window = at_part(&["+let limit = 3;", "+x"], "limit");
        let said = |text: &str| window.told().iter().any(|told| told.contains(text));
        assert!(said("let limit = 3;"), "{:?}", window.told());
    }

    #[test]
    fn all_of_the_line_and_its_start_and_end_can_be_it() {
        for part in ["let limit = 3;", "let", "3;"] {
            let window = at_part(&["+let limit = 3;", "+x"], part);
            assert_eq!(texts(&window), [part]);
        }
    }

    /// A stored note can have a part that its line doesn't have, or has twice.
    #[test]
    fn one_that_is_not_there_once_leaves_the_line_as_it_is() {
        for part in ["other", "a", "aa"] {
            let mut window = at_part(&["+aaa;", "+x"], part);
            assert_eq!(window.lit(), [11]);
            assert_eq!(texts(&window), [""; 0], "{part}");
        }
    }

    #[test]
    fn it_goes_on_over_the_rows_of_a_long_line() {
        let part = "0123456789".repeat(20);
        let line = format!("+before {part}, after");
        let window = at_part(&[&line, "+x"], &part);
        let its = dark(&window);
        assert!(its.len() > 1);
        let text: String = its.iter().map(|(text, _)| text.as_str()).collect();
        assert_eq!(text, part);
        for rows in its.windows(2) {
            assert!((rows[1].1.min.y - rows[0].1.min.y - ROW).abs() < 1.0);
        }
    }

    /// Security (D-85). What can't be drawn stands there as its number, in a part too, and a tab
    /// keeps its room.
    #[test]
    fn security_a_character_that_is_not_drawn_stands_as_its_number() {
        let window = at_part(&["+\tlet a\u{202e}b = 1;", "+x"], "a\u{202e}b");
        assert_eq!(texts(&window), ["a", "[U+202E]", "b"]);
        let its = dark(&window);
        for two in its.windows(2) {
            assert!((two[0].1.max.x - two[1].1.min.x).abs() < 2.0, "{its:?}");
        }
        let window = at_part(&["+\tlet a", "+x"], "\tlet");
        assert_eq!(texts(&window), ["    let"]);
    }
}

/// What the last note says of the changes without one.
mod without_a_note {
    use super::*;

    /// Two Files with so many Functions whose code changed. Each has 9 lines, the third to the
    /// fifth of them changed.
    fn with(functions: [usize; 2]) -> Making {
        let of = |count: usize| {
            let parts = [(' ', 2), ('+', 3), (' ', 4)].repeat(count);
            let its: Vec<_> = (0..count).map(|i| i * 3..i * 3 + 3).collect();
            file(&parts, &its)
        };
        let files = [of(functions[0]), at("src/b.rs", of(functions[1]))];
        let files = files.into_iter().filter(|made| !made.rows.is_empty());
        Making::of(files.collect())
    }

    /// What each note says when you are there, to whoever hears it and to whoever sees it.
    fn said(window: &mut Window, notes: usize) -> Vec<Option<String>> {
        window.go_through(notes);
        let each = (1..=notes).map(|number| {
            if number > 1 {
                window.click(&format!("Next, to note {number}"));
            }
            let its = window.notes();
            let its = its.iter().find(|its| number_of(its) == number);
            let its = its.unwrap();
            let mut drawn = window.drawn();
            drawn.retain(|(text, at)| text.ends_with(" no note") && its.rows.contains_rect(*at));
            let seen: Vec<_> = drawn.iter().map(|(text, _)| text).collect();
            assert_eq!(seen, its.without.iter().collect::<Vec<_>>());
            its.without.clone()
        });
        each.collect()
    }

    fn some(text: &str) -> Option<String> {
        Some(text.to_owned())
    }

    #[test]
    fn only_the_last_says_how_many_whatever_its_number_on_them() {
        // One about two changes, one about one of them, and two in others, one of which stands at a
        // line that nothing changed.
        let making = with([4, 3]);
        let notes = [
            note(3, 12, "Two."),
            note(4, 4, "The first again."),
            in_file("src/b.rs", note(12, 12, "Another.")),
            in_file("src/b.rs", note(1, 1, "Beside.")),
        ];
        let mut window = explained(&making, &notes);
        let last = some("3 of the 7 changes here have no note");
        assert_eq!(said(&mut window, 4), [None, None, None, last]);
    }

    #[test]
    fn it_says_one_as_one_and_nothing_if_each_has_one() {
        let last = |making: &Making, notes: &[AnnotationDraft]| {
            let mut window = explained(making, notes);
            said(&mut window, notes.len()).pop().unwrap()
        };
        let two = with([2, 0]);
        let first = note(3, 3, "One.");
        let one = some("1 of the 2 changes here has no note");
        assert_eq!(last(&two, std::slice::from_ref(&first)), one);
        assert_eq!(last(&two, &[first.clone(), note(12, 12, "Two.")]), None);
        assert_eq!(last(&with([1, 0]), &[first]), None);
        let only = some("The one change here has no note");
        assert_eq!(
            last(
                &with([1, 0]),
                &[in_file("src/none.rs", note(1, 1, "Elsewhere."))]
            ),
            only
        );
    }

    #[test]
    fn it_is_the_same_with_whole_file_and_with_the_change_folded() {
        let making = with([3, 0]);
        let mut window = explained(&making, &[note(3, 3, "One."), note(12, 12, "Two.")]);
        let last = some("1 of the 3 changes here has no note");
        assert_eq!(said(&mut window, 2).pop().unwrap(), last);
        let first = window.arrows()[0].0.clone();
        window.switch(&first);
        let without = |window: &Window| -> Vec<_> {
            let its = window.notes().into_iter();
            its.map(|its| (number_of(&its), its.without)).collect()
        };
        assert_eq!(without(&window), [(2, last.clone())]);
        window.whole(&making);
        assert_eq!(without(&window), [(2, last)]);
    }

    #[test]
    fn it_counts_those_with_a_note_also_after_the_notes_were_off() {
        let making = with([3, 0]);
        let mut window = explained(&making, &[note(3, 3, "One.")]);
        window.press_notes();
        assert!(window.notes().is_empty());
        let last = some("2 of the 3 changes here have no note");
        assert_eq!(said(&mut window, 1), [last]);
    }

    /// The lines of now are as they were, and those of before reach two that are gone.
    #[test]
    fn a_line_that_is_gone_counts_for_its_change() {
        let parts = [(' ', 2), ('-', 3), (' ', 4), ('-', 3), (' ', 4)];
        let making = Making::of(vec![file(&parts, &[0..3, 3..5])]);
        let one = some("1 of the 2 changes here has no note");
        for (its, last) in [(old(note(3, 10, "One.")), None), (note(3, 10, "One."), one)] {
            let mut window = explained(&making, &[its]);
            assert_eq!(said(&mut window, 1), [last]);
        }
    }

    #[test]
    fn it_counts_again_for_other_notes_and_another_step() {
        let making = with([3, 0]);
        let mut window = explained(&making, &[note(3, 3, "One.")]);
        let two = some("2 of the 3 changes here have no note");
        assert_eq!(window.notes()[0].without, two);
        window.explain_at(&[note(3, 12, "Both.")], &making);
        let one = some("1 of the 3 changes here has no note");
        assert_eq!(window.notes()[0].without, one);
        // The lines stay as they are then.
        window.whole(&making);
        assert_eq!(window.notes()[0].without, one);
        window.explain_at(&[note(3, 3, "One.")], &making);
        assert_eq!(window.notes()[0].without, two);
    }
}
