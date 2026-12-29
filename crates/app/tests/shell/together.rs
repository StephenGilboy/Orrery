//! What leads the diff somewhere, from the list and from the map of a Function, in the window with
//! #565 (D-188, D-199).

use egui::{Event, Key};
use service::api::commands::CommandError;
use service::api::queries::ReadError;
use service::api::{Command, PullRequestState};

use super::answers::{CALLS, CALLS_TOLD, Made, Making, pull_request_565};
use super::changes::{after, step, wanted};
use super::open::{LIST, state_565, with};
use super::opening::{PICK, ROW_128};
use super::window::{PaneAsk, SHOWN, Window, commits};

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

/// The second File of the second Package with code, which is Step 2, and its two Functions: a new
/// one and one whose code changed.
pub const ENTRY: &str = "crates/counterpoint-wasm/src/entry.rs";
pub const NEW: &str = "answers";
pub const CHANGED: &str = "refuses";

/// #565 with code in a second Package, so that there are four Steps.
pub fn with_another_package() -> Making {
    let mut making = pull_request_565();
    let first = [NEW, CHANGED].map(|name| format!("fn {name}() {{"));
    let new = [&*format!("+{}", first[0]), "+    one", "+}"];
    let changed = [&*format!(" {}", first[1]), "-    old", "+    new", " }"];
    let entry = Made::new(
        ENTRY,
        90,
        &[(20, &new), (60, &changed), (80, &["+// outside"; 30])],
    );
    let entry = entry.function(NEW, &first[0]).function(CHANGED, &first[1]);
    let before = Made::counted("crates/counterpoint-wasm/src/before.rs", 3, 30);
    making.files.extend([before, entry]);
    making
}

/// The window with this and the diff of its Step, so low that every line can come to the top.
fn low_with(making: &Making) -> Window {
    let mut window = with(&making.state());
    window.resize([1440.0, 420.0]);
    window.serve_diff_of(making);
    window
}

fn low() -> Window {
    low_with(&pull_request_565())
}

/// The diff has the mark at this row, and this line at the top.
fn assert_at(window: &Window, name: &str, line: &str) {
    assert_eq!(window.marked(), [name]);
    let top = window.at_the_top();
    assert!(!top.is_empty() && line.starts_with(top.trim_end()), "{top}");
}

/// Goes to the end of the diff with a key, which leaves the list.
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

/// The rows of the list with those words of the diff and the line that a press brings.
const ROWS: [(&str, &str, &str); 3] = [
    ("file src/calls.rs", CALLS_TOLD, CALLS),
    ("function claims_for_call", CALL, CALL_LINE),
    ("function claims_for_routed", ROUTED, ROUTED_LINE),
];

mod from_the_list {
    use super::*;

    #[test]
    fn a_press_on_a_file_or_a_function_brings_its_lines() {
        for is_whole_file in [false, true] {
            let mut window = low();
            if is_whole_file {
                window.tab_to("Whole file");
                window.press(Key::Space);
                window.serve_diff_of(&pull_request_565());
            }
            let away = scroll_away(&mut window);
            assert!(away != CALLS);
            for (row, name, line) in ROWS {
                window.press_touched(row);
                assert_at(&window, name, line);
                assert_eq!(window.focused().as_deref(), Some(LIST));
            }
            assert_eq!(open(&window), [true, true]);
            // Nothing is asked for, and the Marker stays.
            assert_eq!(window.panes_asked(), []);
        }
    }

    #[test]
    fn while_the_diff_is_read_the_last_one_counts() {
        let making = pull_request_565();
        let mut window = with(&making.state());
        window.resize([1440.0, 420.0]);
        for (row, ..) in ROWS {
            window.press_touched(row);
        }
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
        let mut window = with(&making.state());
        window.serve_diff_of(&making);
        window.press_touched("function claims_for_call");
        let name = "function claims_for_call, its code changed, +1 −1";
        assert_eq!(window.marked(), [name]);
    }

