//! The map and the diff lead to each other, in the window with #565.

use egui::accesskit::Role;
use egui::{Key, Pos2};
use service::api::commands::CommandError;
use service::api::queries::ReadError;
use service::api::{Command, PullRequestState};

use super::answers::{CALLS, CALLS_TOLD, Made, Making, pull_request_565};
use super::changes::{after, step, wanted};
use super::open::{state_565, with, with_map};
use super::scenes;
use super::window::{PaneAsk, SELECTED, Window};

/// The two changes of Step 1, each with its first changed line.
const CALL: &str = "function claims_for_call, only the comment above it changed, +7 −6";
const CALL_LINE: &str = "/// They carry every Scope of the token that belongs to the";
const ROUTED: &str = "function claims_for_routed, its code changed, +3 −8";
const ROUTED_LINE: &str = "/// Crate-private, so no caller can pass a spec routing";

/// Two of the Functions of its tests in Step 2, one added and one whose body changed.
const TESTS: &str = "crates/counterpoint/tests/calls_behaviour.rs";
const ADDED: &str = "given_a_token_with_a_read_and_a_write_scope_when_claims_are_built_for_a_read_tool_then_a_write_tool_refuses_them";
const EDITED: &str =
    "given_bound_motifs_when_routing_and_issuing_claims_then_counterpoints_call_rules_apply";

/// #565 with these two in it, so that Step 2 has changes with a Block of their own, and with
/// lines outside any Function after them.
fn with_tests() -> Making {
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
        assert_at(&window, CALLS_TOLD, CALLS);
        window.press(Key::PageDown);
        assert_at(&window, CALL, CALL_LINE);
        window.press(Key::ArrowRight);
        assert_at(&window, ROUTED, ROUTED_LINE);
        window.press(Key::PageUp);
        assert_at(&window, CALLS_TOLD, CALLS);
        assert_eq!(window.focused().as_deref(), Some("Map"));
        assert!(window.is_open(CALL) && window.is_open(ROUTED));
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
        // Folded in the frame in which it is selected, it brings its own row.
        window.press_at_once(&[Key::ArrowLeft, Key::Space]);
        assert_at(&window, CALL, "claims_for_call");
        assert!(!window.is_open(CALL));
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
        assert_at(&window, CALLS_TOLD, CALLS);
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
        // Tab brings the arrows into view on its way.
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
    fn both_panes_agree_in_the_frame_of_the_press() {
        let mut window = low();
        window.press(Key::PageDown);
        let at = window.click_on_map("claims_for_call");
        window.click_at(at);
        assert!(window.on_map().unwrap().starts_with("claims_for_call"));
        assert_at(&window, CALL, CALL_LINE);
    }

    /// Where the two Functions and their File are on the map, while everything is folded.
    fn all_folded() -> (Window, [Pos2; 3]) {
        let mut window = low();
        let names = ["claims_for_call,", "claims_for_routed", "calls.rs, "];
        let at = names.map(|name| window.click_on_map(name));
        window.click("Fold all");
        window.wait();
        window.panes_asked();
        assert_eq!(folded(&window), [true, true]);
        (window, at)
    }

    /// Whether each of the two is folded, on the map and in the diff.
    fn folded(window: &Window) -> [bool; 2] {
        let its = [
            ("claims_for_call, only the comment above it changed", CALL),
            ("claims_for_routed, its code changed", ROUTED),
        ];
        its.map(|(words, row)| {
            let is_folded = window.map_tells(&format!("{words}, folded, in this step"));
            assert_eq!(window.is_open(row), !is_folded, "{words}");
            is_folded
        })
    }

    #[test]
    fn a_click_on_a_folded_function_opens_it_and_space_folds_it_again() {
        let (mut window, [_, routed, _]) = all_folded();
        window.click_at(routed);
        assert_at(&window, ROUTED, ROUTED_LINE);
        window.wait();
        assert_eq!(folded(&window), [true, false]);
        assert!(window.tells("2 changes, 1 folded"));
        window.press(Key::Space);
        assert_eq!(folded(&window), [true, true]);
        // Two quick clicks open it as one does.
        window.click_at(routed);
        window.click_at(routed);
        window.wait();
        assert_eq!(folded(&window), [true, false]);
        assert_eq!(window.panes_asked(), []);
    }

    #[test]
    fn return_opens_what_is_selected_and_the_arrows_open_nothing() {
        let (mut window, [_, _, file]) = all_folded();
        window.click_at(file);
        window.wait();
        assert_eq!(folded(&window), [true, true], "the list of its changes");
        for key in [
            Key::PageDown,
            Key::ArrowLeft,
            Key::ArrowRight,
            Key::ArrowLeft,
        ] {
            window.press(key);
            assert_eq!(folded(&window), [true, true], "{key:?}");
        }
        assert_eq!(window.marked(), [CALL]);
        window.press(Key::Enter);
        assert_eq!(folded(&window), [false, true]);
        assert_at(&window, CALL, CALL_LINE);
        window.press(Key::Enter);
        assert_eq!(folded(&window), [false, true]);
    }

    #[test]
    fn a_click_on_a_folded_file_brings_its_path_and_its_changes_as_they_were() {
        let (mut window, [call, _, file]) = all_folded();
        window.click_at(call);
        window.wait();
        let path = format!("{CALLS_TOLD}, +10 −14");
        assert_eq!(window.expanded(&path), Some(true));
        window.focus(&path);
        window.press(Key::Space);
        assert_eq!(window.expanded(&format!("{path}{SELECTED}")), Some(false));
        window.click_at(file);
        window.wait();
        assert_eq!(window.expanded(&format!("{path}{SELECTED}")), Some(true));
        assert_eq!(folded(&window), [false, true]);
        assert_at(&window, CALLS_TOLD, CALLS);
    }

    #[test]
    fn a_click_on_a_package_or_a_block_of_another_step_opens_nothing() {
        let mut window = with(&state_565());
        window.serve_diff();
        let at = [", test", "counterpoint-wasm, "].map(|name| window.click_on_map(name));
        window.click("Fold all");
        window.wait();
        window.panes_asked();
        for at in at {
            window.click_at(at);
            window.wait();
            assert_eq!(folded(&window), [true, true]);
            assert_eq!(window.marked(), Vec::<String>::new());
        }
        assert_eq!(window.panes_asked(), []);
    }

    /// The map takes the click first, so the key counts last.
    #[test]
    fn a_click_and_a_key_in_one_frame_count_one_after_the_other() {
        let (mut window, [call, routed, _]) = all_folded();
        window.click_at_with(routed, Key::Space);
        assert_eq!(folded(&window), [true, true]);
        window.wait();
        window.click_at_with(call, Key::ArrowRight);
        assert_eq!(folded(&window), [false, true]);
        assert!(window.on_map().unwrap().starts_with("claims_for_routed"));
        assert_eq!(window.marked(), [ROUTED]);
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
        assert_eq!(
            window.marked(),
            ["function claims_for_call, its code changed, +1 −1"]
        );
        assert!(window.part(Role::ListBox, "Map").width() > 0.0);
    }
}

