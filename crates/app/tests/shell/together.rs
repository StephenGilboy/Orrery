//! The map and the diff lead to each other, in the window with #565 (D-158).

use egui::accesskit::Role;
use egui::{Event, Key};
use service::api::commands::CommandError;
use service::api::queries::ReadError;
use service::api::{Command, PullRequestState};

use super::answers::{CALLS, CALLS_TOLD, Made, Making, pull_request_565};
use super::changes::{after, step, wanted};
use super::open::{on_the_map, state_565};
use super::opening::ROW_128;
use super::window::{Ask, PaneAsk, SHOWN, Window, commits};

/// The two changes of Step 1, each with its first changed line, and their File.
pub const CALL: &str = "function claims_for_call, only the comment above it changed, +7 −6";
const CALL_LINE: &str = "/// They carry every Scope of the token that belongs to the";
pub const ROUTED: &str = "function claims_for_routed, its code changed, +3 −8";
pub const ROUTED_LINE: &str = "/// Crate-private, so no caller can pass a spec routing";
const FILE: &str = "file crates/counterpoint/src/calls.rs, +10 −14";

/// Two of the Functions of its tests in Step 2, one added and one whose body changed.
pub const TESTS: &str = "crates/counterpoint/tests/calls_behaviour.rs";
pub const ADDED: &str = "given_a_token_with_a_read_and_a_write_scope_when_claims_are_built_for_a_read_tool_then_a_write_tool_refuses_them";
pub const EDITED: &str =
    "given_bound_motifs_when_routing_and_issuing_claims_then_counterpoints_call_rules_apply";

/// The one group with code and tests, and the other one.
const LIBRARY: &str = "library Counterpoint";
const ROOT: &str = "root";
const IN_THE_SYSTEM: &str = "You are in polyphony";

const NOTHING: [&str; 0] = [];

/// #565 with these two in it, so that Step 2 has changed Functions, and with lines outside any
/// Function after them.
pub fn with_tests() -> Making {
    let mut making = pull_request_565();
    let first = [ADDED, EDITED].map(|name| format!("fn {name}() {{"));
    let rows = first
        .each_ref()
        .map(|first| [format!("+{first}"), format!(" {first}")]);
    let added = [&rows[0][0], "+    one", "+}"];
    let edited = [&rows[1][1], "-    old", "+    new", " }"];
    let file = Made::new(
        TESTS,
        90,
        &[(20, &added), (60, &edited), (80, &["+// outside"; 30])],
    );
    let file = file.function(ADDED, &first[0]).function(EDITED, &first[1]);
    let mut files = making.files.iter_mut();
    *files.find(|file| file.path == TESTS).unwrap() = file;
    making
}

/// #565 with a Function in the File of code that didn't change, before the two that did.
fn with_one_that_stays() -> Making {
    let mut making = pull_request_565();
    let calls = &mut making.files[0];
    let rows = [" fn stays() {", " ", " }"];
    for (at, row) in rows.into_iter().enumerate() {
        calls.rows[at + 10] = row.to_owned();
    }
    *calls = calls.clone().function("stays", "fn stays() {");
    making
}

/// The window with this and the diff of its Step, so low that every line can come to the top.
fn low_with(making: &Making) -> Window {
    let mut window = on_the_map(&making.state());
    window.resize([1440.0, 420.0]);
    window.serve_diff_of(making);
    window
}

fn low() -> Window {
    low_with(&pull_request_565())
}

/// The same in the File of code.
fn in_the_file(making: &Making) -> Window {
    let mut window = low_with(making);
    window.go_into(LIBRARY);
    window.go_into("calls.rs");
    window
}

/// The diff has the mark at this row, and this line at the top.
fn assert_at(window: &Window, name: &str, line: &str) {
    assert_eq!(window.marked(), [name]);
    let top = window.at_the_top();
    assert!(!top.is_empty() && line.starts_with(top.trim_end()), "{top}");
}

/// Goes to the end of the diff with a key, which leaves the map.
fn scroll_away(window: &mut Window) -> String {
    window.tab_to("Diff of Step 1 of 3");
    for _ in 0..3 {
        window.press(Key::PageDown);
    }
    window.at_the_top()
}

/// Whether each of the two changes is open in the diff.
fn open(window: &Window) -> [bool; 2] {
    [CALL, ROUTED].map(|name| window.is_open(name))
}

mod going_in {
    use super::*;

    #[test]
    fn a_click_into_a_file_or_a_changed_function_brings_its_lines() {
        let mut window = low();
        window.panes_asked();
        let away = scroll_away(&mut window);
        assert_ne!(away, CALLS);
        window.go_into(LIBRARY);
        assert_eq!(window.here(), "Counterpoint");
        assert_eq!((window.at_the_top(), window.marked()), (away, vec![]));
        window.go_into("calls.rs");
        assert_at(&window, CALLS_TOLD, CALLS);
        window.go_into("claims_for_routed");
        assert_eq!(window.here(), "claims_for_routed");
        assert_at(&window, ROUTED, ROUTED_LINE);
        assert_eq!(window.focused().as_deref(), Some("Map"));
        assert_eq!(open(&window), [true, true]);
        // Nothing is asked for, and the Marker stays.
        assert_eq!(window.panes_asked(), []);
    }

