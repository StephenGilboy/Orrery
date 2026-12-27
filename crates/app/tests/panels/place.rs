//! Your place in the diff: the line at the top stays when other rows are around it.

use std::ops::Range;

use egui::vec2;
use proptest::prelude::*;
use proptest::test_runner::{Config, TestRunner};
use service::api::{Extent, LineMark};

use super::*;

/// The height of a row.
const ROW: f32 = 18.0;

/// A line by the number that stands beside it: below zero if it was removed.
type Line = i64;

/// The rows of a File as they are written: `(sign, how many)`.
type Part = (char, usize);

/// A File of these parts, and which of them, counted from 0, are a Function each.
fn file(parts: &[Part], functions: &[Range<usize>]) -> Made {
    let mut made = Made::new("src/a.rs", 0, &[]);
    let mut starts = vec![0];
    for (sign, count) in parts {
        made.rows
            .extend(std::iter::repeat_n(format!("{sign}x"), *count));
        starts.push(made.rows.len());
    }
    for (i, its) in functions.iter().enumerate() {
        made.functions.push(MadeFunction {
            name: format!("f{i}"),
            rows: starts[its.start]..starts[its.end],
            doc: 0,
        });
    }
    made
}

/// The lines of the one File in this order, as the answer to this has them.
fn lines_of(answer: &StepDiff) -> Vec<Line> {
    let FileLines::Runs(runs) = &answer.files[0].lines else {
        return vec![];
    };
    let lines = runs.iter().flat_map(|run| &run.lines);
    let number = |mark: &LineMark| {
        let new = mark.new_line().map(|line| i64::from(line.get()));
        new.unwrap_or_else(|| -i64::from(mark.old_line().unwrap().get()))
    };
    lines.map(|line| number(&line.mark)).collect()
}

impl Window {
    /// The top of the rows, also in a Step with one change.
    pub(super) fn below_the_bar(&self) -> f32 {
        let has_a_name = self.harness.query_by_label("Next change").is_some();
        let name = if has_a_name { NAME } else { 0.0 };
        self.checkbox(WHOLE).rect().max.y + name + 12.0
    }

    /// Each line in view, and how far its first row is below the bar.
    fn lines(&self) -> Vec<(Line, f32)> {
        let drawn = self.drawn();
        let left = WINDOW[0] - self.harness.state().diff_width;
        let top = self.below_the_bar();
        let numbers = drawn
            .iter()
            .filter(|(_, at)| (left..left + 40.0).contains(&at.min.x));
        let numbers = numbers.filter_map(|(text, at)| Some((text.parse::<Line>().ok()?, at)));
        let line = |(number, at): (Line, &Rect)| {
            let is_beside = |its: &Rect| (its.center().y - at.center().y).abs() < 4.0;
            let is_removed = drawn
                .iter()
                .any(|(text, its)| text == "-" && is_beside(its) && its.min.x < left + 60.0);
            let number = if is_removed { -number } else { number };
            (number, at.center().y - ROW / 2.0 - top)
        };
        let lines = numbers.map(line);
        lines
            .filter(|(_, y)| *y > 0.5 - ROW)
            .map(|(line, y)| (line, y.round()))
            .collect()
    }

    /// The line at the top, and how far it is below the bar.
    pub(super) fn first(&self) -> (Line, f32) {
        self.lines()[0]
    }

    /// Whole file is pressed, and the service answers.
    fn whole(&mut self, making: &Making) {
        self.checkbox(WHOLE).click_accesskit();
        self.harness.run();
        self.serve_diff(making);
    }

    fn hide(&mut self, name: &str, making: &Making) {
        let boxes = self.boxes();
        let (told, _) = boxes
            .iter()
            .find(|(told, _)| told.starts_with(&format!("function {name}")))
            .unwrap();
        self.harness
            .state_mut()
            .panes
            .switch(&ids(making)[boxes.iter().position(|(its, _)| its == told).unwrap()]);
        self.harness.run();
        self.serve_diff(making);
    }

    fn resize(&mut self, height: f32, diff_width: f32) {
        self.harness.set_size(vec2(WINDOW[0], height));
        self.harness.state_mut().diff_width = diff_width;
        self.harness.run();
    }
}

/// A window with the diff of one File, scrolled down by so many times three rows.
fn at(making: &Making, times: usize) -> Window {
    let mut window = window_with(making);
    window.focus_diff();
    for _ in 0..times {
        window.press(Key::ArrowDown);
    }
    window
}

