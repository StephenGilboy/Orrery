//! The row of the bar that names the one change that is shown (D-112).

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
    "routed.rs, outside any function",
    "whole.rs, all of this file",
];

impl Window {
    /// What stands in the row, which is between the last buttons and the diff. A text there is in
    /// the accessibility tree too, and is read out when it changes.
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
            assert_eq!(told.accesskit_node().live(), Live::Polite);
        }
        text
    }

    fn row(&self) -> Rect {
        let buttons = self.button("Next change").rect();
        let pane = self.diff_pane().rect();
        Rect::from_x_y_ranges(pane.x_range(), buttons.max.y..=self.top())
    }
}

#[test]
fn next_change_names_each_in_the_words_of_its_own_row_at_once() {
    let making = four();
    let mut window = window_with(&making);
    assert_eq!(window.name(), None);
    for name in NAMES {
        window.click("Next change");
        // It is the one to come, while the lines of the one before are still there.
        assert_eq!(window.sentence(), READING);
        assert_eq!(window.name().as_deref(), Some(name));
        assert!(window.tells(name), "{name}: {:?}", window.diff());
        window.serve_diff(&making);
        assert_eq!(window.sentence(), "Showing 1 of 4 changes");
        assert_eq!(window.name().as_deref(), Some(name));
    }
    window.click("Previous change");
    assert_eq!(window.name().as_deref(), Some(NAMES[2]));
    window.click("Show all");
    assert_eq!(window.name(), None);
}

#[test]
fn it_is_there_whenever_exactly_one_is_shown_and_not_with_none_or_several() {
    let making = four();
    let mut window = window_with(&making);
    let boxes: Vec<_> = window.boxes().into_iter().map(|(name, _)| name).collect();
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

/// The row fills while the pointer is on the checkbox (D-108).
#[test]
fn the_checkbox_that_is_pressed_stays_where_it_is_while_the_row_fills_and_empties() {
    let making = pull_request_565();
    let mut window = window_with(&making);
    let before = window.checkbox(CALL).rect();
    for name in [Some("claims_for_routed"), None] {
        window.checkbox(CALL).click();
        window.harness.run();
        assert_eq!(window.name().as_deref(), name);
        assert_eq!(window.checkbox(CALL).rect(), before);
        window.serve_diff(&making);
        assert_eq!(window.checkbox(CALL).rect(), before);
    }
}

#[test]
fn a_step_with_one_change_has_no_row_for_it() {
    let window = window_with(&with_packages(1));
    let whole = window.checkbox(WHOLE).rect();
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
        assert!(window.tells(&whole));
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
            .filter(|told| told.starts_with("xx"))
            .map(|told| told.len());
        assert!(told.max().unwrap() < 10_010);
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