    #[test]
    fn so_does_return_on_what_is_selected_and_a_press_of_a_reader() {
        for is_by_reader in [false, true] {
            let mut window = low();
            for (words, name, line) in [
                (LIBRARY, None, CALLS),
                ("calls.rs", Some(CALLS_TOLD), CALLS),
                ("claims_for_call", Some(CALL), CALL_LINE),
            ] {
                if is_by_reader {
                    window.press_thing(words);
                } else {
                    window.select(words);
                    window.press(Key::Enter);
                }
                assert_eq!(window.focused().as_deref(), Some("Map"));
                assert_eq!(window.marked(), Vec::from_iter(name));
                assert!(line.starts_with(window.at_the_top().trim_end()));
            }
        }
    }

    #[test]
    fn whole_file_changes_nothing_of_that() {
        let making = pull_request_565();
        let mut window = low();
        window.tab_to("Whole file");
        window.press(Key::Space);
        window.serve_diff_of(&making);
        window.go_into(LIBRARY);
        window.go_into("calls.rs");
        assert_at(&window, CALLS_TOLD, CALLS);
        window.go_into("claims_for_routed");
        assert_at(&window, ROUTED, ROUTED_LINE);
    }

    /// What isn't in the Step leaves the lines, and takes the mark away.
    #[test]
    fn a_group_an_unchanged_function_and_what_is_of_another_step_leave_the_lines() {
        let making = with_one_that_stays();
        let mut window = in_the_file(&making);
        window.go_into("claims_for_routed");
        window.press(Key::Escape);
        scroll_away(&mut window);
        let line = window.at_the_top();
        window.go_into("function stays");
        assert_eq!(window.here(), "stays");
        assert_eq!(
            (window.at_the_top(), window.marked()),
            (line.clone(), vec![])
        );
        assert_eq!(window.named(), None);

        window.click("Next change");
        window.click("Unfold all");
        window.click("Counterpoint");
        assert_eq!(window.marked(), NOTHING);
        window.click("Next change");
        window.click("Unfold all");
        let line = window.at_the_top();
        assert_ne!(window.marked(), NOTHING);
        window.click("Counterpoint");
        window.go_into("entry_points.rs");
        assert_eq!(window.here(), "entry_points.rs");
        assert_eq!((window.at_the_top(), window.marked()), (line, vec![]));
        assert_eq!(window.panes_asked(), []);
        assert!(window.tells("Step 1 of 3"));
    }

    #[test]
    fn while_the_diff_is_read_the_last_one_counts() {
        let making = pull_request_565();
        let mut window = on_the_map(&making.state());
        window.resize([1440.0, 420.0]);
        window.go_into(LIBRARY);
        window.go_into("calls.rs");
        window.go_into("claims_for_routed");
        assert!(window.tells("Reading the diff"));
        window.serve_diff_of(&making);
        assert_at(&window, ROUTED, ROUTED_LINE);
    }

    #[test]
    fn a_step_with_one_change_has_the_mark_at_its_name() {
        let rows = [" fn claims_for_call() {", "-    old", "+    new", " }"];
        let calls = Made::new(CALLS, 20, &[(5, &rows)]);
        let calls = calls.function("claims_for_call", "fn claims_for_call() {");
        let making = Making::of(vec![calls]);
        let mut window = on_the_map(&making.state());
        window.serve_diff_of(&making);
        for words in ["root", "calls.rs", "claims_for_call"] {
            window.go_into(words);
        }
        let name = "function claims_for_call, its code changed, +1 −1";
        assert_eq!(window.marked(), [name]);
    }

    #[test]
    fn arrows_a_drag_and_the_wheel_leave_the_diff_and_its_mark() {
        let mut window = in_the_file(&pull_request_565());
        window.go_into("claims_for_routed");
        window.press(Key::Escape);
        scroll_away(&mut window);
        window.tab_to("Map");
        let before = (window.at_the_top(), window.marked());
        assert_eq!(before.1, [CALLS_TOLD]);
        window.press(Key::ArrowLeft);
        assert!(window.on_map().unwrap().contains("claims_for_call"));
        assert_eq!((window.at_the_top(), window.marked()), before);
        window.press(Key::Plus);
        window.press(Key::B);
        assert_eq!((window.at_the_top(), window.marked()), before);
        let map = window.part(Role::ListBox, "Map");
        window.drag(map.center(), map.center() + egui::vec2(60.0, 10.0));
        window.frame([Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, 40.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::NONE,
        }]);
        window.wait();
        assert_eq!((window.at_the_top(), window.marked()), before);
    }
}

mod going_out {
    use super::*;

