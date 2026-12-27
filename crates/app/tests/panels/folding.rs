//! Folding a change or a whole File away, by its arrow, by the bar and from the map (D-130, D-148).

use egui::vec2;

use super::*;

/// The arrow of the second File of [`eight`], which stands for its lines too.
const SECOND: &str = "file src/b.rs, +100 −0";
/// The change in it.
const ALL_OF_B: usize = 7;

impl Window {
    /// Whether what is under each File and each change with an arrow is open, by their names.
    fn is_open(&self, name: &str) -> bool {
        let its = self.all_arrows().into_iter().find(|its| its.0 == name);
        its.unwrap_or_else(|| panic!("{name}")).2
    }

    fn click_at(&mut self, at: egui::Pos2) {
        self.harness.hover_at(at);
        for pressed in [true, false] {
            let button = egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            };
            self.harness.input_mut().events.push(button);
            self.harness.step();
        }
        self.harness.run();
    }

    /// Space on the map.
    fn space_on_the_map(&mut self, change: &BlockId) {
        self.harness.state_mut().panes.switch(change);
        self.harness.run();
    }

    /// A click on the map.
    fn click_on_the_map(&mut self, block: &BlockId) {
        let shown = self.harness.state_mut();
        shown.selected = Some(block.clone());
        shown.panes.open(block);
        self.harness.run();
    }
}

mod a_file {
    use super::*;

    #[test]
    fn folded_it_is_a_row_with_its_path_and_its_lines_and_opened_it_is_as_before() {
        let making = eight();
        let mut window = window_with(&making);
        let all = (window.diff(), window.all_arrows());
        window.asks();
        let third = window.arrows()[2].0.clone();
        window.switch(&third);
        let some = (window.diff(), window.all_arrows());

        window.switch(FILE);
        let told: Vec<_> = window.all_arrows().into_iter().map(|its| its.0).collect();
        assert_eq!(told, [FILE, SECOND]);
        assert!(!window.is_open(FILE) && window.is_open(SECOND));
        assert_eq!(open(&window, &making), [ALL_OF_B]);
        assert_eq!(window.sentence(), "8 changes, 7 folded");
        let paths = ["src/a.rs", "src/b.rs"].map(|path| window.place_of(path));
        // Between them is the empty row that is before each File.
        assert_eq!(rows_between(paths[0], paths[1]).round(), 1.0);
        window.place_of("+7 −7");
        assert_eq!(
            window.diff()[1..4],
            [
                "file src/a.rs",
                "file src/b.rs",
                "All of this file, +100 −0"
            ]
        );

        // One that was folded by itself still is.
        window.switch(FILE);
        assert_eq!((window.diff(), window.all_arrows()), some);
        window.switch(&third);
        assert_eq!((window.diff(), window.all_arrows()), all);
        assert_eq!(window.asks(), [], "nothing is read for it");
        assert_eq!(window.asked(), [], "no command is sent for it");
    }

    #[test]
    fn a_click_space_and_return_fold_and_open_it_and_it_keeps_the_focus() {
        let making = eight();
        let mut window = window_with(&making);
        for part in [0.01, 0.5, 0.95] {
            for is_open in [false, true] {
                let row = window.arrow(FILE).rect();
                window.click_at(pos2(row.min.x + part * row.width(), row.center().y));
                assert_eq!(window.is_open(FILE), is_open, "{part}");
                assert_eq!(window.focused().as_deref(), Some(FILE));
                assert_eq!(window.arrow(FILE).rect(), row, "it stays where it is");
            }
        }
        for key in [Key::Space, Key::Enter] {
            window.hold(key, 30);
            assert!(!window.is_open(FILE), "a held key counts once");
            window.press(key);
            assert!(window.is_open(FILE));
            assert_eq!(window.focused().as_deref(), Some(FILE));
        }
    }

    /// Beside the path stands the number of its lines, and beside what happened to it nothing.
    #[test]
    fn what_happened_to_it_has_the_whole_width() {
        let mut made = Made::counted("src/a.rs", 0, 1_000);
        let from = path("src/a/folder/with/a/rather/long/name/a.rs");
        let told = format!("Moved from {from}");
        made.status = FileStatus::Renamed { from };
        let window = window_with(&Making::of(vec![made]));
        let row = window.place_of(&told);
        let lines = window.place_of("+1000 −0");
        assert!(
            row.height() < 20.0 && row.max.x > lines.min.x,
            "{row}, {lines}"
        );
    }