/// A new Function on lines 41 to 48 is hidden, and the one below it is changed.
#[test]
fn a_line_that_only_the_head_has_stays_when_the_whole_file_comes() {
    let parts = [(' ', 40), ('+', 8), ('+', 100), (' ', 1), (' ', 20)];
    let making = Making::of(vec![file(&parts, &[1..2, 2..4])]);
    let mut window = at(&making, 0);
    window.hide("f0", &making);
    window.press_at_once(Key::ArrowDown, 2);
    assert_eq!(window.first(), (47, 0.0));
    window.whole(&making);
    assert_eq!(window.first(), (47, 0.0));
    assert!(window.is_whole());
    window.press(Key::ArrowUp);
    assert_eq!(window.first(), (44, 0.0));
}

/// A hidden change replaced lines 6 to 8, and its new line 8 is at the top.
#[test]
fn a_new_line_of_a_hidden_change_stays_when_the_change_is_shown() {
    let parts = [(' ', 5), ('-', 3), ('+', 3), (' ', 1), ('+', 100), (' ', 1)];
    let making = Making::of(vec![file(&parts, &[1..4, 4..6])]);
    let mut window = at(&making, 0);
    window.hide("f0", &making);
    window.press_at_once(Key::ArrowDown, 2);
    assert_eq!(window.first(), (8, 0.0));
    window.click("Show all");
    window.serve_diff(&making);
    assert_eq!(window.first(), (8, 0.0));
}

#[test]
fn of_a_line_that_goes_away_the_next_one_that_is_shown_stands_there() {
    // Lines 11 to 20 are gone, and line 11 of the head was line 21.
    let parts = [(' ', 10), ('-', 10), (' ', 5), ('+', 100), (' ', 9)];
    let making = Making::of(vec![file(&parts, &[0..3, 3..5])]);
    let mut window = at(&making, 3);
    assert_eq!(window.first(), (-12, 0.0));
    window.hide("f0", &making);
    // The other change begins at line 16, with three lines before it.
    assert_eq!(window.first(), (13, 0.0));
    // It is still remembered.
    window.hide("f0", &making);
    assert_eq!(window.first(), (-12, 0.0));
    // But not once you scroll.
    window.hide("f0", &making);
    window.press(Key::ArrowDown);
    window.press(Key::ArrowUp);
    window.hide("f0", &making);
    assert_eq!(window.first(), (13, 0.0));
}

/// No line of the head is between the two, so only the numbers of the base tell.
#[test]
fn of_a_removed_line_that_goes_away_the_next_can_be_a_removed_one_too() {
    let parts = [(' ', 10), ('-', 10), ('-', 5), ('+', 100), (' ', 9)];
    let making = Making::of(vec![file(&parts, &[1..2, 2..5])]);
    let mut window = at(&making, 3);
    assert_eq!(window.first(), (-12, 0.0));
    window.hide("f0", &making);
    assert_eq!(window.first(), (-21, 0.0));
}

#[test]
fn when_nothing_comes_after_a_line_the_last_one_of_its_file_stands_there() {
    for (sign, first) in [('+', 127), ('-', -67)] {
        let parts = [(' ', 10), ('+', 60), (' ', 50), (sign, 60)];
        let making = Making {
            files: vec![
                file(&parts, &[0..2, 2..4]),
                Made::counted("src/b.rs", 0, 200),
            ],
            ..Making::of(vec![])
        };
        // The path, two changes of two rows each, 66 lines, the gap and 3 more are above, and 6 of
        // the second change.
        let mut window = at(&making, 27);
        assert_eq!(window.first(), (first, 0.0));
        window.hide("f1", &making);
        assert_eq!(window.first(), (73, 0.0));
        // With no line left it is the path.
        window.hide("f0", &making);
        assert_eq!(window.diff()[1], "file src/a.rs");
    }
}

#[test]
fn the_whole_file_off_and_on_again_leads_back_from_the_last_page_and_from_a_short_diff() {
    let long = [(' ', 200), ('+', 1), (' ', 200), ('+', 1), (' ', 60)];
    let making = Making::of(vec![file(&long, &[0..2, 2..4])]);
    for pages in 1..12 {
        let mut window = at(&making, 0);
        window.whole(&making);
        window.press_at_once(Key::PageDown, pages);
        let before = window.lines();
        for _ in 0..2 {
            window.whole(&making);
            // All of it fits in the pane.
            assert_eq!(window.diff()[1], "file src/a.rs");
            window.whole(&making);
            assert_eq!(window.lines(), before, "{pages} pages");
        }
        // A key in between makes another place.
        window.whole(&making);
        window.press(Key::ArrowUp);
        window.whole(&making);
        assert_eq!(window.lines(), before, "it doesn't scroll there");
    }
}