    #[test]
    fn it_brings_what_you_come_out_into_and_selects_what_you_leave() {
        let mut window = in_the_file(&pull_request_565());
        window.go_into("claims_for_routed");
        window.press(Key::Escape);
        assert_at(&window, CALLS_TOLD, CALLS);
        // The line and Return mean the Function that you left.
        let routed = "function claims_for_routed, its code changed, in this step";
        assert_eq!(window.on_map().as_deref(), Some(routed));
        assert_eq!(window.below().as_deref(), Some(routed));
        window.press(Key::Enter);
        assert_at(&window, ROUTED, ROUTED_LINE);
        window.press(Key::Escape);
        window.press(Key::Escape);
        assert_eq!(
            (window.here(), window.marked()),
            ("Counterpoint".into(), vec![])
        );
        assert_eq!(window.at_the_top(), CALLS);

        window.go_into("calls.rs");
        window.go_into("claims_for_routed");
        window.press(Key::Num0);
        assert_eq!(
            (window.here(), window.marked()),
            (IN_THE_SYSTEM.into(), vec![])
        );
        assert!(ROUTED_LINE.starts_with(window.at_the_top().trim_end()));
    }

    /// Every way out of `claims_for_routed` into its File, which is folded.
    #[test]
    fn a_folded_file_stays_folded_and_a_click_on_it_from_the_group_opens_it() {
        for way in ["Escape", "the way", "the floor"] {
            let mut window = in_the_file(&pull_request_565());
            window.go_into("claims_for_routed");
            window.focus(FILE);
            window.press(Key::Space);
            let is_open = |window: &Window| {
                let names = [FILE.to_owned(), format!("{FILE}{SHOWN}")];
                let name = names.iter().find(|name| window.buttons().contains(name));
                window.expanded(name.unwrap()).unwrap()
            };
            assert!(!is_open(&window));
            match way {
                "Escape" => {
                    window.tab_to("Map");
                    window.press(Key::Escape);
                }
                "the way" => window.click("calls.rs"),
                _ => click_around(&mut window),
            }
            assert_eq!(window.here(), "calls.rs", "{way}");
            assert_eq!(window.marked(), [CALLS_TOLD], "{way}");
            assert!(!is_open(&window), "{way}");
            // The last button is of what you are in.
            window.click("calls.rs");
            assert!(!is_open(&window), "{way}");
            window.press(Key::Escape);
            assert_eq!(window.here(), "Counterpoint");
            window.go_into("calls.rs");
            assert!(is_open(&window), "{way}");
            assert_at(&window, CALLS_TOLD, CALLS);
        }
    }

    /// Clicks at the left of the map, from the top down, until it is on the floor around this one.
    fn click_around(window: &mut Window) {
        let (map, here) = (window.part(Role::ListBox, "Map"), window.here());
        for y in (map.min.y as u32..map.max.y as u32).step_by(10) {
            window.click_at(egui::pos2(map.min.x + 4.0, y as f32));
            window.wait();
            if window.here() != here {
                return;
            }
        }
        panic!("no floor is around {here}");
    }
}

mod folded {
    use super::*;

    /// In the File, with all of its changes folded.
    fn all_folded() -> Window {
        let mut window = in_the_file(&pull_request_565());
        window.click("Fold all");
        window.panes_asked();
        assert_eq!(open(&window), [false, false]);
        window
    }

    #[test]
    fn a_click_return_and_a_reader_open_the_function_they_go_into() {
        for way in ["click", "Return", "reader"] {
            let mut window = all_folded();
            match way {
                "click" => {
                    window.go_into("claims_for_routed");
                }
                "Return" => {
                    window.select("claims_for_routed");
                    assert_eq!(open(&window), [false, false], "an arrow opens nothing");
                    window.press(Key::Enter);
                }
                _ => window.press_thing("claims_for_routed"),
            }
            assert_eq!(open(&window), [false, true], "{way}");
            assert_at(&window, ROUTED, ROUTED_LINE);
            assert!(window.tells("2 changes, 1 folded"));
            assert_eq!(window.panes_asked(), []);
        }
    }

    #[test]
    fn and_the_file_they_go_into_with_its_changes_as_they_were() {
        for way in ["click", "Return", "reader"] {
            let mut window = all_folded();
            window.go_into("claims_for_call");
            window.press(Key::Escape);
            window.press(Key::Escape);
            assert_eq!(open(&window), [true, false]);
            window.focus(FILE);
            window.press(Key::Space);
            assert_eq!(window.expanded(FILE), Some(false));
            match way {
                "click" => {
                    window.go_into("calls.rs");
                }
                "Return" => {
                    window.select("calls.rs");
                    assert_eq!(window.expanded(FILE), Some(false));
                    window.press(Key::Enter);
                }
                _ => window.press_thing("calls.rs"),
            }
            assert_eq!(window.expanded(&format!("{FILE}{SHOWN}")), Some(true));
            assert_eq!(open(&window), [true, false], "{way}");
            assert_at(&window, CALLS_TOLD, CALLS);
        }
    }

    #[test]
    fn what_is_of_another_step_and_a_group_open_nothing() {
        let mut window = all_folded();
        window.click("Counterpoint");
        for words in ["entry_points.rs", "calls_behaviour.rs"] {
            window.go_into(words);
            assert_eq!(open(&window), [false, false], "{words}");
            window.press(Key::Escape);
        }
        window.press(Key::Escape);
        window.go_into(LIBRARY);
        assert_eq!(open(&window), [false, false]);
        assert_eq!(window.panes_asked(), []);
    }