    #[test]
    fn it_keeps_the_focus_when_something_above_it_is_folded() {
        let making = eight();
        let mut window = window_with(&making);
        window.arrow(SECOND).focus();
        window.harness.run();
        window.space_on_the_map(&ids(&making)[0]);
        assert_eq!(window.focused().as_deref(), Some(SECOND));
        window.press(Key::Space);
        assert_eq!(open(&window, &making), [1, 2, 3, 4, 5, 6]);
    }

    #[test]
    fn with_the_focus_on_one_of_its_changes_the_file_gets_it_or_the_pane() {
        let making = eight();
        let mut window = window_with(&making);
        let second = window.arrows()[1].0.clone();
        window.arrow(&second).focus();
        window.harness.run();
        window.switch(FILE);
        assert_eq!(window.focused().as_deref(), Some(FILE));
        // Tab goes on to the next File, and not to what is folded.
        window.press(Key::Tab);
        assert_eq!(window.focused().as_deref(), Some(SECOND));
    }

    /// Its arrow does for both, and its words are as good to click on.
    #[test]
    fn one_with_only_lines_outside_every_function_has_one_arrow_and_its_words_can_be_clicked() {
        let making = eight();
        let mut window = window_with(&making);
        window.switch(FILE);
        let words = window.place_of("All of this file");
        for at in [words.center(), pos2(WINDOW[0] - 60.0, words.center().y)] {
            window.focus("Fold all");
            window.click_at(at);
            assert!(!window.is_open(SECOND));
            assert!(
                !window
                    .diff()
                    .iter()
                    .any(|told| told.contains("All of this"))
            );
            assert_eq!(open(&window, &making), [] as [usize; 0]);
            assert_eq!(window.focused().as_deref(), Some(SECOND));
            window.switch(SECOND);
            assert_eq!(open(&window, &making), [ALL_OF_B]);
        }
        // The words are no stop for Tab.
        window.arrow(SECOND).focus();
        window.press(Key::Tab);
        assert_ne!(window.focused().as_deref(), Some("All of this file"));
        let stops = window.all_arrows().len();
        assert_eq!(stops, 2);
    }

    /// Such as a changed import above a changed Function.
    #[test]
    fn with_lines_outside_every_function_and_a_function_below_each_has_an_arrow() {
        let mut made = functions("src/a.rs", "one", 1);
        made.rows
            .splice(0..0, ["+use b;".to_owned(), " ".to_owned()]);
        let rows = made.functions[0].rows.clone();
        made.functions[0].rows = rows.start + 2..rows.end + 2;
        let making = Making::of(vec![made]);
        let mut window = window_with(&making);
        let told: Vec<_> = window.all_arrows().into_iter().map(|its| its.0).collect();
        let [rest, function] = [
            "Rest of the file, +1 −0",
            "function one_0, its code changed, +1 −1",
        ];
        assert_eq!(told, ["file src/a.rs, +2 −1", rest, function]);
        window.switch(rest);
        assert_eq!(open(&window, &making), [1]);
        window.switch(function);
        assert_eq!(open(&window, &making), [] as [usize; 0]);
        assert!(window.is_open("file src/a.rs, +2 −1"));
    }

    #[test]
    fn one_without_a_change_has_no_arrow_and_no_number_of_lines() {
        let mut making = eight();
        let from = path("src/before.rs");
        let mut moved = Made::new("src/0.rs", 3, &[]);
        moved.status = FileStatus::Renamed { from };
        making.files.push(moved);
        let window = window_with(&making);
        assert_eq!(making.diff(1).files[0].changes, []);
        assert!(window.tells("file src/0.rs"), "it is a label");
        let told = window.all_arrows();
        assert!(told.iter().all(|its| !its.0.contains("src/0.rs")));
        let at = window.place_of("src/0.rs");
        let beside = window.drawn().into_iter().filter(|(text, its)| {
            !text.is_empty() && its.min.x > at.max.x && (its.center().y - at.center().y).abs() < 9.0
        });
        assert_eq!(beside.count(), 0);
    }

