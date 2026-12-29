//! The button in the diff that opens the map of a Function (D-199).

use egui::{Rect, pos2};

use super::*;

const NAME: &str = "a_name_with_words_in_it_that_takes_more_than_one_row_beside_its_button";

fn wide(width: f32, making: &Making) -> Window {
    let mut window = window(making.state());
    window.harness.state_mut().diff_width = width;
    window.harness.run();
    window.read(making.diff(1));
    window
}

fn button(window: &Window, name: &str) -> Rect {
    let told = format!("Open the map of {name}");
    window.harness.get_by_label(&told).rect()
}

/// The lines of the change stand 5 from the edge, and 10 between them and the button.
#[test]
fn it_stands_between_the_name_and_the_lines_and_is_short_below_400() {
    let making = Making::of(vec![functions("src/a.rs", NAME, 1)]);
    for (width, words) in [
        (212.0, "Map"),
        (399.0, "Map"),
        (400.0, "Open its map"),
        (800.0, "Open its map"),
    ] {
        let window = wide(width, &making);
        let place = button(&window, &format!("{NAME}_0"));
        let drawn = window.drawn();
        let of_button = drawn.iter().find(|(_, at)| place.contains(at.center()));
        assert_eq!(of_button.unwrap().0, words, "{width}");
        let on_its_row = |at: &Rect| place.y_range().contains(at.center().y);
        let mut lines = drawn.iter().filter(|(text, _)| text == "+1 −1");
        let (_, lines) = lines.find(|(_, at)| on_its_row(at)).unwrap();
        assert!((WINDOW[0] - 5.0 - lines.max.x).abs() < 0.6, "{width}");
        assert!(
            (lines.min.x - 5.0 - place.max.x).abs() < 0.6,
            "{width}: {place} {lines}"
        );
        let is_name = |text: &str| !text.is_empty() && NAME.contains(text.trim_end_matches("_0"));
        let names = drawn
            .iter()
            .filter(|(text, at)| is_name(text) && at.min.x > WINDOW[0] - width && on_its_row(at));
        let end = names.map(|(_, at)| at.max.x).fold(0.0, f32::max);
        assert!(end > 0.0 && end <= place.min.x, "{width}: {end} {place}");
    }
}

/// Also if only a part of the change is in view.
#[test]
fn a_press_on_it_leaves_the_diff_where_it_is_and_the_keys_bring_it_into_view() {
    let making = Making::of(vec![functions("src/a.rs", "one", 40)]);
    let mut window = wide(440.0, &making);
    window.harness.hover_at(pos2(WINDOW[0] - 200.0, 500.0));
    // So far that a row with a button is half gone at the top.
    let mut place = Rect::NOTHING;
    for _ in 0..60 {
        window.harness.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -7.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: Modifiers::NONE,
        });
        window.harness.run_steps(20);
        let top = window.top();
        let its = (0..40).map(|at| button(&window, &format!("one_{at}")));
        let half = its
            .into_iter()
            .find(|at| at.min.y < top - 1.0 && at.max.y > top + 3.0);
        if let Some(half) = half {
            place = half;
            break;
        }
    }
    assert!(place.is_positive());
    let before = window.drawn();
    window.click_at(pos2(place.center().x, place.max.y - 2.0));
    assert_eq!(window.harness.state().map_of.len(), 1);
    let texts = |all: Vec<(String, Rect)>| {
        let its = all.into_iter().map(|(text, at)| (text, at.min.y));
        its.collect::<Vec<_>>()
    };
    assert_eq!(texts(window.drawn()), texts(before));
    // With the keys it comes into view.
    assert!(
        !window
            .harness
            .ctx
            .content_rect()
            .contains_rect(button(&window, "one_30"))
    );
    window.focus("Open the map of one_30");
    let place = button(&window, "one_30");
    assert!(
        place.min.y >= window.top() && place.max.y <= WINDOW[1],
        "{place}"
    );
}

#[test]
fn m_opens_it_once_however_long_you_hold_it() {
    let making = Making::of(vec![functions("src/a.rs", "one", 2)]);
    let mut window = wide(440.0, &making);
    window.focus("Open the map of one_1");
    for repeat in [false, true, true] {
        window.harness.event(egui::Event::Key {
            key: Key::M,
            physical_key: None,
            pressed: true,
            repeat,
            modifiers: Modifiers::NONE,
        });
        window.harness.run();
    }
    assert_eq!(window.harness.state().map_of.len(), 1);
}

/// The next press of Tab would start at the top of the window.
#[test]
fn the_focus_is_never_lost_with_it() {
    let making = pull_request_565();
    let mut window = window(making.state());
    window.read(making.diff(1));
    let of = "claims_for_routed";
    window.focus(&format!("Open the map of {of}"));
    window.someone_else_does(Command::MoveMarker(step(2)));
    let label = format!("Open the map of {of}");
    assert!(window.harness.query_by_label(&label).is_none());
    assert_eq!(window.focused().as_deref(), Some("Diff of Step 2 of 3"));
}