    /// The File that it goes to, with its changes as they were.
    #[test]
    fn it_opens_what_is_folded_on_the_way_there() {
        let mut window = low();
        window.click("Fold all");
        window.panes_asked();
        assert_eq!(open(&window), [false, false]);
        window.press_touched("function claims_for_call");
        assert_eq!(open(&window), [true, false]);
        assert_at(&window, CALL, CALL_LINE);
        assert!(window.tells("2 changes, 1 folded"));
        window.focus(FILE);
        window.press(Key::Space);
        // The mark is at the row that holds what has it.
        let marked = format!("{FILE}{SHOWN}");
        assert_eq!(window.expanded(&marked), Some(false));
        window.press_touched("file src/calls.rs");
        assert_eq!(window.expanded(&marked), Some(true));
        assert_eq!(open(&window), [true, false]);
        assert_at(&window, CALLS_TOLD, CALLS);
        assert_eq!(window.panes_asked(), []);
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
        window.open_map("claims_for_routed");
        window.read_publishing();
        window
    }

    /// So many frames, in which it moves on.
    fn frames(window: &mut Window, count: usize) {
        for _ in 0..count {
            window.frame([]);
        }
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

    /// Whether the map takes its time on the way back to where it stands in front of the Function.
    fn moves(window: &mut Window) -> bool {
        for _ in 0..3 {
            window.press(Key::Plus);
        }
        window.frame(both_ways(Key::Num0));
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
        assert!(moves(&mut window));
        window.moves_less(true);
        window.frame([Event::WindowFocused(false)]);
        assert!(moves(&mut window), "nobody has asked yet");
        window.frame([Event::WindowFocused(true)]);
        assert!(!moves(&mut window));
        // Also while something else is shown.
        window.moves_less(false);
        window.click("Diagnostics");
        window.frame([Event::WindowFocused(true)]);
        window.click("Close");
        window.tab_to("Map");
        assert!(moves(&mut window));
        // And when a Pull request opens.
        window.moves_less(true);
        window.click(PICK);
        let asked = window.open_row(ROW_128);
        window.pull_request(asked, Ok(state_565()));
        window.open_map("claims_for_routed");
        window.read_publishing();
        assert!(!moves(&mut window));
    }
}

/// `Go to step N` in the row of the list, or below the map of a Function, for what another Step
/// has.
mod to_another_step {
    use super::*;

    const GO: &str = "Go to step 2";
    const IN_THE_DIFF: [(&str, &str, &str); 2] = [
        (CHANGED, "its code changed, +1 −1", "    old"),
        (NEW, "new function, +3 −0", "fn answers() {"),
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
        assert_at(window, &words, line);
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
        let is = |number: &usize| window.tells(&format!("Step {number} of 4"));
        (1..=4).find(is).unwrap()
    }

    /// Where the button is.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Place {
        List,
        Map,
    }

    /// In its first Step, with the diff of that. This is selected in the list, or its map is there.
    fn on(name: &str, place: Place) -> (Making, PullRequestState, Window) {
        let making = with_another_package();
        let state = making.state();
        let mut window = with(&state);
        window.serve_diff_of(&making);
        open_rows(&mut window);
        match place {
            Place::Map => window.open_map(name),
            Place::List if name == ENTRY => window.press_touched("file src/entry.rs"),
            Place::List => window.press_touched(&format!("function {name}")),
        }
        window.panes_asked();
        (making, state, window)
    }

    /// Opens what is around the two Functions.
    fn open_rows(window: &mut Window) {
        for start in [
            "package counterpoint-wasm",
            "Code, in step 2",
            "file src/entry.rs",
        ] {
            window.press_touched(start);
        }
        // Its Functions are there with it, or after the key that opens it.
        if !window
            .touched_rows()
            .iter()
            .any(|row| row.starts_with("function answers"))
        {
            window.press(Key::ArrowRight);
        }
    }

    const PLACES: [Place; 2] = [Place::List, Place::Map];

