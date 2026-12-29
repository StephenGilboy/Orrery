//! From a Function in the list or the diff to its map, and back (D-182, D-199).

use egui::accesskit::{Role, Toggled};
use egui::{
    Event, Key, Modifiers, MouseWheelSource, MouseWheelUnit, PointerButton, Pos2, TouchPhase, pos2,
    vec2,
};
use service::api::Command;

use super::answers::{CALLS, Made, Making, pull_request_565};
use super::changes::{after, step};
use super::followed::there;
use super::open::{LIST, ROUTED, on_the_map, state_565, with};
use super::together::{ADDED, CALL, NEW, ROUTED as IN_DIFF, with_another_package, with_tests};
use super::window::{SHOWN, Window};

const BACK: &str = "What was touched";
const ROW: &str = "function claims_for_routed";
const OTHER: &str = "function claims_for_call";
const PACKAGE: &str = "package counterpoint, changed";

fn button(name: &str) -> String {
    format!("Open the map of {name}")
}

fn opened_with(making: &Making) -> Window {
    let mut window = with(&making.state());
    window.serve_diff_of(making);
    window.panes_asked();
    window
}

fn opened() -> Window {
    opened_with(&pull_request_565())
}

/// Whether a map is there, and then not the list.
fn is_map(window: &Window) -> bool {
    let [list, map] = [(Role::Tree, LIST), (Role::ListBox, "Map")];
    let [list, map] = [list, map].map(|(role, name)| window.has(role, name));
    assert_ne!(list, map);
    map
}

/// The row that is selected starts so, and all of it is in view.
fn assert_back_at(window: &Window, row: &str) {
    assert!(!is_map(window));
    assert_eq!(window.focused().as_deref(), Some(LIST));
    let selected = window.touched_selected();
    assert!(
        selected.as_ref().is_some_and(|it| it.starts_with(row)),
        "{selected:?}, not {row}"
    );
    let list = window.part(Role::Tree, LIST);
    assert!(list.contains_rect(window.part(Role::TreeItem, &selected.unwrap())));
}

#[test]
fn each_way_there_and_each_way_back_leaves_the_diff_where_it_is() {
    type Go = fn(&mut Window);
    // What has the focus before, and the press.
    let there: [(&str, Go, Go); 7] = [
        ("the list", |_| {}, |window| window.open_map(ROUTED)),
        (
            "the diff",
            |_| {},
            |window| {
                // At its upper end, where the row of the change is.
                window.press_map_button(ROUTED);
            },
        ),
        ("M in the list", |_| {}, |window| window.press(Key::M)),
        (
            "the button in the list",
            |window| {
                window.press(Key::Tab);
                assert_eq!(window.focused(), Some(button(ROUTED)));
            },
            |window| window.press(Key::Enter),
        ),
        (
            "M on the arrow",
            |window| window.focus(&format!("{IN_DIFF}{SHOWN}")),
            |window| window.press(Key::M),
        ),
        (
            "the button in the diff",
            |window| {
                window.focus(&format!("{IN_DIFF}{SHOWN}"));
                window.press(Key::Tab);
                assert_eq!(window.focused(), Some(button(ROUTED)));
            },
            |window| window.press(Key::Space),
        ),
        (
            "M on the button in the diff",
            |window| {
                window.focus(&format!("{IN_DIFF}{SHOWN}"));
                window.press(Key::Tab);
            },
            |window| window.press(Key::M),
        ),
    ];
    let back: [Go; 3] = [
        |window| window.press(Key::Escape),
        |window| window.click(BACK),
        |window| {
            // Tab would take the diff along on its way there.
            window.focus(BACK);
            window.press(Key::Enter);
        },
    ];
    for (name, prepare, go) in there {
        for back in back {
            let mut window = opened();
            window.resize([1440.0, 500.0]);
            window.press_touched(ROW);
            prepare(&mut window);
            let before = (window.rows_at_the_top(12), window.marked());
            go(&mut window);
            assert!(is_map(&window), "{name}");
            assert_eq!(window.here(), ROUTED, "{name}");
            assert_eq!(window.on_map(), None);
            assert_eq!(window.focused().as_deref(), Some("Map"), "{name}");
            let now = (window.rows_at_the_top(12), window.marked());
            assert_eq!(now, before, "{name}");
            back(&mut window);
            assert_back_at(&window, ROW);
            let now = (window.rows_at_the_top(12), window.marked());
            assert_eq!(now, before, "{name}");
            assert_eq!(window.panes_asked(), [], "{name}");
        }
    }
}