    /// What is folded there is a change of the Step that the Marker is on.
    #[test]
    fn on_a_later_step_its_changes_are_folded_on_the_map() {
        let mut window = on_the_map(&after(&with_tests().state(), Command::MoveMarker(step(2))));
        to_another_step::serve(&mut window, &with_tests());
        window.go_into(LIBRARY);
        window.go_into(TESTS);
        let of_step = |window: &Window| {
            let things = window.things().into_iter();
            things
                .filter(|it| it.contains(", in this step"))
                .collect::<Vec<_>>()
        };
        let open = of_step(&window);
        assert!(!open.is_empty() && open.iter().all(|it| !it.contains("folded")));
        let folded = |words: &String| format!("{words}, folded");
        window.click("Fold all");
        assert_eq!(
            of_step(&window),
            open.iter().map(folded).collect::<Vec<_>>()
        );
        window.click("Unfold all");
        window.select(&open[0]);
        window.press(Key::Space);
        assert_eq!(of_step(&window)[0], folded(&open[0]));
        assert_eq!(of_step(&window)[1..], open[1..]);
    }
}

/// While the map is on its way, which it is in a window that shows motion.
mod on_the_way {
    use super::*;

    fn moving() -> Window {
        let mut window = Window::with(commits(30));
        window.moves_less(false);
        let asked = window.open_row(ROW_128);
        window.pull_request(asked, Ok(state_565()));
        window.serve_diff();
        window.click("Map");
        window
    }

    /// So many frames, in which it moves on.
    fn frames(window: &mut Window, count: usize) {
        for _ in 0..count {
            window.frame([]);
        }
    }

    #[test]
    fn the_line_names_where_it_goes() {
        let mut window = moving();
        let at = window.at_thing(LIBRARY);
        window.click_at(at);
        frames(&mut window, 3);
        assert_eq!(
            window.below().as_deref(),
            Some("library Counterpoint, changed, in this step")
        );
        window.wait();
        window.wait();
        assert_eq!(window.here(), "Counterpoint");
    }

    /// Escape and then the last part of the way, while the first one goes on: that is where it was
    /// going, so it opens nothing.
    #[test]
    fn going_to_where_it_goes_already_is_going_out() {
        let mut window = moving();
        for words in [LIBRARY, "calls.rs", "claims_for_call"] {
            window.go_into(words);
            window.wait();
            window.wait();
        }
        window.focus(FILE);
        window.press(Key::Space);
        window.tab_to("Map");
        window.frame(both_ways(Key::Escape));
        frames(&mut window, 2);
        // A second one goes out of the File.
        window.frame(both_ways(Key::Escape));
        for _ in 0..4 {
            window.wait();
        }
        assert_eq!(window.here(), "Counterpoint");
        assert_eq!(window.expanded(FILE), Some(false));
        // Into it, which opens it at once.
        window.go_into("calls.rs");
        let opened = format!("{FILE}{SHOWN}");
        assert_eq!(window.expanded(&opened), Some(true));
    }

    /// The key goes down and up.
    fn both_ways(key: Key) -> [Event; 2] {
        [true, false].map(|pressed| Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        })
    }

    /// Whether the map takes its time for this key.
    fn moves(window: &mut Window, key: Key) -> bool {
        window.frame(both_ways(key));
        window.frame([]);
        let before = window.written_on_map();
        frames(window, 2);
        let is_moving = window.written_on_map() != before;
        for _ in 0..3 {
            window.wait();
        }
        is_moving
    }

    #[test]
    fn less_motion_is_asked_for_again_when_the_window_gets_the_focus() {
        let mut window = moving();
        window.go_into(LIBRARY);
        for _ in 0..3 {
            window.wait();
        }
        let [out, back] = [Key::Escape, Key::Enter];
        assert!(moves(&mut window, out));
        window.moves_less(true);
        window.frame([Event::WindowFocused(false)]);
        assert!(moves(&mut window, back), "nobody has asked yet");
        window.frame([Event::WindowFocused(true)]);
        assert!(!moves(&mut window, out));
        // Also while something else is shown.
        window.moves_less(false);
        window.click("Diagnostics");
        window.frame([Event::WindowFocused(true)]);
        window.click("Close");
        window.tab_to("Map");
        assert!(moves(&mut window, back));
        // And when a Pull request opens.
        window.moves_less(true);
        window.click(super::super::opening::PICK);
        let asked = window.open_row(ROW_128);
        window.pull_request(asked, Ok(state_565()));
        window.click("Map");
        assert!(!moves(&mut window, Key::ArrowDown) && !moves(&mut window, Key::Enter));
        assert_ne!(window.here(), IN_THE_SYSTEM);
    }
}

/// `Go to step N` beside the words for a thing of another Step.
mod to_another_step {
    use super::*;

    /// A File further down in the diff of Step 2.
    const WASM: &str = "crates/counterpoint-wasm/tests/entry_points.rs";
    const GO: &str = "Go to step 2";
    const IN_THE_DIFF: [(&str, &str, &str); 2] = [
        (EDITED, "its code changed, +1 −1", "    old"),
        (ADDED, "new function, +3 −0", "fn given_a_token_with"),
    ];

