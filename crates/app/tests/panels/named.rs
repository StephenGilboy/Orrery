//! The row of the bar that names the only change that is open (D-112), or else what the diff was last
//! led to (D-118, D-158).

use super::*;

/// Three changes in `routed.rs`, one of them outside any Function, and one in `whole.rs`.
fn four() -> Making {
    let mut routed = functions("crates/a/src/routed.rs", "Claims::one", 2);
    routed.rows.push("+use outside;".to_owned());
    let whole = Made::new("whole.rs", 3, &[(2, &["+use all;"])]);
    Making::of(vec![routed, whole])
}

/// What the bar says of each change of [`four`], in the order of the diff.
const NAMES: [&str; 4] = [
    "Claims::one_0",
    "Claims::one_1",
    "routed.rs, rest of the file",
    "whole.rs, all of this file",
];

/// The same in the tree.
fn told(name: &str) -> String {
    let what = if name.contains(".rs") {
        "file"
    } else {
        "function"
    };
    format!("{what} {name}")
}

impl Window {
    /// What stands in the row, which is between the last buttons and the diff. A text there is in
    /// the accessibility tree too, and is read out when it changes if it is the one that is open.
    fn name(&self) -> Option<String> {
        let row = self.row();
        let texts = self.drawn().into_iter();
        let mut texts = texts.filter(|(_, place)| row.contains(place.center()));
        let text = texts.next().map(|(text, _)| text);
        assert!(texts.next().is_none());

        let nodes = self.harness.root().children_recursive();
        let mut labels = nodes.filter(|node| {
            node.accesskit_node().role() == Role::Label && row.contains(node.rect().center())
        });
        let told = labels.next();
        assert_eq!(told.is_some(), text.is_some());
        if let Some(told) = told {
            let is_one = self.are_open().iter().filter(|is| **is).count() == 1;
            let expected = if is_one { Live::Polite } else { Live::Off };
            assert_eq!(told.accesskit_node().live(), expected);
        }
        text
    }

    /// Leads the diff to this from the map, or to the System.
    fn lead_to(&mut self, block: Option<&BlockId>) {
        let to = block.cloned().unwrap_or_else(BlockId::system);
        self.harness.state_mut().panes.select(&to);
        // One frame is enough.
        self.harness.step();
    }

    fn row(&self) -> Rect {
        let buttons = self.button("Next change").rect();
        let pane = self.diff_pane().rect();
        Rect::from_x_y_ranges(pane.x_range(), buttons.max.y..=buttons.max.y + NAME)
    }
}

#[test]
fn next_change_names_each_in_the_words_of_its_own_row_at_once() {
    let making = four();
    let mut window = window_with(&making);
    assert_eq!(window.name(), None);
    window.whole(&making);
    for name in NAMES {
        window.click("Next change");
        // It is the one to come, while the lines of the one before are still there.
        assert_eq!(window.sentence(), READING);
        assert_eq!(window.name().as_deref(), Some(name));
        assert!(window.tells(&told(name)), "{name}: {:?}", window.diff());
        window.serve_diff(&making);
        assert_eq!(window.sentence(), "4 changes, 3 folded");
        assert_eq!(window.name().as_deref(), Some(name));
    }
    window.click("Previous change");
    assert_eq!(window.name().as_deref(), Some(NAMES[2]));
    // With all of them open it is still the one that the diff was led to, whose File it is here.
    window.click("Unfold all");
    assert_eq!(window.name().as_deref(), Some("crates/a/src/routed.rs"));
}

#[test]
fn led_to_nothing_it_is_there_whenever_exactly_one_is_open() {
    let making = four();
    let mut window = window_with(&making);
    let boxes: Vec<_> = window.arrows().into_iter().map(|(name, _)| name).collect();
    for name in &boxes[..2] {
        window.switch(name);
        assert_eq!(window.name(), None);
    }
    window.switch(&boxes[3]);
    assert_eq!(window.name().as_deref(), Some(NAMES[2]));
    window.switch(&boxes[2]);
    assert_eq!(window.name(), None);
    window.switch(&boxes[0]);
    assert_eq!(window.name().as_deref(), Some(NAMES[0]));
}