    /// This is carried out. The answer comes before the state that it leads to, as from the
    /// service, or after it.
    fn arrive(window: &mut Window, state: &PullRequestState, to: u32, is_answered_first: bool) {
        let moved = after(state, move_to(to));
        window.answer(|shell, notes| {
            if is_answered_first {
                shell.answered(notes.last(), Ok(()));
            }
            shell.update(moved);
            if !is_answered_first {
                shell.answered(notes.last(), Ok(()));
            }
        });
    }

    /// The diff arrives, in a window so low that every line of it can come to the top.
    fn serve(window: &mut Window, making: &Making) {
        window.resize([1440.0, 420.0]);
        window.serve_diff_of(making);
    }

    #[test]
    fn it_goes_there_and_to_the_lines_and_the_list_or_the_map_stays() {
        for (name, place) in [
            (CHANGED, Place::List),
            (NEW, Place::List),
            (ENTRY, Place::List),
            (CHANGED, Place::Map),
            (NEW, Place::Map),
        ] {
            for (key, is_answered_first) in [
                (None, true),
                (None, false),
                (Some(Key::Enter), true),
                (Some(Key::Space), false),
            ] {
                let (making, state, mut window) = on(name, place);
                let pane = match place {
                    Place::List => LIST,
                    Place::Map => "Map",
                };
                if let Some(key) = key {
                    window.tab_to(GO);
                    window.press(key);
                } else {
                    window.click(GO);
                }
                let walk = PaneAsk::Walk(state.id().clone(), move_to(2));
                assert_eq!(window.panes_asked(), [walk]);
                assert_eq!(window.focused().as_deref(), Some(pane));
                assert_eq!(shown(&window), 1);
                arrive(&mut window, &state, 2, is_answered_first);
                assert!(!window.buttons().iter().any(|name| name == GO));
                assert_eq!(window.focused().as_deref(), Some(pane));
                let said = match place {
                    Place::List => window.touched_selected().unwrap(),
                    Place::Map => window.below().unwrap(),
                };
                assert!(said.ends_with(", in this step"), "{said}");
                serve(&mut window, &making);
                assert_there(&window, name);
                // The way to it is forgotten, and each opens where you left it (D-182).
                arrive(&mut window, &state, 1, true);
                window.serve_diff_of(&making);
                assert_eq!(
                    (window.at_the_top(), window.marked()),
                    (CALLS.to_owned(), vec![])
                );
                arrive(&mut window, &state, 2, true);
                window.serve_diff_of(&making);
                let line = row_of(name).1;
                assert!(line.starts_with(window.at_the_top().trim_end()));
                assert_eq!(window.marked(), NOTHING);
            }
        }
    }

    #[test]
    fn after_a_refusal_a_later_move_there_starts_at_the_top() {
        for place in PLACES {
            let (making, state, mut window) = on(CHANGED, place);
            window.click(GO);
            window.answer(|shell, notes| shell.answered(notes.last(), Err(CommandError::NotOpen)));
            assert!(window.tells(&CommandError::NotOpen.to_string()));
            assert_eq!((shown(&window), window.at_the_top()), (1, CALLS.to_owned()));
            // It can be tried again, which is another way there.
            window.panes_asked();
            window.answer(|shell, _| shell.update(after(&state, move_to(2))));
            serve(&mut window, &making);
            assert_at_the_start(&window, &making);
        }
    }

    /// The diff still shows what it was led to before.
    #[test]
    fn the_mark_stays_until_the_marker_is_there() {
        for place in PLACES {
            let (_, _, mut window) = on(CHANGED, place);
            window.click("Next change");
            window.click("Unfold all");
            let before = (window.marked(), window.at_the_top());
            assert_eq!(before.0, [CALL]);
            if place == Place::List {
                // It was selected instead.
                window.press_touched("function refuses");
            }
            window.click(GO);
            assert_eq!((window.marked(), window.at_the_top()), before);
            window.answer(|shell, notes| shell.answered(notes.last(), Err(CommandError::NotOpen)));
            assert_eq!((window.marked(), window.at_the_top()), before);
        }
    }