    /// The words of a row of the diff, and the start of the line that it leads to.
    fn row_of(name: &str) -> (String, &str) {
        let found = IN_THE_DIFF.iter().find(|(its, _, _)| *its == name);
        match found {
            Some((name, words, line)) => (format!("function {name}, {words}"), line),
            None => (format!("file {name}"), name),
        }
    }

    /// The lines of this are at the top, and its row has the mark.
    fn assert_there(window: &Window, name: &str) {
        let (words, line) = row_of(name);
        assert_eq!(window.marked(), [words]);
        // A name as long as these is in the row below that of its `fn`.
        let top = window.rows_at_the_top(2).concat();
        assert!(top.starts_with(line), "{top}");
    }

    /// The diff is that of Step 2, from its start, and nothing in it is marked.
    fn assert_at_the_start(window: &Window, making: &Making) {
        assert_eq!(shown(window), 2);
        let first = &making.diff(2).files[0];
        assert_eq!(window.at_the_top(), first.path.as_str());
        assert_eq!(window.marked(), NOTHING);
    }

    fn move_to(number: u32) -> Command {
        Command::MoveMarker(step(number))
    }

    /// The number of the Step that the panes show.
    fn shown(window: &Window) -> usize {
        let is = |number: &usize| window.tells(&format!("Step {number} of 3"));
        (1..=3).find(is).unwrap()
    }

    /// #565 with the changes of its tests, in its first Step, with the diff of that. This is
    /// selected on the map.
    fn on(name: &str) -> (Making, PullRequestState, Window) {
        let making = with_tests();
        let state = making.state();
        let mut window = on_the_map(&state);
        window.serve_diff_of(&making);
        window.go_into(LIBRARY);
        if name.starts_with("given") {
            window.go_into(TESTS);
        }
        window.select(name);
        (making, state, window)
    }

    /// This is carried out. The answer comes before the state that it leads to, as from the
    /// service, or after it.
    fn arrive(window: &mut Window, state: &PullRequestState, to: u32, is_answered_first: bool) {
        let moved = after(state, move_to(to));
        let id = state.id();
        window.answer(|shell, _| {
            if is_answered_first {
                shell.answered(id, Ok(()));
            }
            shell.update(moved);
            if !is_answered_first {
                shell.answered(id, Ok(()));
            }
        });
    }

    /// The diff arrives, in a window so low that every line of it can come to the top.
    pub(super) fn serve(window: &mut Window, making: &Making) {
        window.resize([1440.0, 420.0]);
        window.serve_diff_of(making);
    }

    #[test]
    fn it_goes_there_and_to_the_lines_and_the_map_stays() {
        for name in [EDITED, ADDED, WASM] {
            for (key, is_answered_first) in [
                (None, true),
                (None, false),
                (Some(Key::Enter), true),
                (Some(Key::Space), false),
            ] {
                let (making, state, mut window) = on(name);
                window.panes_asked();
                let (here, at) = (window.here(), window.at_thing(name));
                let said = window.below().unwrap();
                assert!(said.ends_with(", in step 2"), "{said}");
                if let Some(key) = key {
                    window.press(Key::Tab);
                    assert_eq!(window.focused().as_deref(), Some(GO));
                    window.press(key);
                } else {
                    window.click(GO);
                }
                let walk = PaneAsk::Walk(state.id().clone(), move_to(2));
                assert_eq!(window.panes_asked(), [walk]);
                assert_eq!(window.focused().as_deref(), Some("Map"));
                assert_eq!(shown(&window), 1);
                arrive(&mut window, &state, 2, is_answered_first);
                assert!(!window.buttons().iter().any(|name| name == GO));
                let said = said.replace("in step 2", "in this step");
                assert_eq!(
                    (window.below(), window.on_map()),
                    (Some(said.clone()), Some(said))
                );
                assert_eq!((window.here(), window.at_thing(name)), (here, at));
                assert_eq!(window.focused().as_deref(), Some("Map"));
                serve(&mut window, &making);
                assert_there(&window, name);
                // The way to it is forgotten, so this one starts at the top.
                arrive(&mut window, &state, 1, true);
                window.serve_diff_of(&making);
                assert_eq!(
                    (window.at_the_top(), window.marked()),
                    (CALLS.to_owned(), vec![])
                );
                arrive(&mut window, &state, 2, true);
                window.serve_diff_of(&making);
                assert_at_the_start(&window, &making);
            }
        }
    }