/// A window with the whole File, some pages down.
fn far_down() -> (Window, Making) {
    let long = [(' ', 200), ('+', 1), (' ', 200), ('+', 1), (' ', 60)];
    let making = Making::of(vec![file(&long, &[0..2, 2..4])]);
    let mut window = at(&making, 0);
    window.whole(&making);
    window.press_at_once(Key::PageDown, 4);
    (window, making)
}

#[test]
fn a_failure_in_between_keeps_the_place() {
    let (mut window, making) = far_down();
    let before = window.lines();
    window.checkbox(WHOLE).click_accesskit();
    window.harness.run();
    let wanted = window.harness.state().asked.last.clone().unwrap();
    window.fail(&wanted);
    window.click("Try again");
    window.serve_diff(&making);
    window.whole(&making);
    assert_eq!(window.lines(), before);
}

#[test]
fn a_key_in_the_frame_of_the_new_lines_scrolls_on_from_the_place() {
    let (mut window, making) = far_down();
    let (line, y) = window.first();
    window.whole(&making);
    window.checkbox(WHOLE).click_accesskit();
    window.harness.run();
    window.focus_diff();
    let wanted = window.harness.state().asked.last.clone().unwrap();
    let answer = making.answer(&wanted);
    let panes = &mut window.harness.state_mut().panes;
    panes.read(&wanted, Ok(answer));
    window.press_at_once(Key::ArrowDown, 1);
    assert_eq!(window.first(), (line + 3, y));
}

#[test]
fn a_click_on_whole_file_gives_it_the_focus() {
    let making = Making::of(vec![file(&[(' ', 20), ('+', 1), (' ', 20)], &[])]);
    let mut window = window_with(&making);
    window.focus_diff();
    window.checkbox(WHOLE).click();
    window.harness.run();
    assert_eq!(window.focused().as_deref(), Some(WHOLE));
}

#[test]
fn after_next_change_the_whole_file_shows_its_first_line_with_the_file_around() {
    let long = [(' ', 200), ('+', 1), (' ', 200), ('-', 1), (' ', 200)];
    let making = Making::of(vec![file(&long, &[0..2, 2..5])]);
    let mut window = at(&making, 0);
    for line in [201, -401] {
        window.click("Next change");
        window.serve_diff(&making);
        assert_eq!(
            window.diff()[1],
            "file src/a.rs",
            "a single one fits in the pane"
        );
        window.whole(&making);
        assert_eq!(window.first(), (line, 0.0));
        window.whole(&making);
    }
    // Also if it is pressed before the lines of the change are there.
    window.click("Previous change");
    window.whole(&making);
    assert_eq!(window.first(), (201, 0.0));
}

/// `Next change` remembers its line, though the diff of one change fits in the pane. With more
/// lines around, going there would take the checkbox from under the pointer (FU-0072).
#[test]
fn a_checkbox_that_is_pressed_in_view_stays_where_it_is() {
    let making = eight();
    for by_key in [false, true] {
        let mut window = window_with(&making);
        window.click("Next change");
        window.serve_diff(&making);
        let (last, _) = window.boxes().pop().unwrap();
        let before = window.checkbox(&last).rect();
        if by_key {
            window.checkbox(&last).focus();
            window.harness.run();
            window.press(Key::Space);
        } else {
            window.checkbox(&last).click();
            window.harness.run();
        }
        window.serve_diff(&making);
        assert_eq!(shown(&window, &making), [0, 7]);
        assert_eq!(window.checkbox(&last).rect(), before, "{by_key}");
        // The same again leads back.
        window.checkbox(&last).click();
        window.harness.run();
        window.serve_diff(&making);
        assert_eq!(window.checkbox(&last).rect(), before);
    }
}

/// A changed File, and one below it with two changed Functions of a hundred new lines each.
fn long() -> Making {
    let mut below = file(&[('+', 100), (' ', 9), ('+', 100)], &[0..1, 2..3]);
    below.path = "src/b.rs".to_owned();
    Making::of(vec![Made::counted("src/a.rs", 0, 60), below])
}