    #[test]
    fn what_is_said_of_it_stays_with_its_path() {
        let mut making = eight();
        let from = path("src/before.rs");
        making.files[0].status = FileStatus::Renamed { from };
        let mut window = window(making.state());
        let mut diff = making.diff(1);
        diff.files[0].is_read_in_full = false;
        window.read(diff);
        let before = window.diff();
        window.switch(FILE);
        assert_eq!(window.diff()[1..4], before[1..4]);
        assert!(before[2].starts_with("Moved from "), "{before:?}");
        assert!(
            before[3].starts_with("Orrery couldn't read all"),
            "{before:?}"
        );
        assert_eq!(window.diff()[4], "file src/b.rs");
        // Its rows are the File's, and a click on them is one on the File.
        let row = window.arrow(FILE).rect();
        let [moved, in_part] =
            ["Moved from src/before.rs", "Orrery couldn't read all"].map(|text| {
                let drawn = window.drawn();
                let mut its = drawn.into_iter().filter(|(its, _)| its.starts_with(text));
                its.next().unwrap().1
            });
        for (i, at) in [moved, in_part].into_iter().enumerate() {
            assert!(row.contains_rect(at), "{row}, {at}");
            window.click_at(at.center());
            assert_eq!(window.is_open(FILE), i == 0);
        }
        let next = window.arrow(SECOND).rect();
        assert!(
            row.max.y < next.min.y,
            "the empty row between them is of neither"
        );
    }

    #[test]
    fn your_place_in_it_is_its_path_once_it_is_folded() {
        // Others around it, so that it can be anywhere.
        let mut making = eight();
        making.files.push(Made::counted("src/0.rs", 0, 100));
        for is_whole in [false, true] {
            let mut window = window_with(&making);
            if is_whole {
                window.whole(&making);
            }
            let function = ids(&making).swap_remove(3);
            window.harness.state_mut().panes.select(&function);
            window.harness.run();
            let path_is_in_view = |window: &Window| {
                let mut drawn = window.drawn().into_iter();
                drawn.find(|(text, _)| text == "src/a.rs")
            };
            assert_eq!(path_is_in_view(&window), None);
            window.switch(FILE);
            window.serve_diff(&making);
            let (_, at) = path_is_in_view(&window).unwrap();
            assert!(
                at.min.y >= window.top() - 1.0 && at.max.y <= WINDOW[1],
                "{at}"
            );
        }
    }
}

mod the_bar {
    use super::*;

    const NAMES: [&str; 4] = ["Fold all", "Unfold all", "Previous change", "Next change"];

    #[test]
    fn it_says_how_many_are_folded_and_nothing_in_it_moves() {
        let making = eight();
        let mut window = window_with(&making);
        let places = |window: &Window| NAMES.map(|name| window.button(name).rect());
        let before = places(&window);
        // The two of a row are side by side, and the upper ones stand at the right end.
        let [fold, unfold, previous, next] = before;
        assert_eq!(unfold.min.x - fold.max.x, next.min.x - previous.max.x);
        assert_eq!(unfold.max.x, window.whole_box().rect().max.x);
        let dim = |window: &Window| [window.is_dim("Fold all"), window.is_dim("Unfold all")];
        assert_eq!(dim(&window), [false, true]);
        let names: Vec<_> = window.arrows().into_iter().map(|its| its.0).collect();
        for (at, name) in names.iter().enumerate() {
            window.switch(name);
            let expected = match at + 1 {
                8 => "8 changes, all folded".to_owned(),
                folded => format!("8 changes, {folded} folded"),
            };
            assert_eq!(window.sentence(), expected);
            assert_eq!(dim(&window), [at == 7, false]);
            assert_eq!(places(&window), before);
        }
        // The dim one keeps the focus and does nothing.
        window.click("Fold all");
        assert_eq!(window.sentence(), "8 changes, all folded");
        window.click("Unfold all");
        assert_eq!(window.sentence(), "8 changes, none folded");
        assert_eq!(dim(&window), [false, true]);
        assert_eq!(places(&window), before);
    }

    /// Then the Step reads as a short list of Files and Functions.
    #[test]
    fn fold_all_leaves_the_files_and_functions_and_unfold_all_opens_files_too() {
        let making = eight();
        let mut window = window_with(&making);
        let all = window.diff();
        window.click("Fold all");
        assert_eq!(open(&window, &making), [] as [usize; 0]);
        assert!(window.is_open(FILE) && !window.is_open(SECOND));
        assert_eq!(
            window.diff(),
            ["8 changes, all folded", "file src/a.rs", "file src/b.rs"]
        );
        let last = window.arrow(SECOND).rect();
        // A path, seven times a name and what happened to it, an empty row, a path.
        assert_eq!(
            ((last.max.y - window.top()) / 18.0).round(),
            1.0 + 14.0 + 2.0
        );
        window.switch(FILE);
        window.click("Unfold all");
        assert!(window.is_open(FILE) && window.is_open(SECOND));
        assert_eq!(window.are_open(), [true; 8]);
        assert_eq!(window.diff(), all);
    }