    #[test]
    fn it_is_there_for_what_you_are_in_too_and_for_nothing_else() {
        let making = with_one_that_stays();
        let mut window = low_with(&making);
        window.resize([1440.0, 900.0]);
        let has_it = |window: &Window| {
            let buttons = window.buttons();
            let mut its = buttons.into_iter().filter(|name| name.starts_with("Go to"));
            its.next()
        };
        // The System, a group, and what is of this Step or of none.
        assert_eq!(has_it(&window), None);
        window.select(ROOT);
        assert_eq!(window.below().unwrap(), "root, changed, in step 3");
        assert_eq!(has_it(&window), None);
        window.go_into(LIBRARY);
        assert_eq!(has_it(&window), None);
        window.go_into("calls.rs");
        assert_eq!(has_it(&window), None);
        window.go_into("function stays");
        assert_eq!(window.below().unwrap(), "function stays");
        assert_eq!(has_it(&window), None);
        window.press(Key::Escape);
        window.go_into("claims_for_call");
        assert_eq!(has_it(&window), None);
        // In a File of Step 2, with nothing selected.
        window.press(Key::Escape);
        window.press(Key::Escape);
        window.go_into("entry_points.rs");
        assert_eq!(window.on_map(), None);
        assert_eq!(has_it(&window).as_deref(), Some(GO));
        window.press(Key::Num0);
        window.go_into(ROOT);
        window.go_into("GLOSSARY.md");
        assert_eq!(has_it(&window).as_deref(), Some("Go to step 3"));
    }

    #[test]
    fn after_a_refusal_a_later_move_there_starts_at_the_top() {
        let (making, state, mut window) = on(EDITED);
        window.click(GO);
        window.answer(|shell, _| shell.answered(state.id(), Err(CommandError::NotOpen)));
        assert!(window.tells(&CommandError::NotOpen.to_string()));
        assert_eq!((shown(&window), window.at_the_top()), (1, CALLS.to_owned()));
        // It can be tried again, which is another way there.
        window.panes_asked();
        window.answer(|shell, _| shell.update(after(&state, move_to(2))));
        serve(&mut window, &making);
        assert_at_the_start(&window, &making);
    }

    /// The diff still shows what it was led to before.
    #[test]
    fn the_mark_stays_until_the_marker_is_there() {
        let making = with_tests();
        let state = making.state();
        let mut window = low_with(&making);
        window.go_into(LIBRARY);
        window.go_into("calls.rs");
        window.press(Key::Escape);
        window.click("Next change");
        window.click("Unfold all");
        // By hand, which leads the diff nowhere.
        window.tab_to("Map");
        while window.here() != "Counterpoint" {
            window.press(Key::Minus);
        }
        window.select(WASM);
        let before = (window.marked(), window.at_the_top());
        assert_eq!(before.0, [CALL]);
        window.click(GO);
        assert_eq!((window.marked(), window.at_the_top()), before);
        window.answer(|shell, _| shell.answered(state.id(), Err(CommandError::NotOpen)));
        assert_eq!((window.marked(), window.at_the_top()), before);
    }

    #[test]
    fn dropped_behind_another_command_it_leads_nowhere() {
        let (making, state, mut window) = on(EDITED);
        window.tab_to("Steps");
        window.panes_asked();
        window.press(Key::ArrowRight);
        window.click(GO);
        assert_eq!(window.panes_asked().len(), 1);
        arrive(&mut window, &state, 2, true);
        serve(&mut window, &making);
        assert_at_the_start(&window, &making);
    }

    #[test]
    fn a_second_press_before_the_answer_is_dropped() {
        let (making, state, mut window) = on(EDITED);
        window.panes_asked();
        window.click(GO);
        window.click(GO);
        assert_eq!(window.panes_asked().len(), 1);
        arrive(&mut window, &state, 2, true);
        serve(&mut window, &making);
        assert_there(&window, EDITED);
    }

    #[test]
    fn if_the_marker_is_seen_on_a_third_step_first_the_diff_starts_at_its_top() {
        for is_carried_out_first in [false, true] {
            let (making, state, mut window) = on(EDITED);
            window.click(GO);
            if is_carried_out_first {
                window.answer(|shell, _| shell.answered(state.id(), Ok(())));
            }
            window.answer(|shell, _| shell.update(after(&state, move_to(3))));
            assert_eq!((shown(&window), window.marked()), (3, vec![]));
            assert!(
                window.on_map().unwrap().contains(EDITED),
                "it stays selected"
            );
            arrive(&mut window, &state, 2, true);
            serve(&mut window, &making);
            assert_at_the_start(&window, &making);
        }
    }

    #[test]
    fn what_the_narrator_says_meanwhile_leaves_it_and_a_move_that_ends_where_it_began_does_not() {
        for is_carried_out_first in [false, true] {
            let (making, state, mut window) = on(EDITED);
            window.click(GO);
            if is_carried_out_first {
                // Your move and the way back, between two frames.
                window.answer(|shell, _| shell.answered(state.id(), Ok(())));
            }
            window.click("Next change");
            let marked = window.marked();
            assert!(!marked.is_empty());
            let narration = Command::SetNarration {
                step: step(1),
                text: "Here it is.".to_owned(),
                annotations: vec![],
                by: "Claude".to_owned(),
            };
            window.answer(|shell, _| shell.update(after(&state, narration)));
            assert_eq!((shown(&window), window.marked()), (1, marked));
            arrive(&mut window, &state, 2, false);
            serve(&mut window, &making);
            if is_carried_out_first {
                assert_at_the_start(&window, &making);
            } else {
                assert_there(&window, EDITED);
            }
        }
    }