#[test]
fn a_checkbox_that_is_pressed_in_a_scrolled_diff_stays_where_it_is_too() {
    let making = long();
    let mut window = window_with(&making);
    window.focus_diff();
    window.press_at_once(Key::ArrowDown, 15);
    let name = window.boxes()[1].0.clone();
    let before = window.checkbox(&name).rect();
    assert!((window.below_the_bar()..800.0).contains(&before.min.y));
    let first = window.first();
    for is_shown in [false, true] {
        window.checkbox(&name).click();
        window.harness.run();
        window.serve_diff(&making);
        assert_eq!(window.ticks(), [true, is_shown, true]);
        assert_eq!(window.checkbox(&name).rect(), before);
        assert_eq!(window.first(), first);
    }
}

/// It has the focus and was scrolled away. What you press has to be seen.
#[test]
fn a_checkbox_that_is_pressed_out_of_view_comes_into_view() {
    let making = long();
    for key in [Key::Space, Key::Enter] {
        let mut window = window_with(&making);
        let name = window.boxes()[1].0.clone();
        window.checkbox(&name).focus();
        window.harness.run();
        window.press_at_once(Key::ArrowDown, 25);
        assert!(window.checkbox(&name).rect().max.y < window.below_the_bar());
        window.press(key);
        window.serve_diff(&making);
        assert_eq!(window.ticks(), [true, false, true]);
        let place = window.checkbox(&name).rect();
        assert!(place.min.y >= window.below_the_bar() - 0.5, "{place}");
    }
}

#[test]
fn another_width_or_height_keeps_the_line_at_the_top() {
    let long = "word ".repeat(20);
    let texts: Vec<_> = (0..300).map(|_| format!("+{long}")).collect();
    let texts: Vec<_> = texts.iter().map(String::as_str).collect();
    let making = Making::of(vec![Made::new("src/a.rs", 20, &[(11, &texts)])]);
    let mut window = at(&making, 9);
    let before = window.lines();
    let wide = window.first();
    for (height, width) in [
        (900.0, 300.0),
        (400.0, 300.0),
        (400.0, 440.0),
        (900.0, 440.0),
    ] {
        window.resize(height, width);
        let (line, y) = window.first();
        assert_eq!((line, y.round()), wide, "{height}, {width}");
    }
    assert_eq!(window.lines(), before);
    // A higher pane reaches the end sooner, and the place comes back all the same.
    window.resize(300.0, 440.0);
    window.press_at_once(Key::PageDown, 200);
    let before = window.lines();
    window.resize(900.0, 440.0);
    assert!(window.first().0 < before[0].0);
    window.resize(300.0, 440.0);
    assert_eq!(window.lines(), before);
}

#[test]
fn what_has_nothing_after_it_stays_at_the_end_of_the_diff() {
    let making = Making::of(vec![file(&[('+', 60)], &[])]);
    let mut window = window(making.state());
    let mut diff = making.diff(1);
    let FileLines::Runs(runs) = &mut diff.files[0].lines else {
        panic!("no lines");
    };
    let last = runs.last_mut().and_then(|run| run.lines.last_mut());
    last.unwrap().has_newline = false;
    window.read(diff);
    let words = "No newline at the end of the file";
    // So low that only the last row fits.
    let low = window.below_the_bar() - 12.0 + ROW;
    window.resize(low, DIFF);
    window.focus_diff();
    window.press_at_once(Key::PageDown, 100);
    assert!(window.diff().iter().any(|line| line == words));
    window.resize(low - 2.0, DIFF);
    assert!(window.diff().iter().any(|line| line == words));
}

#[test]
fn a_line_of_several_rows_keeps_the_row_or_has_its_last_one_there() {
    let long = "word ".repeat(100);
    let texts: Vec<_> = (0..50).map(|_| format!("+{long}")).collect();
    let texts: Vec<_> = texts.iter().map(String::as_str).collect();
    let making = Making::of(vec![Made::new("src/a.rs", 20, &[(11, &texts)])]);
    let mut window = window_with(&making);
    window.resize(900.0, 200.0);
    window.focus_diff();
    window.press_at_once(Key::ArrowDown, 20);
    let rows = |window: &Window| {
        let next = window.first();
        (next.0, (next.1 / ROW).round() as usize)
    };
    let (next, narrow) = rows(&window);
    // In a wider pane the line has fewer rows. Its last one is at the top.
    window.resize(900.0, 900.0);
    assert_eq!(rows(&window), (next, 1), "{narrow} before");
    window.resize(900.0, 200.0);
    assert_eq!(rows(&window), (next, narrow));
}