    #[test]
    fn next_change_opens_its_file_and_leaves_the_others_folded() {
        let making = eight();
        let mut window = window_with(&making);
        window.switch(FILE);
        window.switch(SECOND);
        window.click("Next change");
        assert_eq!(open(&window, &making), [0]);
        assert!(window.is_open(FILE) && !window.is_open(SECOND));
        window.click("Unfold all");
        window.click("Previous change");
        assert_eq!(open(&window, &making), [ALL_OF_B]);
        assert!(window.is_open(FILE) && window.is_open(SECOND));
    }

    #[test]
    fn in_a_step_with_one_change_it_says_only_that_it_is_folded() {
        for (made, arrow) in [
            (
                functions("src/a.rs", "only", 1),
                "function only_0, its code changed, +1 −1",
            ),
            (functions("src/a.rs", "only", 1), "file src/a.rs, +1 −1"),
            (Made::counted("src/a.rs", 0, 3), "file src/a.rs, +3 −0"),
        ] {
            let making = Making::of(vec![made]);
            let mut window = window_with(&making);
            let whole = window.whole_box().rect();
            assert_eq!(window.sentence(), "file src/a.rs", "it has none yet");
            window.switch(arrow);
            assert_eq!(window.sentence(), "1 change, folded", "{arrow}");
            assert_eq!(open(&window, &making), [] as [usize; 0]);
            for name in NAMES {
                assert!(window.harness.query_by_label(name).is_none());
            }
            assert_eq!(window.whole_box().rect(), whole);
            window.switch(arrow);
            assert_eq!(window.sentence(), "file src/a.rs");
        }
    }

    /// Two hundred lines take more room than the two of each change.
    #[test]
    fn a_path_that_would_reach_the_number_of_its_lines_goes_on_below() {
        let path = "src/just/as/long/as/it/may.rs";
        let making = Making::of(vec![functions(path, "one", 100)]);
        let mut window = window(making.state());
        window.harness.state_mut().diff_width = 300.0;
        window.harness.run();
        window.read(making.diff(1));
        let lines = window.place_of("+100 −100");
        let [start, end] = ["src/just/as/long/as/it/may", ".rs"].map(|part| window.place_of(part));
        assert!(start.max.x < lines.min.x, "{start}, {lines}");
        assert!(end.min.y > start.max.y, "{start}, {end}");
    }

    #[test]
    fn everything_has_room_in_a_narrow_pane_with_anything_folded() {
        let sizes = [
            (440.0, 3),
            (300.0, 3),
            (212.0, 3),
            (300.0, 100),
            (212.0, 100),
        ];
        for (width, changes) in sizes {
            let making = Making::of(vec![
                functions("src/a/rather/long/path/to/one.rs", "one", changes),
                Made::counted("src/another/rather/long/path.rs", 0, 1_000),
            ]);
            let mut window = window(making.state());
            window.harness.state_mut().diff_width = width;
            window.harness.run();
            window.read(making.diff(1));
            let left = WINDOW[0] - width;
            for _ in 0..3 {
                for (text, at) in window.drawn() {
                    if at.min.x >= left && !text.is_empty() {
                        assert!(at.max.x <= WINDOW[0], "{width}: {text} at {at}");
                    }
                }
                // A path never stands on the number of its lines.
                for (name, _, _) in window.all_arrows() {
                    let row = window.arrow(&name).rect();
                    let first = Rect::from_min_size(row.min, vec2(width, 18.0));
                    let mut its = window.drawn();
                    its.retain(|(text, at)| !text.is_empty() && first.contains(at.center()));
                    for (i, (text, at)) in its.iter().enumerate() {
                        let others = its.iter().skip(i + 1);
                        for (other, beside) in others {
                            assert!(!at.intersects(beside.shrink(0.5)), "{text} and {other}");
                        }
                    }
                }
                // It stands beside the first row of the path and no other.
                let its = window.drawn();
                let numbers = its
                    .iter()
                    .filter(|(text, _)| *text == format!("+{changes} −{changes}"));
                assert_eq!(numbers.count(), 1, "{width}");
                let (name, _, _) = window.all_arrows().swap_remove(1);
                window.switch(&name);
                window.focus("Fold all");
                window.press(Key::Space);
            }
        }
    }
}

