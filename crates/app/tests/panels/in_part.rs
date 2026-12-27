//! A File whose code couldn't be read in full says so in the diff (D-128, D-143).

use service::api::FileStatus;

use super::*;

const IN_PART: &str = "Orrery couldn't read all of this file's code, so a function may be missing \
    on the map.";
const AND_WHOLE: &str = "Orrery couldn't read all of this file's code, so a function may be \
    missing on the map. Every changed line is here.";

/// #565 with `calls.rs` read in part.
fn in_part() -> Making {
    let mut making = pull_request_565();
    let calls = making.files.iter_mut().find(|made| made.path == CALLS);
    calls.unwrap().is_in_part = true;
    making
}

#[test]
fn it_stands_once_under_the_path_in_the_colour_of_secondary_text_and_wraps() {
    let making = in_part();
    let window = window_with(&making);
    let told = window.diff();
    let at = told.iter().position(|told| *told == CALLS_TOLD).unwrap();
    assert_eq!(told[at + 1], AND_WHOLE);
    assert_eq!(
        told.iter().filter(|told| told.contains("Orrery")).count(),
        1
    );

    let mut drawn = window.drawn();
    drawn.retain(|(text, _)| !text.is_empty());
    let path = drawn.iter().position(|(text, _)| text == CALLS).unwrap();
    // As many rows as the sentence needs come below the path.
    let mut left = AND_WHOLE;
    let mut below = window.place_of(CALLS).center().y;
    for (text, place) in &drawn[path + 1..] {
        let Some(rest) = left.strip_prefix(text.as_str()) else {
            break;
        };
        assert_eq!(place.center().y.round(), (below + 18.0).round(), "{text}");
        assert!(place.max.x <= WINDOW[0]);
        assert_eq!(place.min.x, window.place_of(CALLS).min.x, "{text}");
        assert_eq!(window.color_of(text), look::SECONDARY_TEXT);
        // It belongs to the File and not to its lines, so it has the tile's background.
        let shapes = window.harness.output().shapes.iter();
        let mut behind = shapes.filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(rect) if rect.rect.height() == 18.0 => Some(rect),
            _ => None,
        });
        let behind = behind.find(|rect| rect.rect.contains(place.center()));
        assert_eq!(behind.unwrap().fill, look::TILE);
        (left, below) = (rest, place.center().y);
    }
    assert_eq!(left, "", "{drawn:?}");
    // The design page has the words.
    let design = include_str!("../../../../development/design/pull-request-view.md");
    let (_, whole) = AND_WHOLE.split_at(IN_PART.len() + 1);
    assert!(design.contains(IN_PART) && design.contains(whole));
}

#[test]
fn a_file_read_in_full_and_the_other_steps_say_nothing_of_it() {
    let has_it = |window: &Window| {
        window
            .told()
            .iter()
            .any(|told| told.contains("Orrery couldn"))
    };
    assert!(!has_it(&window_with(&pull_request_565())));
    let making = in_part();
    let mut window = window_with(&making);
    assert!(has_it(&window));
    window.press(Key::ArrowRight);
    window.serve();
    window.read(making.diff(2));
    assert!(!has_it(&window));
}

/// Hiding a change takes nothing away that is said of the File, and Tab passes it by.
#[test]
fn it_stays_with_changes_folded_and_is_no_stop_for_the_focus() {
    let making = in_part();
    let mut window = window_with(&making);
    for name in [CALL, ROUTED] {
        window.switch(name);
        window.serve_diff(&making);
        assert!(window.diff().contains(&AND_WHOLE.to_owned()));
    }
    window.focus_diff();
    for _ in 0..12 {
        window.press(Key::Tab);
        assert!(!window.focused().is_some_and(|name| name.contains("Orrery")));
    }
}

mod security {
    use super::*;

    /// Files named with our own sentences. Each stands as a path, and what is said below it is what
    /// is said below any other.
    #[test]
    fn given_a_name_with_our_own_words_then_the_same_is_said_as_of_any_other() {
        for name in [AND_WHOLE, "src/lib.rs"] {
            for is_in_part in [false, true] {
                let mut made = Made::counted(name, 1, 1);
                made.is_in_part = is_in_part;
                made.status = FileStatus::Renamed {
                    from: path(IN_PART),
                };
                let told = window_with(&Making::of(vec![made])).diff();
                let named = format!("file {name}");
                let moved = format!("Moved from {IN_PART}");
                let said: &[&str] = if is_in_part { &[AND_WHOLE] } else { &[] };
                let expected = [&[&*named, &*moved], said, &["All of this file, +1 −1"]].concat();
                assert_eq!(told[..expected.len()], expected);
            }
        }
    }
}