#[test]
fn only_changes_of_functions_have_the_button() {
    // Lines outside every Function, two Files without Functions, and two changes of Functions.
    let mut window = opened_with(&with_tests());
    let its = |window: &Window| {
        let mut names = window.buttons();
        names.retain(|name| name.starts_with("Open the map of "));
        names.sort();
        names
    };
    let two = ["claims_for_call", ROUTED].map(button);
    let twice = |names: [String; 2]| names.into_iter().flat_map(|it| [it.clone(), it]);
    assert_eq!(its(&window), twice(two).collect::<Vec<_>>());
    window.answer(|shell, _| {
        let to = Command::MoveMarker(step(2));
        shell.update(after(&with_tests().state(), to));
    });
    window.serve_diff_of(&with_tests());
    // Functions of tests have no row in the list.
    let its = its(&window);
    let new = button(ADDED);
    assert_eq!(its.iter().filter(|it| **it == new).count(), 1, "{its:?}");
}

/// Presses here, and lets go there.
fn drag(window: &mut Window, from: Pos2, to: Pos2) {
    window.wait();
    for (at, pressed) in [(from, true), (to, false)] {
        window.frame([
            Event::PointerMoved(at),
            Event::PointerButton {
                pos: at,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            },
        ]);
    }
    window.wait();
}

#[test]
fn elsewhere_on_the_row_a_click_folds_and_a_press_counts_where_it_began() {
    let mut window = opened();
    let [in_list, in_diff] = window.map_buttons(ROUTED)[..] else {
        panic!("one in each")
    };
    let others = window.map_buttons("claims_for_call");
    // On the lines of the change, right of its button.
    window.press_at(in_diff.right_center() + vec2(20.0, 0.0));
    assert!(!window.is_open(IN_DIFF) && !is_map(&window));
    window.press_at(in_diff.right_center() + vec2(20.0, 0.0));
    assert!(window.is_open(IN_DIFF));
    for (from, to) in [
        (in_diff, others[1]),
        (others[1], in_diff),
        (in_list, others[0]),
        (in_list, in_diff),
    ] {
        drag(&mut window, from.center(), to.center());
        assert!(!is_map(&window), "{from} to {to}");
        assert!(window.is_open(IN_DIFF) && window.is_open(CALL));
    }
    // From the row onto its button, and the other way round.
    let beside = in_diff.right_center() + vec2(20.0, 0.0);
    drag(&mut window, beside, in_diff.center());
    drag(&mut window, in_diff.center(), beside);
    assert!(!is_map(&window));
    assert_eq!(window.asked(), []);
}

/// It opens with Before, as there is nothing of it to see in After.
#[test]
fn one_that_only_the_base_has_opens_with_before() {
    let rows = ["-fn goes() {", "-    old", "-}", "+use stays;"];
    let making = Making::of(vec![
        Made::new("src/a.rs", 20, &[(5, &rows)]).function("goes", "fn goes() {"),
    ]);
    for is_in_diff in [false, true] {
        let mut window = opened_with(&making);
        if is_in_diff {
            window.open_map_in_diff("goes");
        } else {
            window.open_map("goes");
        }
        assert_eq!(window.here(), "goes");
        assert_eq!(window.toggled("Before"), Some(Toggled::True));
        window.press(Key::Escape);
        assert_back_at(&window, "function goes, removed");
    }
}

/// What is closed around the row opens, and nothing else changes (D-199).
#[test]
fn what_was_open_in_the_list_still_is_and_the_way_to_the_row_opens() {
    let mut window = opened_with(&with_tests());
    window.press_touched("Tests, in step 2");
    window.press_touched("package counterpoint-wasm");
    let before = window.touched_rows();
    window.open_map(ROUTED);
    window.press(Key::Escape);
    assert_eq!(window.touched_rows(), before);
    window.press_touched(PACKAGE);
    let closed = window.touched_rows();
    assert!(!closed.iter().any(|row| row.starts_with(ROW)));
    window.open_map_in_diff(ROUTED);
    window.press(Key::Escape);
    assert_back_at(&window, ROW);
    assert_eq!(window.touched_rows(), before);
}

/// A Function of a File of tests has no row.
#[test]
fn without_a_row_the_nearest_one_is_selected() {
    let making = with_tests();
    let state = after(&making.state(), Command::MoveMarker(step(2)));
    let mut window = with(&state);
    window.serve_diff_of(&making);
    window.press_map_button(ADDED);
    assert_eq!(window.here(), ADDED);
    window.press(Key::Escape);
    assert_back_at(&window, "file tests/calls_behaviour.rs");
}