    /// The map gets the focus while Return is still down.
    #[test]
    fn return_that_stays_down_on_the_button_goes_into_nothing() {
        let (_, state, mut window) = on(EDITED);
        window.panes_asked();
        let here = window.here();
        window.press(Key::Tab);
        window.hold(Key::Enter, 9);
        let walk = PaneAsk::Walk(state.id().clone(), move_to(2));
        assert_eq!(window.panes_asked(), [walk]);
        assert_eq!(window.focused().as_deref(), Some("Map"));
        assert_eq!(window.here(), here);
    }

    #[test]
    fn if_the_narrator_goes_there_first_the_map_takes_the_focus_of_the_button() {
        let (_, state, mut window) = on(EDITED);
        window.press(Key::Tab);
        assert_eq!(window.focused().as_deref(), Some(GO));
        arrive(&mut window, &state, 2, false);
        assert_eq!(window.focused().as_deref(), Some("Map"));
        // From anywhere else it takes nothing.
        let (_, state, mut window) = on(EDITED);
        window.tab_to("Steps");
        arrive(&mut window, &state, 2, false);
        assert_eq!(window.focused().as_deref(), Some("Steps"));
    }

    /// What you go into, or press the button for, while the Marker is on its way.
    #[test]
    fn where_you_go_meanwhile_counts_only_if_it_is_in_that_step() {
        for (then, expected) in [
            (&[ADDED][..], ADDED),
            (&[ADDED, "Escape"], TESTS),
            (&["Escape", WASM], WASM),
            (&["Escape"], EDITED),
            (&["Escape", "calls.rs", "claims_for_routed"], EDITED),
            (&["Escape", "Escape", ROOT, "GLOSSARY.md"], EDITED),
            (&[ADDED, "Escape", EDITED], EDITED),
            (&["select", GO], ADDED),
        ] {
            let (making, state, mut window) = on(EDITED);
            window.panes_asked();
            window.click(GO);
            for go in then {
                match *go {
                    "Escape" => window.press(Key::Escape),
                    "select" => window.select(ADDED),
                    GO => window.click(GO),
                    words => {
                        window.go_into(words);
                    }
                }
            }
            assert_eq!(window.panes_asked().len(), 1);
            arrive(&mut window, &state, 2, true);
            serve(&mut window, &making);
            assert_there(&window, expected);
        }
    }

    #[test]
    fn next_change_meanwhile_does_not_count() {
        let (making, state, mut window) = on(EDITED);
        window.click(GO);
        window.click("Next change");
        assert_eq!(window.here(), "claims_for_call");
        arrive(&mut window, &state, 2, true);
        serve(&mut window, &making);
        assert_there(&window, EDITED);
        assert_eq!(window.here(), "claims_for_call");
    }

    #[test]
    fn try_again_leads_to_the_lines() {
        let (making, state, mut window) = on(ADDED);
        window.click(GO);
        arrive(&mut window, &state, 2, true);
        let ask = wanted(state.id(), 2);
        window.answer(|shell, _| {
            shell.read(&ask, Err(ReadError::NotOpen));
        });
        window.click("Try again");
        serve(&mut window, &making);
        assert_there(&window, ADDED);
    }

    #[test]
    fn everything_is_open_there_whatever_was_folded_here() {
        let (making, state, mut window) = on(EDITED);
        window.click("Fold all");
        window.click(GO);
        assert_eq!(open(&window), [false, false]);
        arrive(&mut window, &state, 2, true);
        serve(&mut window, &making);
        assert_there(&window, EDITED);
        assert!(
            window
                .told()
                .iter()
                .any(|told| told.ends_with("changes, none folded"))
        );
    }

    /// Whoever moves the Marker otherwise, the diff is at its start.
    #[test]
    fn when_the_marker_moves_the_mark_goes() {
        for is_by_arrow in [false, true] {
            let making = with_tests();
            let state = making.state();
            let mut window = in_the_file(&making);
            assert_eq!(window.marked(), [CALLS_TOLD]);
            if is_by_arrow {
                window.tab_to("Steps");
                window.press(Key::ArrowRight);
                arrive(&mut window, &state, 2, true);
            } else {
                window.answer(|shell, _| shell.update(after(&state, move_to(2))));
            }
            serve(&mut window, &making);
            assert_at_the_start(&window, &making);
            assert_eq!(window.here(), "calls.rs");
        }
    }
}

/// The bar above the diff says whose lines are at the top, as their own row is above that.
mod named {
    use super::*;

    #[test]
    fn it_follows_the_map_in_the_frame_of_the_press() {
        let mut window = low();
        assert_eq!(window.named(), None);
        window.go_into(LIBRARY);
        assert_eq!(window.named(), None);
        window.go_into("calls.rs");
        assert_eq!(window.named().as_deref(), Some(CALLS));
        let at = window.at_thing("claims_for_routed");
        // This draws one frame.
        window.click_at(at);
        assert_eq!(window.named().as_deref(), Some("claims_for_routed"));
        window.wait();
        window.press(Key::Escape);
        assert_eq!(window.named().as_deref(), Some(CALLS));
        window.press(Key::Escape);
        assert_eq!(window.named(), None);
    }