    #[test]
    fn dropped_behind_another_command_it_leads_nowhere() {
        for place in PLACES {
            let (making, state, mut window) = on(CHANGED, place);
            window.tab_to("Steps");
            window.press(Key::ArrowRight);
            window.click(GO);
            assert_eq!(window.panes_asked().len(), 1);
            arrive(&mut window, &state, 2, true);
            serve(&mut window, &making);
            assert_at_the_start(&window, &making);
        }
    }

    #[test]
    fn a_second_press_before_the_answer_is_dropped() {
        for place in PLACES {
            let (making, state, mut window) = on(CHANGED, place);
            window.click(GO);
            window.click(GO);
            assert_eq!(window.panes_asked().len(), 1);
            arrive(&mut window, &state, 2, true);
            serve(&mut window, &making);
            assert_there(&window, CHANGED);
        }
    }

    #[test]
    fn if_the_marker_is_seen_on_a_third_step_first_the_diff_starts_at_its_top() {
        for (place, is_carried_out_first) in PLACES.into_iter().zip([false, true]) {
            let (making, state, mut window) = on(CHANGED, place);
            window.click(GO);
            if is_carried_out_first {
                window.answer(|shell, notes| shell.answered(notes.last(), Ok(())));
            }
            window.answer(|shell, _| shell.update(after(&state, move_to(3))));
            assert_eq!((shown(&window), window.marked()), (3, vec![]));
            arrive(&mut window, &state, 2, true);
            serve(&mut window, &making);
            assert_at_the_start(&window, &making);
        }
    }

    #[test]
    fn what_the_narrator_says_meanwhile_leaves_it_and_a_move_that_ends_where_it_began_does_not() {
        for is_carried_out_first in [false, true] {
            let (making, state, mut window) = on(CHANGED, Place::Map);
            window.click(GO);
            if is_carried_out_first {
                // Your move and the way back, between two frames.
                window.answer(|shell, notes| shell.answered(notes.last(), Ok(())));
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
                assert_there(&window, CHANGED);
            }
        }
    }

    /// The map gets the focus while Return is still down.
    #[test]
    fn return_that_stays_down_on_the_button_goes_into_nothing() {
        for place in PLACES {
            let (_, state, mut window) = on(CHANGED, place);
            window.asked();
            window.tab_to(GO);
            window.hold(Key::Enter, 9);
            let walk = PaneAsk::Walk(state.id().clone(), move_to(2));
            assert_eq!(window.panes_asked(), [walk]);
            assert_eq!(window.asked(), []);
        }
    }

    #[test]
    fn if_the_narrator_goes_there_first_the_map_takes_the_focus_of_the_button() {
        let (_, state, mut window) = on(CHANGED, Place::Map);
        window.tab_to(GO);
        arrive(&mut window, &state, 2, false);
        assert_eq!(window.focused().as_deref(), Some("Map"));
        // From anywhere else it takes nothing.
        let (_, state, mut window) = on(CHANGED, Place::Map);
        window.tab_to("Steps");
        arrive(&mut window, &state, 2, false);
        assert_eq!(window.focused().as_deref(), Some("Steps"));
    }

    #[test]
    fn next_change_meanwhile_does_not_count() {
        for place in PLACES {
            let (making, state, mut window) = on(CHANGED, place);
            window.click(GO);
            window.click("Next change");
            assert_eq!(window.marked(), [CALL]);
            arrive(&mut window, &state, 2, true);
            serve(&mut window, &making);
            assert_there(&window, CHANGED);
        }
    }

    /// Another map means only what you look at (D-199).
    #[test]
    fn another_map_meanwhile_does_not_count() {
        let (making, state, mut window) = on(CHANGED, Place::Map);
        window.click(GO);
        window.open_map_in_diff("claims_for_call");
        arrive(&mut window, &state, 2, true);
        serve(&mut window, &making);
        assert_there(&window, CHANGED);
        assert_eq!(window.here(), "claims_for_call");
    }

    #[test]
    fn try_again_leads_to_the_lines() {
        for place in PLACES {
            let (making, state, mut window) = on(NEW, place);
            window.click(GO);
            arrive(&mut window, &state, 2, true);
            let ask = wanted(state.id(), 2);
            window.answer(|shell, _| {
                shell.read(&ask, Err(ReadError::NotOpen));
            });
            window.click("Try again");
            serve(&mut window, &making);
            assert_there(&window, NEW);
        }
    }