#[test]
fn it_has_the_colours_of_the_row_of_the_change() {
    let making = four();
    let mut window = window_with(&making);
    window.click("Previous change");
    let shapes = window.harness.output().shapes.iter();
    let mut colors = shapes.filter_map(|clipped| match &clipped.shape {
        egui::Shape::Text(text) if text.galley.text() == NAMES[3] => {
            let parts = text.galley.job.sections.iter();
            Some(parts.map(|part| part.format.color).collect::<Vec<_>>())
        }
        _ => None,
    });
    assert_eq!(colors.next(), Some(vec![look::TEXT, look::SECONDARY_TEXT]));
}

mod led_to {
    use super::*;

    const ROUTED: &str = "crates/a/src/routed.rs";

    fn file(at: &str) -> BlockId {
        BlockId::file(&path(at))
    }

    #[test]
    fn with_none_or_several_open_it_is_what_the_diff_was_led_to_whether_folded_or_not() {
        let mut making = four();
        making.files.push(functions("tests/other.rs", "two", 2));
        assert_eq!(making.state().walkthrough.steps().len(), 2);
        let of_step_2 = making.diff(2).files[0].changes[0].id.clone();
        let ids = ids(&making);
        let mut window = window_with(&making);
        let boxes: Vec<_> = window.arrows().into_iter().map(|(name, _)| name).collect();
        // All four, then three, two and none of them.
        for folded in [&[][..], &[0], &[1], &[2, 3]] {
            for at in folded {
                window.switch(&boxes[*at]);
            }
            for (block, name) in [
                (&ids[0], NAMES[0]),
                (&file(ROUTED), ROUTED),
                (&ids[1], NAMES[1]),
                (&file("whole.rs"), "whole.rs"),
            ] {
                window.lead_to(Some(block));
                assert_eq!(window.name().as_deref(), Some(name));
                assert!(window.tells(&told(name)));
            }
            // A File and a Function of Step 2, and what is in no Step, as a Package.
            let other = file("tests/other.rs");
            let none = file("no.rs");
            for none in [None, Some(&other), Some(&of_step_2), Some(&none)] {
                window.lead_to(none);
                assert_eq!(window.name(), None);
            }
        }
    }

    #[test]
    fn with_one_shown_it_is_that_one_wherever_the_diff_was_led() {
        let making = four();
        let ids = ids(&making);
        let mut window = window_with(&making);
        window.click("Previous change");
        for block in [&ids[0], &file(ROUTED), &file("whole.rs"), &file("no.rs")] {
            window.lead_to(Some(block));
            assert_eq!(window.name().as_deref(), Some(NAMES[3]));
        }
        window.click("Unfold all");
        assert_eq!(window.name(), None);
        window.lead_to(Some(&ids[1]));
        assert_eq!(window.name().as_deref(), Some(NAMES[1]));
    }