mod the_map {
    use super::*;

    #[test]
    fn space_folds_a_change_and_opens_it_with_its_file() {
        let making = eight();
        let mut window = window_with(&making);
        let ids = ids(&making);
        window.space_on_the_map(&ids[3]);
        assert_eq!(open(&window, &making), [0, 1, 2, 4, 5, 6, 7]);
        assert!(window.is_open(FILE));
        window.switch(FILE);
        // All seven are folded there now, and the one that is opened brings its File along.
        window.space_on_the_map(&ids[3]);
        assert_eq!(window.sentence(), "8 changes, none folded");
        window.switch(&window.arrows()[2].0.clone());
        window.switch(FILE);
        window.space_on_the_map(&ids[4]);
        assert!(window.is_open(FILE));
        assert_eq!(open(&window, &making), [0, 1, 3, 4, 5, 6, 7]);
        // Lines outside every function have the id of their File, and fold with it.
        window.space_on_the_map(&ids[ALL_OF_B]);
        assert!(!window.is_open(SECOND));
        window.space_on_the_map(&ids[ALL_OF_B]);
        assert!(window.is_open(SECOND));
    }

    #[test]
    fn space_folds_the_only_change_of_a_step_too() {
        let making = Making::of(vec![functions("src/a.rs", "only", 1)]);
        let mut window = window_with(&making);
        window.space_on_the_map(&ids(&making)[0]);
        assert_eq!(window.sentence(), "1 change, folded");
        window.space_on_the_map(&ids(&making)[0]);
        assert_eq!(open(&window, &making), [0]);
    }

    /// With a pane so low that what is above the end can come to the top with all else folded.
    fn low(making: &Making) -> Window {
        let mut window = window_with(making);
        window.harness.set_size([WINDOW[0], 210.0].into());
        window.harness.run();
        window
    }

    /// The first line of a Function of [`eight`] is at the top, by its number in the File.
    fn assert_at_its_first_line(window: &Window, function: usize) {
        assert_eq!(window.first(), (selected::first_line(function), 0.0));
    }

    #[test]
    fn a_click_on_a_folded_function_opens_it_alone_and_brings_its_first_line() {
        let making = eight();
        let mut window = low(&making);
        let ids = ids(&making);
        window.click("Fold all");
        window.asks();
        window.click_on_the_map(&ids[4]);
        assert_eq!(open(&window, &making), [4]);
        assert_at_its_first_line(&window, 4);
        window.click_on_the_map(&ids[2]);
        assert_eq!(open(&window, &making), [2, 4]);
        assert_at_its_first_line(&window, 2);
        // Again it folds nothing, and Space does.
        window.click_on_the_map(&ids[2]);
        assert_eq!(open(&window, &making), [2, 4]);
        window.space_on_the_map(&ids[2]);
        assert_eq!(open(&window, &making), [4]);
        assert_eq!(window.asks(), [], "the lines are there");
    }

    #[test]
    fn a_click_on_a_function_opens_its_file_and_the_others_in_it_are_as_they_were() {
        let making = eight();
        let mut window = low(&making);
        let ids = ids(&making);
        window.space_on_the_map(&ids[1]);
        window.space_on_the_map(&ids[3]);
        window.switch(FILE);
        window.switch(SECOND);
        window.click_on_the_map(&ids[3]);
        assert!(window.is_open(FILE) && !window.is_open(SECOND));
        assert_eq!(open(&window, &making), [0, 2, 3, 4, 5, 6]);
        assert_at_its_first_line(&window, 3);
    }

    #[test]
    fn a_click_on_a_folded_file_opens_it_with_its_changes_as_they_were() {
        let making = eight();
        let mut window = low(&making);
        let [first, second] = ["src/a.rs", "src/b.rs"].map(|at| BlockId::file(&path(at)));
        window.space_on_the_map(&ids(&making)[1]);
        window.switch(FILE);
        window.switch(SECOND);
        window.click_on_the_map(&first);
        assert_eq!(open(&window, &making), [0, 2, 3, 4, 5, 6]);
        assert!(window.at_the_top().starts_with("file src/a.rs"));
        // All of this file is one with it.
        window.click_on_the_map(&second);
        assert_eq!(open(&window, &making), [0, 2, 3, 4, 5, 6, ALL_OF_B]);
        assert!(window.at_the_top().starts_with("file src/b.rs"));
        window.click_on_the_map(&second);
        assert!(window.is_open(&format!("{SECOND}{}", selected::SELECTED)));
    }