    #[test]
    fn everything_is_open_there_whatever_was_folded_here() {
        for place in PLACES {
            let (making, state, mut window) = on(CHANGED, place);
            window.click("Fold all");
            window.click(GO);
            assert_eq!(open(&window), [false, false]);
            arrive(&mut window, &state, 2, true);
            serve(&mut window, &making);
            assert_there(&window, CHANGED);
            let told = window.told();
            assert!(
                told.iter()
                    .any(|told| told.ends_with("changes, none folded"))
            );
        }
    }

    /// Whoever moves the Marker otherwise, the diff is at its start.
    #[test]
    fn when_the_marker_moves_the_mark_goes() {
        for is_by_arrow in [false, true] {
            let making = with_another_package();
            let state = making.state();
            let mut window = low_with(&making);
            window.press_touched("file src/calls.rs");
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
        }
    }

    /// The bar above the diff has its name before the diff is there.
    #[test]
    fn the_bar_names_it_at_once() {
        let (making, state, mut window) = on(CHANGED, Place::List);
        window.click(GO);
        window.answer(|shell, _| shell.update(after(&state, move_to(2))));
        assert_eq!(window.named().as_deref(), Some(CHANGED));
        assert!(window.tells("Reading the diff"));
        window.serve_diff_of(&making);
        assert_eq!(window.named().as_deref(), Some(CHANGED));
    }
}

/// The bar above the diff says whose lines are at the top, as their own row is above that.
mod named {
    use super::*;

    #[test]
    fn it_follows_the_list() {
        let mut window = low();
        assert_eq!(window.named(), None);
        for (row, name) in [
            ("file src/calls.rs", CALLS),
            ("function claims_for_routed", "claims_for_routed"),
        ] {
            window.press_touched(row);
            assert_eq!(window.named().as_deref(), Some(name));
        }
    }

    #[test]
    fn after_next_change_it_is_the_one_that_is_open() {
        let mut window = low();
        window.click("Previous change");
        window.click("Previous change");
        assert_eq!(window.named().as_deref(), Some("claims_for_call"));
        window.click("Unfold all");
        assert_eq!(window.named().as_deref(), Some("claims_for_call"));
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
    fn next_change_and_previous_change_bring_the_lines_whether_the_list_or_a_map_is_there() {
        for is_map in [false, true] {
            let mut window = low();
            if is_map {
                window.open_map("claims_for_routed");
                window.asked();
            }
            for (name, words, line) in [
                ("Next change", CALL, CALL_LINE),
                ("Next change", ROUTED, ROUTED_LINE),
                ("Previous change", CALL, CALL_LINE),
            ] {
                go_on(&mut window, name);
                assert_at(&window, words, line);
                if is_map {
                    assert_eq!(window.here(), "claims_for_routed");
                } else {
                    let row = window.touched_selected().unwrap();
                    assert!(row.starts_with(words.split(',').next().unwrap()), "{row}");
                }
            }
            assert_eq!(window.asked(), []);
        }
    }

    #[test]
    fn lines_outside_any_function_go_to_their_file_and_not_to_its_path() {
        let making = with_tests();
        let state = after(&making.state(), Command::MoveMarker(step(2)));
        let mut window = with(&state);
        window.resize([1440.0, 420.0]);
        window.serve_diff_of(&making);
        // The two Functions come first.
        for _ in 0..3 {
            go_on(&mut window, "Next change");
        }
        let row = window.touched_selected().unwrap();
        assert!(row.starts_with("file tests/calls_behaviour.rs"), "{row}");
        assert_eq!(window.at_the_top(), "// outside");
        assert_eq!(window.marked(), [format!("file {TESTS}")]);
        // A press on that row brings the path.
        window.press_touched("file tests/calls_behaviour.rs");
        assert_eq!(window.at_the_top(), TESTS);
        assert_eq!(window.marked(), [format!("file {TESTS}")]);
    }
}