    /// Or it might not be said, as nothing in the row has changed.
    #[test]
    fn the_same_name_is_another_text_in_the_tree_once_it_is_the_one_open() {
        let making = four();
        let mut window = window_with(&making);
        let id = |window: &Window| {
            let mut nodes = window.harness.root().children_recursive();
            let row = window.row();
            let is_it = |node: &Node<'_>| {
                node.value() == Some(told(NAMES[0])) && row.contains(node.rect().center())
            };
            nodes.find(is_it).unwrap().accesskit_node().id()
        };
        window.lead_to(Some(&ids(&making)[0]));
        let selected = id(&window);
        window.click("Next change");
        assert_eq!(window.name().as_deref(), Some(NAMES[0]));
        assert_ne!(id(&window), selected);
    }

    #[test]
    fn it_is_there_while_the_diff_is_read_or_can_not_be_and_after_a_scroll() {
        let making = eight();
        let ids = ids(&making);
        let mut window = window(making.state());
        window.lead_to(Some(&ids[0]));
        assert_eq!(window.name().as_deref(), Some("one_0"));
        let wanted = window.harness.state().asked.last.clone().unwrap();
        window.fail(&wanted);
        window.lead_to(Some(&ids[1]));
        assert_eq!(window.name().as_deref(), Some("one_1"));
        window.click("Try again");
        window.serve_diff(&making);
        window.focus_diff();
        window.press(Key::PageDown);
        assert_eq!(window.name().as_deref(), Some("one_1"));
    }

    #[test]
    fn nothing_below_the_row_moves() {
        let making = four();
        let mut window = window_with(&making);
        let places = |window: &Window| {
            let row = window.row();
            let drawn = window.drawn().into_iter();
            let its = drawn.filter(|(_, at)| !row.contains(at.center()));
            its.collect::<Vec<_>>()
        };
        let before = places(&window);
        for block in [&file(ROUTED), &ids(&making)[0]] {
            window.lead_to(Some(block));
            assert_eq!(places(&window), before);
        }
    }

    #[test]
    fn a_path_has_the_colour_of_its_row_and_loses_its_start_if_it_is_too_long() {
        let folder = "a_folder/".repeat(20);
        let at = format!("start/{folder}end.rs");
        let making = Making::of(vec![functions(&at, "one", 2)]);
        let mut window = window_with(&making);
        window.lead_to(Some(&file(&at)));
        let name = window.name().unwrap();
        assert!(name.starts_with('…') && name.ends_with("a_folder/end.rs"));
        assert_eq!(window.color_of(&name), look::TEXT);
        let room = window.row().shrink2(egui::vec2(12.0, 0.0));
        assert!(room.contains_rect(window.place_of(&name)));
        assert!(window.tells(&told(&at)), "the tree has all of it");
    }

    #[test]
    fn a_file_that_only_moved_has_its_new_path() {
        let mut moved = Made::new("src/new.rs", 5, &[]);
        let from = path("src/old.rs");
        moved.status = FileStatus::Renamed { from };
        let making = Making::of(vec![functions("src/a.rs", "one", 2), moved]);
        let mut window = window_with(&making);
        window.lead_to(Some(&file("src/new.rs")));
        assert_eq!(window.name().as_deref(), Some("src/new.rs"));
        window.lead_to(Some(&file("src/old.rs")));
        assert_eq!(window.name(), None);
    }

    #[test]
    fn a_step_with_one_change_has_no_row_for_it() {
        let making = Making::of(vec![functions("src/a.rs", "one", 1)]);
        let mut window = window_with(&making);
        let before = window.drawn();
        window.lead_to(Some(&ids(&making)[0]));
        assert_eq!(window.drawn(), before);
    }
}

/// The row fills while the pointer is on the arrow (D-108).
#[test]
fn the_arrow_that_is_pressed_stays_where_it_is_while_the_row_fills_and_empties() {
    let making = pull_request_565();
    let mut window = window_with(&making);
    let before = window.arrow(CALL).rect();
    for name in [Some("claims_for_routed"), None] {
        window.arrow(CALL).click();
        window.harness.run();
        assert_eq!(window.name().as_deref(), name);
        assert_eq!(window.arrow(CALL).rect(), before);
        window.serve_diff(&making);
        assert_eq!(window.arrow(CALL).rect(), before);
    }
}

#[test]
fn a_step_with_one_change_has_no_row_for_it() {
    let window = window_with(&with_packages(1));
    let whole = window.whole_box().rect();
    let path = window.place_of("crates/package-00/src/lib.rs");
    assert!(path.min.y - whole.max.y < 30.0, "{path} and {whole}");
}