    #[test]
    fn after_go_to_step_it_is_there_before_the_diff() {
        let making = with_tests();
        let state = making.state();
        let mut window = low_with(&making);
        window.go_into(LIBRARY);
        window.go_into(TESTS);
        window.select(EDITED);
        window.click("Go to step 2");
        assert_eq!(window.named(), None);
        window.answer(|shell, _| shell.update(after(&state, Command::MoveMarker(step(2)))));
        let name = window.named().unwrap();
        assert!(EDITED.ends_with(name.trim_start_matches('…')), "{name}");
        assert!(window.tells("Reading the diff"));
        window.serve_diff_of(&making);
        assert_eq!(window.named(), Some(name));
    }

    #[test]
    fn after_next_change_it_is_the_one_that_is_open() {
        let mut window = low();
        window.click("Previous change");
        window.click("Previous change");
        assert_eq!(window.named().as_deref(), Some("claims_for_call"));
        window.tab_to("Map");
        window.press(Key::Escape);
        assert_eq!(window.named().as_deref(), Some("claims_for_call"));
        window.click("Unfold all");
        assert_eq!(window.named().as_deref(), Some(CALLS));
    }
}

mod from_the_diff {
    use super::*;

    /// Goes on with this button, which has the focus then.
    fn go_on(window: &mut Window, name: &str) {
        window.tab_to(name);
        window.press(Key::Enter);
        assert_eq!(window.focused().as_deref(), Some(name));
    }

    #[test]
    fn next_change_and_previous_change_go_into_the_function_that_they_go_to() {
        let mut window = low();
        window.go_into(ROOT);
        for (name, words, line) in [
            ("Next change", CALL, CALL_LINE),
            ("Next change", ROUTED, ROUTED_LINE),
            ("Previous change", CALL, CALL_LINE),
        ] {
            go_on(&mut window, name);
            let name = words.split(',').next().unwrap();
            let function = name.strip_prefix("function ").unwrap();
            assert_eq!(
                (window.here(), window.on_map()),
                (function.to_owned(), None)
            );
            assert!(window.below().unwrap().starts_with(name));
            assert_at(&window, words, line);
        }
        // Nor does it change what comes next that the map is elsewhere.
        window.click("polyphony");
        go_on(&mut window, "Next change");
        assert_at(&window, ROUTED, ROUTED_LINE);
        // Only the steps in there are asked for, each time since none came.
        let asked = window.asked().into_iter().map(|ask| match ask {
            Ask::Inside(_, function) => function.to_string(),
            other => panic!("{other:?}"),
        });
        let asked: Vec<_> = asked.collect();
        let its = |name| format!("function:{CALLS}//{name}");
        let [call, routed] = [its("claims_for_call"), its("claims_for_routed")];
        assert_eq!(asked, [&call, &routed, &call, &routed].map(String::as_str));
    }

    #[test]
    fn lines_outside_any_function_go_into_their_file_and_not_to_its_path() {
        let making = with_tests();
        let state = after(&making.state(), Command::MoveMarker(step(2)));
        let mut window = on_the_map(&state);
        window.resize([1440.0, 420.0]);
        window.serve_diff_of(&making);
        // The two Functions come first.
        for _ in 0..3 {
            go_on(&mut window, "Next change");
        }
        assert_eq!(window.here(), "calls_behaviour.rs");
        assert_eq!(window.at_the_top(), "// outside");
        assert_eq!(window.marked(), [format!("file {TESTS}")]);
        // A press on the way there brings the path.
        window.click("calls_behaviour.rs");
        assert_eq!(window.at_the_top(), TESTS);
        assert_eq!(window.marked(), [format!("file {TESTS}")]);
    }

    #[test]
    fn a_removed_function_is_shown_as_not_in_this_version() {
        let rows = ["-fn goes() {", "-    old", "-}", "+use stays;"];
        let making = Making::of(vec![
            Made::new("src/a.rs", 20, &[(5, &rows)]).function("goes", "fn goes() {"),
        ]);
        let mut window = on_the_map(&making.state());
        window.serve_diff_of(&making);
        go_on(&mut window, "Next change");
        assert_eq!(window.here(), "goes, not in this version");
        assert_eq!(
            window.below().unwrap(),
            "function goes, removed, in this step, not in this version"
        );
        assert!(window.marked()[0].starts_with("function goes, "));
        // The map shows the head still.
        assert_eq!(
            window.toggled("After"),
            Some(egui::accesskit::Toggled::True)
        );
    }

    #[test]
    fn an_arrow_and_unfold_all_leave_the_map() {
        let mut window = low();
        window.go_into(LIBRARY);
        for name in [ROUTED, FILE] {
            window.focus(name);
            window.press(Key::Space);
            assert_eq!(window.here(), "Counterpoint");
        }
        window.click("Unfold all");
        window.click("Fold all");
        assert_eq!(
            (window.here(), window.marked()),
            ("Counterpoint".to_owned(), vec![])
        );
    }
}