#[test]
fn a_gap_goes_by_the_line_after_it_and_the_rows_of_a_change_by_themselves() {
    let long = [(' ', 50), ('+', 3), (' ', 50), ('+', 100), (' ', 60)];
    let making = Making::of(vec![file(&long, &[0..2, 2..4])]);
    let mut window = at(&making, 0);
    // The path, two changes of two rows each, nine lines and the gap.
    window.press_at_once(Key::ArrowDown, 5);
    window.press(Key::ArrowDown);
    window.press(Key::ArrowUp);
    window.press(Key::ArrowUp);
    window.press(Key::ArrowDown);
    let (line, _) = window.first();
    assert_eq!(line, 101);
    window.press(Key::ArrowUp);
    assert_eq!(window.lines()[..2], [(55, 0.0), (56, ROW)]);
    window.whole(&making);
    assert_eq!(window.lines()[..2], [(55, 0.0), (56, ROW)]);
}

#[test]
fn a_whole_file_of_20_000_lines_lays_out_those_in_view() {
    let parts = [
        (' ', 5_000),
        ('+', 1),
        (' ', 10_000),
        ('+', 1),
        (' ', 5_000),
    ];
    let making = Making::of(vec![file(&parts, &[0..2, 2..4])]);
    let mut window = window_with(&making);
    window.whole(&making);
    // The path and the two changes, of two rows each, are above.
    assert_eq!(window.first(), (1, 5.0 * ROW));
    window.focus_diff();
    window.press_at_once(Key::PageDown, 520);
    assert_eq!(window.lines().last().map(|(line, _)| *line), Some(20_002));
    // Both checkboxes are far out of view, and there for a screen reader.
    assert_eq!(window.ticks(), [true, true]);
    window.press_at_once(Key::PageUp, 250);
    assert!(window.lines().len() <= 45);
    assert!(window.diff().len() <= 46, "{}", window.diff().len());
}

#[test]
fn another_step_starts_at_the_top_and_leaves_whole_file_as_it_was() {
    let long = [(' ', 200), ('+', 1), (' ', 200), ('+', 1), (' ', 60)];
    let making = Making {
        files: vec![
            file(&long, &[0..2, 2..4]),
            Made::counted("tests/b.rs", 0, 200),
        ],
        ..Making::of(vec![])
    };
    let mut window = at(&making, 0);
    window.whole(&making);
    window.press(Key::PageDown);
    window.press(Key::ArrowRight);
    window.serve();
    let wanted = window.harness.state().asked.last.clone().unwrap();
    assert_eq!((wanted.step.get(), wanted.extent), (2, Extent::WholeFile));
    window.serve_diff(&making);
    assert!(window.is_whole());
    assert_eq!(window.diff()[0], "file tests/b.rs");
    // A Narration there leaves it where it is.
    window.press(Key::PageDown);
    let before = window.lines();
    window.someone_else_does(Command::SetNarration {
        step: wanted.step,
        text: "Here it is.".to_owned(),
        by: "Claude".to_owned(),
    });
    assert_eq!(window.lines(), before);
}

/// The place of a diff that fits in the pane is remembered too, though it isn't scrolled down.
#[test]
fn another_step_starts_at_the_top_also_after_a_place_that_could_not_be_reached() {
    let long = [(' ', 200), ('+', 1), (' ', 200), ('+', 1), (' ', 60)];
    let making = Making {
        files: vec![
            file(&long, &[0..2, 2..4]),
            Made::counted("tests/b.rs", 0, 200),
        ],
        ..Making::of(vec![])
    };
    let mut window = at(&making, 0);
    window.whole(&making);
    window.press(Key::PageDown);
    assert!(window.first().0 > 11);
    window.whole(&making);
    assert_eq!(window.diff()[1], "file src/a.rs");
    window.press(Key::ArrowRight);
    window.serve();
    window.serve_diff(&making);
    assert_eq!(window.diff()[0], "file tests/b.rs");
}