#[test]
fn a_long_name_loses_its_start_and_what_is_said_of_a_file_is_whole() {
    let long = "x".repeat(200);
    let function = functions("src/a.rs", &format!("start{long}"), 1);
    let whole = Made::new(&format!("start{long}end.rs"), 3, &[(2, &["+use all;"])]);
    let making = Making::of(vec![function, whole]);
    let mut window = window_with(&making);
    for end in ["x_0", "xend.rs, all of this file"] {
        window.click("Next change");
        let name = window.name().unwrap();
        assert!(name.starts_with("…x") && name.ends_with(end), "{name}");
        // All of these letters are drawn, and none is cut at the end.
        let shapes = window.harness.output().shapes.iter();
        let is_cut = shapes.filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) if text.galley.text() == name => Some(text.galley.elided),
            _ => None,
        });
        assert_eq!(is_cut.collect::<Vec<_>>(), [false]);
        let place = window.place_of(&name);
        let room = window.row().shrink2(egui::vec2(12.0, 0.0));
        assert!(room.contains_rect(place), "{place} in {room}");
        assert!(room.max.x - place.max.x < 8.0, "{place} in {room}");
        // The tree has all of it.
        let whole = format!("start{long}{}", end.trim_start_matches('x'));
        assert!(window.tells(&told(&whole)));
    }
}

/// egui rounds the width of a text, so two measured by themselves can be wider together.
#[test]
fn what_is_said_of_a_file_is_whole_in_a_pane_of_every_width() {
    let name = format!("{}.rs", "x".repeat(200));
    let functions = functions("src/a.rs", "one", 1);
    let whole = Made::new(&name, 3, &[(2, &["+use all;"])]);
    let making = Making::of(vec![functions, whole]);
    let mut window = window_with(&making);
    window.click("Previous change");
    window.serve_diff(&making);
    for width in 280..800 {
        window.harness.state_mut().diff_width = width as f32;
        window.harness.step();
        let shapes = window.harness.output().shapes.iter();
        let mut is_cut = shapes.filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) if text.galley.text().ends_with(".rs, all of this file") => {
                Some(text.galley.elided)
            }
            _ => None,
        });
        assert_eq!(is_cut.next(), Some(false), "{width}");
    }
}

mod security {
    use super::*;

    /// As in the row of the change itself.
    #[test]
    fn a_name_with_marks_or_100_000_letters_stays_in_its_row() {
        let name = format!("{}\u{202e}b\u{200b}c", "x".repeat(100_000));
        let making = Making::of(vec![functions("src/a.rs", &name, 2)]);
        let mut window = window_with(&making);
        window.click("Next change");
        let shown = window.name().unwrap();
        assert!(shown.starts_with("…x"), "{shown}");
        assert!(shown.ends_with("x[U+202E]b[U+200B]c_0"), "{shown}");
        let place = window.place_of(&shown);
        assert!(window.row().contains_rect(place) && place.height() < 18.0);
        let told = window.told().into_iter();
        let told = told
            .filter(|told| told.starts_with("function xx"))
            .map(|told| told.len());
        assert!(told.max().unwrap() < 10_020);
    }

    /// Its colour tells that all of it is a name.
    #[test]
    fn a_function_called_as_a_whole_file_is_in_one_colour() {
        let mut made = functions("src/a.rs", "a", 2);
        made.functions[0].name = "b.rs, all of this file".to_owned();
        let making = Making::of(vec![made]);
        let mut window = window_with(&making);
        window.click("Next change");
        let name = window.name().unwrap();
        assert_eq!(name, "b.rs, all of this file");
        let shapes = window.harness.output().shapes.iter();
        let mut colors = shapes.filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) if text.galley.text() == name => Some(
                text.galley
                    .job
                    .sections
                    .iter()
                    .all(|part| part.byte_range.is_empty() || part.format.color == look::TEXT),
            ),
            _ => None,
        });
        assert_eq!(colors.next(), Some(true));
    }
}