/// #565 with the changes of its tests, in its first Step, with the diff of that.
fn at_step_1() -> (Making, PullRequestState, Window) {
    let making = with_tests();
    let state = with_map(making.state(), scenes::pull_request_565());
    let mut window = with(&state);
    window.serve_diff_of(&making);
    (making, state, window)
}

fn move_to(number: u32) -> Command {
    Command::MoveMarker(step(number))
}

/// The number of the Step that the panes show.
fn shown(window: &Window) -> usize {
    let is = |number: &usize| window.tells(&format!("Step {number} of 3"));
    (1..=3).find(is).unwrap()
}

/// The same, now that the Block is in the Step that is shown.
fn in_the_step(words: &str) -> String {
    format!("{words}, in this step")
}

mod to_another_step {
    use super::*;

    /// A File further down in the diff of Step 2.
    const WASM: &str = "crates/counterpoint-wasm/tests/entry_points.rs";
    const IN_THE_DIFF: [(&str, &str, &str); 2] = [
        (EDITED, "its code changed, +1 −1", "    old"),
        (ADDED, "new function, +3 −0", "fn given_a_token_with"),
    ];

    /// The words of a row of the diff, and the start of the line that it leads to.
    fn row_of(name: &str) -> (String, &'static str) {
        if name == WASM {
            return (format!("file {WASM}"), WASM);
        }
        let found = IN_THE_DIFF.iter().find(|(its, _, _)| *its == name);
        let (name, words, line) = found.unwrap();
        (format!("function {name}, {words}"), line)
    }