#[test]
fn escape_goes_out_one_floor_and_a_held_one_stops_at_the_function() {
    let into = |window: &mut Window| {
        window.go_into("!next.ok");
        assert!(window.here().contains("!next.ok"), "{}", window.here());
    };
    let (mut window, _) = there();
    into(&mut window);
    window.press(Key::Escape);
    assert!(is_map(&window));
    assert_eq!(window.here(), ROUTED);
    window.press(Key::Escape);
    assert_back_at(&window, ROW);

    // Held from inside a step it stops on the floor, and held on the floor it goes to the list and
    // no further.
    let (mut window, _) = there();
    into(&mut window);
    window.hold(Key::Escape, 9);
    assert!(is_map(&window));
    assert_eq!(window.here(), ROUTED);
    window.hold(Key::Escape, 9);
    assert_back_at(&window, ROW);
    // Another press is one like any in the list, which gives the focus away.
    window.wait();
    window.press(Key::Escape);
    assert_ne!(window.focused().as_deref(), Some(LIST));
}

/// Or it would stand there until you move the pointer.
#[test]
fn what_comes_is_drawn_without_another_press() {
    let mut window = opened();
    window.press_touched(ROW);
    window.wait();
    for is_there in [true, false] {
        let key = [Key::Escape, Key::M][usize::from(is_there)];
        window.press_without_waiting(key);
        assert!(window.is_drawn_again());
        window.wait();
        assert_eq!(is_map(&window), is_there);
    }
}

/// What the diff is led to meanwhile opens nothing in the list.
#[test]
fn what_is_closed_in_the_list_stays_so_while_the_map_is_there() {
    let making = with_another_package();
    let mut window = opened_with(&making);
    let to = Command::MoveMarker(step(2));
    window.answer(|shell, _| shell.update(after(&making.state(), to)));
    window.serve_diff_of(&making);
    window.press_touched("package counterpoint-wasm");
    window.press_touched("package counterpoint,");
    window.press_touched("Code, in step 1");
    window.press_touched("file src/calls.rs");
    window.press(Key::ArrowRight);
    let rows = window.touched_rows();
    window.open_map(ROUTED);
    for _ in 0..2 {
        window.click("Next change");
        assert!(
            window.marked()[0].contains("counterpoint-wasm") || window.marked()[0].contains(NEW)
        );
    }
    window.click(BACK);
    assert_eq!(window.touched_rows(), rows);
    let marked = window.touched_marked().unwrap();
    assert!(marked.starts_with("package counterpoint-wasm"), "{marked}");
}

#[test]
fn next_change_and_another_step_leave_the_map_and_the_list_has_both_later() {
    let making = with_tests();
    let mut window = opened_with(&making);
    window.open_map(ROUTED);
    let map = window.written_on_map();
    window.click("Next change");
    assert_eq!(window.marked(), [CALL]);
    assert_eq!(window.written_on_map(), map);
    window.press_at(window.button(BACK).rect().center());
    assert_back_at(&window, ROW);
    assert!(window.touched_marked().unwrap().starts_with(OTHER));

    window.open_map(ROUTED);
    let to = Command::MoveMarker(step(2));
    window.answer(|shell, _| shell.update(after(&making.state(), to)));
    window.serve_diff_of(&making);
    assert_eq!(
        (window.here().as_str(), window.written_on_map()),
        (ROUTED, map)
    );
    window.click("Next change");
    window.click(BACK);
    assert_back_at(&window, ROW);
    let marked = window.touched_marked().unwrap();
    assert!(
        marked.starts_with("file tests/calls_behaviour.rs"),
        "{marked}"
    );
}

/// The button of the diff puts its own Function there, and the diff stays at the same line, also if
/// only a part of the button is in view.
#[test]
fn another_one_from_the_diff_takes_its_place() {
    let making = pull_request_565();
    let mut window = on_the_map(&making.state());
    window.serve_diff_of(&making);
    window.open_map_in_diff("claims_for_call");
    assert_eq!(window.here(), "claims_for_call");
    window.press(Key::Escape);
    assert_back_at(&window, OTHER);

    window.resize([1440.0, 420.0]);
    window.open_map(ROUTED);
    let diff = window.part(Role::Group, "Diff of Step 1 of 3");
    let mut cut = 0;
    for _ in 0..20 {
        window.frame([
            Event::PointerMoved(diff.center()),
            Event::MouseWheel {
                unit: MouseWheelUnit::Point,
                delta: vec2(0.0, -3.0),
                phase: TouchPhase::Move,
                source: MouseWheelSource::Unknown,
                modifiers: Modifiers::NONE,
            },
        ]);
        window.wait();
        let (at, top) = (
            window.map_buttons("claims_for_call")[0],
            window.top_of_the_diff(),
        );
        if !(at.min.y < top && at.max.y > top + 2.0) {
            continue;
        }
        let before = window.rows_at_the_top(8);
        window.press_at(pos2(at.center().x, (top + at.max.y) / 2.0));
        assert_eq!(window.here(), "claims_for_call");
        assert_eq!(window.rows_at_the_top(8), before);
        window.press_map_button(ROUTED);
        assert_eq!(window.here(), ROUTED);
        assert_eq!(window.rows_at_the_top(8), before);
        cut += 1;
    }
    assert!(cut > 2, "{cut}");
}