    /// Those lines have the id of the File, and what is on the map is the File.
    #[test]
    fn a_click_on_a_file_leaves_its_lines_outside_every_function_folded() {
        let mut made = functions("src/a.rs", "one", 1);
        made.rows
            .splice(0..0, ["+use b;".to_owned(), " ".to_owned()]);
        let rows = made.functions[0].rows.clone();
        made.functions[0].rows = rows.start + 2..rows.end + 2;
        let making = Making::of(vec![made]);
        let mut window = window_with(&making);
        let file = BlockId::file(&path("src/a.rs"));
        window.switch("Rest of the file, +1 −0");
        window.click_on_the_map(&file);
        assert_eq!(open(&window, &making), [1]);
        window.switch(&format!("file src/a.rs, +2 −1{}", selected::SELECTED));
        assert_eq!(open(&window, &making), [] as [usize; 0]);
        window.click_on_the_map(&file);
        assert_eq!(open(&window, &making), [1]);
    }

    #[test]
    fn with_whole_file_on_a_click_goes_to_the_first_line_once_it_is_read() {
        let making = eight();
        let mut window = low(&making);
        window.whole(&making);
        window.click("Fold all");
        window.serve_diff(&making);
        window.asks();
        let fifth = ids(&making).swap_remove(4);
        window.click_on_the_map(&fifth);
        assert_eq!(window.asks().len(), 1);
        window.serve_diff(&making);
        assert_eq!(open(&window, &making), [4]);
        assert_at_its_first_line(&window, 4);
        window.click_on_the_map(&fifth);
        assert_eq!(window.asks(), [], "nothing was folded");
    }

    #[test]
    fn a_click_on_what_is_not_of_the_step_opens_nothing_and_leaves_the_diff() {
        let making = eight();
        let mut window = window_with(&making);
        window.click("Fold all");
        let before = window.diff();
        window.click_on_the_map(&BlockId::file(&path("src/c.rs")));
        assert_eq!(open(&window, &making), [] as [usize; 0]);
        assert_eq!(window.diff(), before);
    }

    /// A Function in a folded File is selected at the path, since that stands for it.
    #[test]
    fn what_is_selected_in_a_folded_file_is_marked_at_its_path() {
        let making = eight();
        let mut window = window_with(&making);
        window.switch(FILE);
        let marked = |window: &Window| {
            let its = window.all_arrows().into_iter().map(|its| its.0);
            its.filter(|told| told.ends_with(selected::SELECTED))
                .collect::<Vec<_>>()
        };
        let function = ids(&making).swap_remove(2);
        window.harness.state_mut().selected = Some(function);
        window.harness.run();
        let name = format!("{FILE}{}", selected::SELECTED);
        assert_eq!(marked(&window), std::slice::from_ref(&name));
        window.switch(&name);
        assert!(marked(&window)[0].starts_with("function one_2, "));
        assert_eq!(marked(&window).len(), 1);
    }
}

#[test]
fn another_step_and_back_before_a_frame_opens_every_file() {
    let mut making = Making {
        packages: vec![("other".to_owned(), "other".to_owned())],
        ..eight()
    };
    making.files.push(Made::counted("other/c.rs", 1, 1));
    let mut window = window_with(&making);
    let all = (window.diff(), window.all_arrows());
    window.switch(&window.arrows()[0].0.clone());
    window.switch(FILE);
    let shown = window.harness.state_mut();
    shown.update(after(&making.state(), move_to(2)));
    shown.update(making.state());
    window.harness.run();
    assert_eq!((window.diff(), window.all_arrows()), all);
}

/// The words that the design page has are those of the window.
#[test]
fn the_design_page_has_the_words_of_the_bar_and_of_a_file() {
    let design = include_str!("../../../../development/design/pull-request-view.md");
    for words in [
        "`Fold all`",
        "`Unfold all`",
        "`2 changes, none folded`",
        "`2 changes, 1 folded`",
        "`2 changes, all folded`",
        "`1 change, folded`",
        "`file src/a.rs, +10 −14`",
    ] {
        assert!(design.contains(words), "{words}");
    }
}
