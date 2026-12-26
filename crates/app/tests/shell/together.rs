//! The map and the diff lead to each other, in the window with #565.

use egui::Key;
use egui::accesskit::Role;

use super::answers::{CALLS, Made, Making, pull_request_565};
use super::changes::wanted;
use super::open::{state_565, with, with_map};
use super::scenes;
use super::window::{PaneAsk, Window};

/// The two changes of Step 1, each with its first changed line.
const CALL: &str = "claims_for_call, doc comment changed, +7 −6";
const CALL_LINE: &str = "/// They carry every Scope of the token that belongs to the";
const ROUTED: &str = "claims_for_routed, body changed, +3 −8";
const ROUTED_LINE: &str = "/// Crate-private, so no caller can pass a spec routing";

/// Two of the Functions of its tests in Step 2, one added and one whose body changed.
const TESTS: &str = "crates/counterpoint/tests/calls_behaviour.rs";
const ADDED: &str = "given_a_token_with_a_read_and_a_write_scope_when_claims_are_built_for_a_read_tool_then_a_write_tool_refuses_them";
const EDITED: &str =
    "given_bound_motifs_when_routing_and_issuing_claims_then_counterpoints_call_rules_apply";

/// #565 with these two in it, so that Step 2 has changes with a Block of their own.
fn with_tests() -> Making {
    let mut making = pull_request_565();
    let first = [ADDED, EDITED].map(|name| format!("fn {name}() {{"));
    let rows = first
        .each_ref()
        .map(|first| [format!("+{first}"), format!(" {first}")]);
    let added = [&rows[0][0], "+    one", "+}"];
    let edited = [&rows[1][1], "-    old", "+    new", " }"];
    let file = Made::new(TESTS, 90, &[(20, &added), (60, &edited)]);
    let file = file.function(ADDED, &first[0]).function(EDITED, &first[1]);
    let mut files = making.files.iter_mut();
    *files.find(|file| file.path == TESTS).unwrap() = file;
    making
}

/// #565 with its diff, in a window so low that every line can come to the top, and the focus on
/// the map.
fn low() -> Window {
    let mut window = with(&state_565());
    window.resize([1440.0, 420.0]);
    window.serve_diff();
    window.tab_to("Map");
    window.panes_asked();
    window
}

fn assert_at(window: &Window, name: &str, line: &str) {
    assert_eq!(window.marked(), [name]);
    let top = window.at_the_top();
    assert!(!top.is_empty() && line.starts_with(top.trim_end()), "{top}");
}

mod from_the_map {
    use super::*;

    #[test]
    fn an_arrow_or_a_page_key_brings_the_lines_of_the_block_it_goes_to() {
        let mut window = low();
        // The first File of the Step is selected from the start.
        assert_at(&window, CALLS, CALLS);
        window.press(Key::PageDown);
        assert_at(&window, CALL, CALL_LINE);
        window.press(Key::ArrowRight);
        assert_at(&window, ROUTED, ROUTED_LINE);
        window.press(Key::PageUp);
        assert_at(&window, CALLS, CALLS);
        assert_eq!(window.focused().as_deref(), Some("Map"));
        assert!(window.is_ticked(CALL) && window.is_ticked(ROUTED));
        assert_eq!(window.panes_asked(), []);
    }

    #[test]
    fn several_keys_in_one_frame_lead_to_the_last_block() {
        let mut window = low();
        // The second goes nowhere.
        window.press_at_once(&[Key::PageDown, Key::PageDown]);
        assert_at(&window, CALL, CALL_LINE);
        window.press(Key::PageUp);
        window.press_at_once(&[Key::PageDown, Key::ArrowRight]);
        assert_at(&window, ROUTED, ROUTED_LINE);
        // Hidden in the frame in which it is selected, it brings its own row.
        window.press_at_once(&[Key::ArrowLeft, Key::Space]);
        window.serve_diff();
        assert_at(&window, CALL, "claims_for_call");
        assert!(!window.is_ticked(CALL));
    }

    #[test]
    fn a_click_on_a_function_brings_its_lines_and_a_second_one_brings_them_back() {
        let mut window = low();
        let at = window.click_on_map("claims_for_routed");
        assert_at(&window, ROUTED, ROUTED_LINE);
        scroll_away(&mut window);
        window.click_at(at);
        assert_at(&window, ROUTED, ROUTED_LINE);
        assert_eq!(window.focused().as_deref(), Some("Map"));
    }