/// A held `M` opens one, and does nothing on the map or back in the list.
#[test]
fn m_counts_once_and_only_on_a_function() {
    let mut window = opened();
    window.tab_to(LIST);
    for row in ["package counterpoint, changed", "file src/calls.rs"] {
        while !window
            .touched_selected()
            .is_some_and(|it| it.starts_with(row))
        {
            window.press(Key::ArrowDown);
        }
        window.press(Key::M);
        assert!(!is_map(&window), "{row}");
    }
    window.press_touched(ROW);
    window.press_with(Modifiers::COMMAND, Key::M);
    assert!(!is_map(&window));
    for focus in ["Steps", "Next change", "Diff of Step 1 of 3"] {
        window.tab_to(focus);
        window.press(Key::M);
        assert!(!is_map(&window), "{focus}");
    }
    window.tab_to(LIST);
    window.asked();
    window.hold(Key::M, 9);
    assert!(is_map(&window));
    assert_eq!(window.asked().len(), 1);
    window.press(Key::M);
    assert!(is_map(&window));
}

#[test]
fn tab_reaches_the_button_after_the_arrow_and_after_the_list() {
    let mut window = opened();
    let after = |window: &mut Window, name: &str| {
        window.focus(name);
        window.press(Key::Tab);
        window.focused().unwrap()
    };
    assert_eq!(after(&mut window, CALL), button("claims_for_call"));
    window.press(Key::Tab);
    assert_eq!(window.focused().as_deref(), Some(IN_DIFF));
    window.press(Key::Tab);
    assert_eq!(window.focused(), Some(button(ROUTED)));
    // Only that of the selected row in the list.
    window.tab_to(LIST);
    window.press(Key::Tab);
    assert_eq!(window.focused().as_deref(), Some("Diff of Step 1 of 3"));
    window.press_touched(OTHER);
    window.press(Key::Tab);
    assert_eq!(window.focused(), Some(button("claims_for_call")));
    window.press(Key::Tab);
    assert_eq!(window.focused().as_deref(), Some("Diff of Step 1 of 3"));
}

/// The words of the buttons go by how wide the list and the diff are.
#[test]
fn in_a_narrow_list_or_diff_the_button_is_short() {
    let mut window = opened();
    let mut seen = [[0; 2]; 2];
    for width in (820_u16..=1440).step_by(20) {
        window.resize([f32::from(width), 700.0]);
        let panes = [
            (window.part(Role::Tree, LIST), 480.0),
            (window.part(Role::Group, "Diff of Step 1 of 3"), 400.0),
        ];
        for (at, (pane, least)) in panes.into_iter().enumerate() {
            let place = window.map_buttons("claims_for_call")[at];
            let is_in_it = pane.min.x <= place.min.x && place.max.x <= pane.max.x;
            assert!(is_in_it, "{width}: {place}");
            let mut drawn = window.drawn().into_iter();
            let words = drawn
                .find(|(_, its, _)| place.contains(its.center()))
                .unwrap()
                .0;
            let is_short = pane.width() < least;
            let expected = ["Open its map", "Map"][usize::from(is_short)];
            assert_eq!(words, expected, "{width}, {}", pane.width());
            seen[at][usize::from(is_short)] += 1;
        }
    }
    assert!(seen.concat().iter().all(|count| *count > 0), "{seen:?}");
}

/// Nothing leads to what is around it (D-189).
#[test]
fn nothing_leads_from_the_map_to_what_is_around_the_function() {
    let mut window = on_the_map(&state_565());
    let near = window.written_on_map();
    window.press(Key::Plus);
    assert_ne!(window.written_on_map(), near);
    for key in [Key::Minus, Key::Num0] {
        for _ in 0..12 {
            window.press(key);
            assert_eq!(window.here(), ROUTED);
        }
        assert_eq!(window.written_on_map(), near, "{key:?}");
    }
    let buttons = window.buttons();
    for name in ["polyphony", "Counterpoint", "calls.rs", CALLS, "Map"] {
        assert!(!buttons.iter().any(|it| it == name), "{name}: {buttons:?}");
    }
    assert!(!window.draws("calls.rs"));
}