    /// The lines of this are at the top, its row has the mark, and it is selected on the map.
    fn assert_there(window: &Window, name: &str) {
        let (words, line) = row_of(name);
        assert_eq!(window.marked(), [words]);
        // A name as long as these is in the row below that of its `fn`.
        let top = window.rows_at_the_top(2).concat();
        assert!(top.starts_with(line), "{top}");
        let on_map = window.on_map().unwrap();
        assert!(on_map.contains(name) && on_map.ends_with(", in this step"));
    }

    /// The diff is that of Step 2, from its start.
    fn assert_at_the_start(window: &Window, making: &Making) {
        assert_eq!(shown(window), 2);
        let first = &making.diff(2).files[0];
        assert_eq!(window.at_the_top(), first.path.as_str());
    }

    /// Where a click selects each of these on the map, which is seen from afar and stays so.
    fn places<const N: usize>(window: &mut Window, names: [&str; N]) -> [Pos2; N] {
        names.map(|name| window.click_on_map(name))
    }

    /// Selects what is here on the map, and Return on it.
    fn enter(window: &mut Window, at: Pos2) {
        window.click_at(at);
        window.wait();
        window.press(Key::Enter);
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
    fn serve(window: &mut Window, making: &Making) {
        window.resize([1440.0, 420.0]);
        window.serve_diff_of(making);
    }

    #[test]
    fn return_or_a_double_click_goes_there_and_to_its_lines() {
        for name in [EDITED, ADDED, WASM] {
            for (is_double_click, is_answered_first) in [(false, true), (true, false)] {
                let (making, state, mut window) = at_step_1();
                let [at] = places(&mut window, [name]);
                window.panes_asked();
                if is_double_click {
                    window.click_at(at);
                    window.click_at(at);
                } else {
                    window.press(Key::Enter);
                }
                let walk = PaneAsk::Walk(state.id().clone(), move_to(2));
                assert_eq!(window.panes_asked(), [walk]);
                let on_map = window.on_map().unwrap();
                assert_eq!(shown(&window), 1);
                arrive(&mut window, &state, 2, is_answered_first);
                assert_eq!(window.on_map(), Some(in_the_step(&on_map)));
                serve(&mut window, &making);
                assert_there(&window, name);
                assert_eq!(window.focused().as_deref(), Some("Map"));
                // The way to it is forgotten, so this one starts at the top.
                arrive(&mut window, &state, 1, true);
                window.serve_diff_of(&making);
                assert_eq!(window.at_the_top(), CALLS);
                arrive(&mut window, &state, 2, true);
                window.serve_diff_of(&making);
                assert_at_the_start(&window, &making);
            }
        }
    }

    #[test]
    fn after_a_refusal_a_later_move_there_starts_at_the_top() {
        let (making, state, mut window) = at_step_1();
        let [at, file] = places(&mut window, [EDITED, CALLS]);
        window.click_at(file);
        window.wait();
        window.panes_asked();
        enter(&mut window, at);
        window.answer(|shell, _| shell.answered(state.id(), Err(CommandError::NotOpen)));
        assert!(window.tells(&CommandError::NotOpen.to_string()));
        assert_eq!((shown(&window), window.at_the_top()), (1, CALLS.to_owned()));
        // It can be tried again, which is another way there.
        window.panes_asked();
        window.answer(|shell, _| shell.update(after(&state, move_to(2))));
        serve(&mut window, &making);
        assert_at_the_start(&window, &making);
        assert_eq!(window.marked(), [row_of(EDITED).0]);
    }

    #[test]
    fn dropped_behind_another_command_it_leads_nowhere() {
        let (making, state, mut window) = at_step_1();
        places(&mut window, [EDITED]);
        window.tab_to("Steps");
        window.panes_asked();
        window.press(Key::ArrowRight);
        window.tab_to("Map");
        window.press(Key::Enter);
        assert_eq!(window.panes_asked().len(), 1);
        arrive(&mut window, &state, 2, true);
        serve(&mut window, &making);
        assert_at_the_start(&window, &making);
    }

    #[test]
    fn if_the_marker_is_seen_on_a_third_step_first_the_diff_starts_at_its_top() {
        for is_carried_out_first in [false, true] {
            let (making, state, mut window) = at_step_1();
            places(&mut window, [EDITED]);
            window.press(Key::Enter);
            if is_carried_out_first {
                window.answer(|shell, _| shell.answered(state.id(), Ok(())));
            }
            window.answer(|shell, _| shell.update(after(&state, move_to(3))));
            assert_eq!(shown(&window), 3);
            // Selected is the first File there, and not what you wanted to go to.
            let first = with_tests().diff(3).files[0].path.as_str().to_owned();
            assert!(window.on_map().unwrap().starts_with(&first));
            arrive(&mut window, &state, 2, true);
            serve(&mut window, &making);
            assert_at_the_start(&window, &making);
        }
    }

    #[test]
    fn what_the_narrator_says_meanwhile_leaves_it_and_a_move_that_ends_where_it_began_does_not() {
        for is_carried_out_first in [false, true] {
            let (making, state, mut window) = at_step_1();
            places(&mut window, [EDITED]);
            window.press(Key::Enter);
            if is_carried_out_first {
                // Your move and the way back, between two frames.
                window.answer(|shell, _| shell.answered(state.id(), Ok(())));
            }
            let narration = Command::SetNarration {
                step: step(1),
                text: "Here it is.".to_owned(),
                annotations: vec![],
                by: "Claude".to_owned(),
            };
            window.answer(|shell, _| shell.update(after(&state, narration)));
            assert_eq!(shown(&window), 1);
            arrive(&mut window, &state, 2, false);
            serve(&mut window, &making);
            if is_carried_out_first {
                assert_at_the_start(&window, &making);
            } else {
                assert_there(&window, EDITED);
            }
        }
    }

    #[test]
    fn what_you_select_meanwhile_counts_only_if_it_is_in_that_step() {
        const ROUTED: &str = "claims_for_routed";
        const PAPER: &str = "GLOSSARY.md";
        const PACKAGE: &str = "counterpoint-wasm, ";
        let names = [EDITED, ADDED, WASM, PACKAGE, ROUTED, PAPER];
        let at = places(&mut at_step_1().2, names);
        for (then, expected) in [
            (&[ADDED][..], ADDED),
            (&[WASM], WASM),
            (&[PACKAGE], EDITED),
            (&[ROUTED], EDITED),
            (&[PAPER], EDITED),
            (&[ADDED, PACKAGE], ADDED),
            (&[ADDED, PAPER, ROUTED], ADDED),
            (&[ADDED, EDITED], EDITED),
        ] {
            let (making, state, mut window) = at_step_1();
            window.panes_asked();
            enter(&mut window, at[0]);
            for name in then {
                let place = names.iter().position(|its| its == name).unwrap();
                enter(&mut window, at[place]);
                assert!(window.on_map().unwrap().contains(name), "{name}");
            }
            // Return on them was dropped, as the first one waits for its answer.
            assert_eq!(window.panes_asked().len(), 1);
            arrive(&mut window, &state, 2, true);
            serve(&mut window, &making);
            assert_there(&window, expected);
        }
    }

    #[test]
    fn next_change_meanwhile_does_not_count() {
        let (making, state, mut window) = at_step_1();
        places(&mut window, [EDITED]);
        window.press(Key::Enter);
        window.click("Next change");
        assert!(window.on_map().unwrap().starts_with("claims_for_call"));
        arrive(&mut window, &state, 2, true);
        serve(&mut window, &making);
        assert_there(&window, EDITED);
    }

    #[test]
    fn try_again_leads_to_the_lines() {
        let (making, state, mut window) = at_step_1();
        places(&mut window, [ADDED]);
        window.press(Key::Enter);
        arrive(&mut window, &state, 2, true);
        let ask = wanted(state.id(), 2);
        window.answer(|shell, _| shell.read(&ask, Err(ReadError::NotOpen)));
        window.click("Try again");
        serve(&mut window, &making);
        assert_there(&window, ADDED);
    }

    #[test]
    fn when_anyone_else_moves_the_marker_the_selection_stays_in_the_step_or_goes_to_its_first_file()
    {
        for (name, is_kept) in [
            (EDITED, true),
            (WASM, true),
            ("claims_for_call", false),
            (CALLS, false),
            ("counterpoint-wasm, ", false),
        ] {
            for is_by_arrow in [false, true] {
                let (making, state, mut window) = at_step_1();
                assert_eq!(making.diff(2).files[0].path.as_str(), TESTS);
                places(&mut window, [name]);
                let before = window.on_map().unwrap();
                if is_by_arrow {
                    window.tab_to("Steps");
                    window.press(Key::ArrowRight);
                    arrive(&mut window, &state, 2, true);
                } else {
                    window.answer(|shell, _| shell.update(after(&state, move_to(2))));
                }
                let expected = if is_kept {
                    in_the_step(&before)
                } else {
                    format!("{TESTS}, changed: tests, in this step")
                };
                assert_eq!(window.on_map(), Some(expected), "{name}");
                serve(&mut window, &making);
                assert_at_the_start(&window, &making);
            }
        }
    }
}

/// The bar above the diff says whose lines are at the top, as their own row is above that.
mod named {
    use super::*;