/// How many lines of a change were before it, are gone, are new, and stay at its end.
type Changed = (usize, usize, usize, usize);
/// A File, what is hidden and whether all of it is shown before and after, and how far to scroll
/// in between.
type Pair = (Vec<Changed>, [(u32, bool); 2], usize);

fn pairs() -> impl Strategy<Value = Pair> {
    let part = (0..12_usize, 0..5_usize, 0..5_usize, 1..5_usize);
    let parts = proptest::collection::vec(part, 2..7);
    (
        parts,
        [any::<(u32, bool)>(), any::<(u32, bool)>()],
        0..12_usize,
    )
}

/// If the line at the top is in the new diff, it stays there to the pixel, or as near to it as
/// the pane scrolls. If it isn't, no line of the new diff is between it and the one that is there.
#[test]
fn whatever_is_hidden_or_shown_the_line_at_the_top_stays_or_the_next_one_is_there() {
    let mut window = window_with(&eight());
    window.resize(330.0, DIFF);
    let window = std::cell::RefCell::new(window);
    // How often the line stayed, and how often it went away.
    let seen = std::cell::Cell::new([0_usize; 2]);
    let config = Config {
        cases: 100,
        failure_persistence: None,
        ..Config::default()
    };
    let result = TestRunner::new(config).run(&pairs(), |(parts, choices, downs)| {
        let mut window = window.borrow_mut();
        let mut rows = Vec::new();
        let mut functions = Vec::new();
        for (before, removed, added, after) in &parts {
            rows.push((' ', *before));
            let start = rows.len();
            // The one that is neither is a new Function.
            rows.extend([('-', *removed), ('+', *added + usize::from(*removed == 0))]);
            rows.push((' ', if *before == 0 { 1 } else { *after }));
            functions.push(start..rows.len());
        }
        let making = Making::of(vec![file(&rows, &functions)]);
        let ids = ids(&making);
        let shown = window.harness.state_mut();
        shown.state = making.state();
        shown.panes = Panes::new(shown.state.clone());
        window.harness.run();
        window.serve_diff(&making);

        let choose = |window: &mut Window, (hidden, is_whole): (u32, bool)| {
            let shown = window.harness.state_mut();
            let is_hidden = |i: usize| hidden >> i & 1 == 1;
            for (i, id) in ids.iter().enumerate() {
                if shown.panes.hidden().contains(id) != is_hidden(i) {
                    shown.panes.switch(id);
                }
            }
            window.harness.run();
            if window.is_whole() != is_whole {
                window.checkbox(WHOLE).click_accesskit();
                window.harness.run();
            }
            let wanted = window.harness.state().asked.last.clone().unwrap();
            window.answer(&wanted, &making);
            lines_of(&making.answer(&wanted))
        };
        choose(&mut window, choices[0]);
        window.focus_diff();
        for _ in 0..downs {
            window.press(Key::ArrowDown);
        }
        let before = window.lines();
        let now = choose(&mut window, choices[1]);
        let after = window.lines();

        let all = lines_of(&making.answer(&DiffAsk {
            extent: Extent::WholeFile,
            ..wanted(making.state().id(), 1)
        }));
        let place = |line: Line| all.iter().position(|its| *its == line).unwrap();
        let is_at_the_end = now
            .last()
            .is_none_or(|last| after.iter().any(|(line, _)| line == last));
        let mut counts = seen.get();
        if let Some((line, y)) = before.first().filter(|(_, y)| *y < 0.5) {
            if now.contains(line) {
                let stays = after.contains(&(*line, *y));
                let is_in_view = after.iter().any(|(its, _)| its == line);
                prop_assert!(
                    stays || is_at_the_end && is_in_view,
                    "{line} at {y}: {after:?}"
                );
                counts[0] += 1;
            } else if !is_at_the_end {
                let (there, y) = after[0];
                prop_assert_eq!(y, 0.0);
                let [from, to] = [place(*line), place(there)];
                let between = from.min(to) + 1..from.max(to);
                let is_passed = now.iter().any(|line| between.contains(&place(*line)));
                prop_assert!(!is_passed, "from {line} to {there}: {now:?}");
                counts[1] += 1;
            }
        }
        seen.set(counts);
        choose(&mut window, choices[0]);
        prop_assert_eq!(window.lines(), before, "back again");
        Ok(())
    });
    result.unwrap();
    // The cases are no use if they don't have what they are for.
    assert!(
        seen.get().iter().all(|count| *count > 0),
        "{:?}",
        seen.get()
    );
}