    fn scroll_away(window: &mut Window) {
        window.tab_to("Diff of Step 1 of 3");
        for _ in 0..10 {
            window.press(Key::PageUp);
        }
        assert_eq!(window.at_the_top(), CALLS);
        window.tab_to("Map");
    }

    #[test]
    fn return_brings_the_lines_of_the_selected_function_or_file_back() {
        let mut window = low();
        window.press(Key::PageDown);
        scroll_away(&mut window);
        window.press(Key::Enter);
        assert_at(&window, CALL, CALL_LINE);
        assert_eq!(window.focused().as_deref(), Some("Map"));
        window.press(Key::PageUp);
        window.tab_to("Diff of Step 1 of 3");
        window.press(Key::PageDown);
        assert_ne!(window.at_the_top(), CALLS);
        window.tab_to("Map");
        window.press(Key::Enter);
        assert_at(&window, CALLS, CALLS);
        assert_eq!(window.panes_asked(), []);
    }

    #[test]
    fn a_package_a_block_of_another_step_or_a_key_that_goes_nowhere_leaves_the_diff() {
        let mut window = low();
        window.press(Key::PageDown);
        window.press(Key::PageUp);
        window.press(Key::PageDown);
        let line = window.at_the_top();
        // A test of another Step, and a Package with Return on it.
        window.press(Key::ArrowDown);
        assert!(window.on_map().unwrap().ends_with(", test"));
        assert_eq!(
            (window.at_the_top(), window.marked()),
            (line.clone(), vec![])
        );
        window.press(Key::PageUp);
        window.press(Key::PageUp);
        let package = window.on_map().unwrap();
        assert!(
            !package.contains('/') && !package.contains("body"),
            "{package}"
        );
        let line = window.at_the_top();
        window.press(Key::Enter);
        assert_eq!((window.at_the_top(), window.marked()), (line, vec![]));

        let mut window = low();
        window.press(Key::PageDown);
        window.tab_to("Diff of Step 1 of 3");
        window.press(Key::PageDown);
        // Tab brings the checkboxes into view on its way.
        window.tab_to("Map");
        let line = window.at_the_top();
        assert!(!CALL_LINE.starts_with(&line), "{line}");
        // The first of its row, and there is no Plate below.
        window.press(Key::ArrowLeft);
        window.press(Key::PageDown);
        assert_eq!(window.at_the_top(), line);
        assert_eq!(window.marked(), [CALL]);
    }

    #[test]
    fn return_on_a_function_of_another_step_does_nothing() {
        let state = with_map(with_tests().state(), scenes::pull_request_565());
        let mut window = with(&state);
        window.click_on_map(EDITED);
        window.panes_asked();
        window.press(Key::Enter);
        assert_eq!(window.panes_asked(), []);
    }

    #[test]
    fn both_panes_agree_in_the_frame_of_the_press() {
        let mut window = low();
        window.press(Key::PageDown);
        let at = window.click_on_map("claims_for_call");
        window.click_at(at);
        assert!(window.on_map().unwrap().starts_with("claims_for_call"));
        assert_at(&window, CALL, CALL_LINE);
    }

    #[test]
    fn with_no_block_of_the_step_on_the_map_no_row_is_marked() {
        let making = pull_request_565();
        let mut window = with(&with_map(making.state(), scenes::empty_sheets(&[])));
        window.serve_diff();
        assert_eq!(window.on_map(), None);
        assert_eq!(window.marked(), Vec::<String>::new());
    }

    #[test]
    fn a_step_with_one_change_has_the_mark_at_its_name() {
        let rows = [" fn claims_for_call() {", "-    old", "+    new", " }"];
        let calls = Made::new(CALLS, 20, &[(5, &rows)]);
        let calls = calls.function("claims_for_call", "fn claims_for_call() {");
        let making = Making::of(vec![calls]);
        let state = with_map(making.state(), scenes::pull_request_565());
        let mut window = with(&state);
        assert_eq!(window.panes_asked(), [PaneAsk::Diff(state.id().clone(), 1)]);
        let ask = wanted(state.id(), 1);
        window.answer(|shell, _| shell.read(&ask, Ok(making.diff(1))));
        window.tab_to("Map");
        window.press(Key::PageDown);
        assert_eq!(window.marked(), ["claims_for_call, body changed, +1 −1"]);
        assert!(window.part(Role::ListBox, "Map").width() > 0.0);
    }
}