    #[test]
    fn it_follows_the_map_in_the_frame_of_the_press() {
        let mut window = low();
        assert_eq!(window.named().as_deref(), Some(CALLS));
        window.press(Key::PageDown);
        assert_eq!(window.named().as_deref(), Some("claims_for_call"));
        assert_at(&window, CALL, CALL_LINE);
        let at = window.click_on_map("claims_for_routed");
        window.press(Key::PageUp);
        // This draws one frame.
        window.click_at(at);
        assert_eq!(window.named().as_deref(), Some("claims_for_routed"));
        // A test of Step 2, and a Package.
        window.press(Key::ArrowDown);
        assert_eq!(window.named(), None);
        window.press(Key::PageUp);
        window.press(Key::PageUp);
        assert_eq!(window.named(), None);
    }

    #[test]
    fn after_return_on_another_step_it_is_there_before_the_diff() {
        let (making, state, mut window) = at_step_1();
        window.click_on_map(EDITED);
        window.press(Key::Enter);
        assert_eq!(window.named(), None);
        window.answer(|shell, _| shell.update(after(&state, move_to(2))));
        let name = window.named().unwrap();
        assert!(EDITED.ends_with(name.trim_start_matches('…')), "{name}");
        assert!(window.tells("Reading the diff"));
        window.serve_diff_of(&making);
        assert_eq!(window.named(), Some(name));
    }

    #[test]
    fn after_next_change_it_is_the_one_that_is_open() {
        let mut window = low();
        window.press(Key::PageDown);
        window.click("Previous change");
        window.click("Previous change");
        assert_eq!(window.named().as_deref(), Some("claims_for_call"));
        window.tab_to("Map");
        window.press(Key::PageUp);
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
    fn next_change_and_previous_change_select_the_block_that_they_go_to() {
        let mut window = low();
        for (name, words, line) in [
            ("Next change", CALL, CALL_LINE),
            ("Next change", ROUTED, ROUTED_LINE),
            ("Previous change", CALL, CALL_LINE),
        ] {
            go_on(&mut window, name);
            let name = words.split(',').next().unwrap();
            let function = name.strip_prefix("function ").unwrap();
            assert!(window.on_map().unwrap().starts_with(function));
            assert_at(&window, words, line);
        }
        // Nor does it change what comes next that something else is selected.
        window.tab_to("Map");
        window.press(Key::PageUp);
        go_on(&mut window, "Next change");
        assert_at(&window, ROUTED, ROUTED_LINE);
        assert_eq!(window.asked(), []);
    }

    #[test]
    fn lines_outside_any_function_select_their_file_and_not_its_path_is_at_the_top() {
        let making = with_tests();
        let mut state = with_map(making.state(), scenes::pull_request_565());
        state = after(&state, move_to(2));
        let mut window = with(&state);
        window.resize([1440.0, 420.0]);
        window.serve_diff_of(&making);
        let of_tests = |change: &str| format!("{TESTS}, {change}");
        // The two Functions come first.
        for _ in 0..3 {
            go_on(&mut window, "Next change");
        }
        assert_eq!(
            window.on_map(),
            Some(of_tests("changed: tests, in this step"))
        );
        assert_eq!(window.at_the_top(), "// outside");
        // The next press on the map is one, and brings the path.
        window.tab_to("Map");
        window.press(Key::Enter);
        assert_eq!(window.at_the_top(), TESTS);
        assert_eq!(window.marked(), [format!("file {TESTS}")]);
    }

    #[test]
    fn an_arrow_and_space_on_the_map_select_nothing() {
        let mut window = low();
        let selected = window.on_map();
        window.tab_to(ROUTED);
        window.press(Key::Space);
        assert_eq!(window.on_map(), selected);
        window.click("Unfold all");
        assert_eq!(window.on_map(), selected);
        window.tab_to("Map");
        window.press(Key::PageDown);
        let selected = window.on_map().unwrap();
        window.press(Key::Space);
        let folded = selected.replace(", in this", ", folded, in this");
        assert_eq!(window.on_map(), Some(folded));
    }
}
