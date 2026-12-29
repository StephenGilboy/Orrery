//! The list of what was touched in the window (D-181, D-188): it and the diff lead to each other,
//! and the map is one button away.

use egui::accesskit::Role;
use egui::{Key, Rect};
use service::api::commands::CommandError;
use service::api::{Command, PullRequestState};

use super::answers::{CALLS, Making};
use super::changes::{after, step};
use super::open::{LIST, on_the_map, with};
use super::opening::PICK;
use super::together::{ADDED, CALL, EDITED, ROUTED, ROUTED_LINE, TESTS, with_tests};
use super::window::{PaneAsk, Window};

/// The same Functions and Files as the list says them.
const CALL_ROW: &str = "function claims_for_call, only the comment, +7 −6, in this step";
const ROUTED_ROW: &str = "function claims_for_routed, changed, +3 −8, in this step";
const CALLS_ROW: &str = "file src/calls.rs, changed, +10 −14, in this step";
const TESTS_ROW: &str = "file tests/calls_behaviour.rs, changed, +34 −1, in step 2";
const OTHERS: &str = "Tests, in step 2";
const PACKAGE: &str = "package counterpoint, changed";
const MAP: &str = "Map";
const BACK: &str = "What was touched";
const GO: &str = "Go to step 2";

/// #565 with the changes of its tests, in its first Step, with the diff of that.
fn opened() -> (Making, PullRequestState, Window) {
    let making = with_tests();
    let state = making.state();
    let mut window = with(&state);
    window.serve_diff_of(&making);
    (making, state, window)
}

/// The same with the File of tests selected.
fn on_the_tests() -> (Making, PullRequestState, Window) {
    let (making, state, mut window) = opened();
    window.press_touched(OTHERS);
    window.press_touched(TESTS_ROW);
    (making, state, window)
}

fn move_to(number: u32) -> Command {
    Command::MoveMarker(step(number))
}

fn is_map(window: &Window) -> bool {
    let [list, map] = [window.has(Role::Tree, LIST), window.has(Role::ListBox, MAP)];
    assert_ne!(list, map);
    map
}

fn starts(row: Option<String>, start: &str) {
    assert!(
        row.as_ref().is_some_and(|row| row.starts_with(start)),
        "{row:?}, not {start}"
    );
}

mod where_it_stands {
    use super::*;

    #[test]
    fn it_is_there_when_a_pull_request_opens_with_every_package() {
        let (_, _, mut window) = opened();
        assert!(!is_map(&window));
        assert!(window.tells(LIST));
        assert!(!window.is_dimmed(LIST));
        // Room for the 34 rows that a Step of #538 has, each 22 high, below the title (D-181).
        assert!(window.part(Role::Tree, LIST).height() >= 34.0 * 22.0);
        let rows = window.touched_rows();
        assert!(rows[0].starts_with(PACKAGE), "{rows:?}");
        assert_eq!(rows[1..4], [CALLS_ROW, CALL_ROW, ROUTED_ROW]);
        assert!(rows.last().unwrap().starts_with("package (root), changed"));
        assert_eq!(window.touched_selected(), None);
        assert_eq!(window.touched_marked(), None);
        window.assert_matches_stored("window");
    }

    #[test]
    fn a_button_puts_the_map_there_and_another_the_list_and_each_has_the_focus() {
        let (_, _, mut window) = opened();
        window.click(MAP);
        assert!(is_map(&window));
        assert_eq!(window.focused().as_deref(), Some(MAP));
        window.go_into("library Counterpoint");
        window.click(BACK);
        assert!(!is_map(&window));
        assert_eq!(window.focused().as_deref(), Some(LIST));
        // The map is where you left it, and the other way round.
        window.press_touched(OTHERS);
        window.click(MAP);
        assert_eq!(window.here(), "Counterpoint");
        window.click(BACK);
        assert!(window.touched_rows().iter().any(|row| row == TESTS_ROW));
    }

    /// In windows of each width, the list also in one far below the smallest that there can be.
    #[test]
    fn the_title_and_what_stands_beside_the_buttons_keep_clear_of_them() {
        let (_, _, mut window) = opened();
        let whole = window.place_of(LIST).width();
        let mut cut = 0;
        for width in (300_u16..=1440).step_by(6) {
            window.resize([f32::from(width), 600.0]);
            let list = window.part(Role::Tree, LIST);
            let button = window.button(MAP).rect();
            let title = window.place_of(LIST);
            assert_eq!(button.right(), list.right() - 8.0, "{width}");
            assert_eq!(title.left(), list.left() + 12.0, "{width}");
            assert!((title.center().y - button.center().y).abs() < 1.0);
            let room = button.left() - 12.0 - title.left();
            assert!(title.width() <= room, "{width}: {title:?} {button:?}");
            assert_eq!(window.is_cut(LIST), whole > room, "{width}");
            cut += usize::from(whole > room);
            let heard = window.part(Role::Label, LIST);
            assert_eq!(heard.right(), button.left() - 8.0, "{width}");
        }
        assert!(cut > 10, "{cut}");
        window.click(MAP);
        for width in (820_u16..=1440).step_by(6) {
            window.resize([f32::from(width), 600.0]);
            let map = window.part(Role::ListBox, MAP);
            let button = window.button(BACK).rect();
            assert_eq!(button.left(), map.left() + 8.0, "{width}");
            // What can be seen of the way, above the map and in its pane.
            let above = Rect::from_x_y_ranges(map.x_range(), button.y_range());
            let row = window.drawn().into_iter();
            let row = row.filter(|(text, ..)| text != BACK);
            let row = row.map(|(_, at, seen)| at.intersect(seen).intersect(above));
            let left = row.filter(|at| at.is_positive()).map(|at| at.left());
            let left = left.reduce(f32::min).unwrap();
            assert_eq!(left, button.right() + 13.0, "{width}");
        }
    }

    #[test]
    fn they_are_reached_and_pressed_with_keys() {
        let (_, _, mut window) = opened();
        window.tab_to("Understood");
        window.press(Key::Tab);
        assert_eq!(window.focused().as_deref(), Some(MAP));
        window.press(Key::Tab);
        assert_eq!(window.focused().as_deref(), Some(LIST));
        window.press(Key::Tab);
        assert_eq!(window.focused().as_deref(), Some("Diff of Step 1 of 3"));
        window.tab_to(MAP);
        window.press(Key::Enter);
        assert!(is_map(&window));
        window.tab_to(BACK);
        window.press(Key::Space);
        assert!(!is_map(&window));
    }

    #[test]
    fn it_or_the_map_stays_when_the_marker_moves_and_follows_it() {
        for is_on_map in [false, true] {
            let (_, state, mut window) = opened();
            if is_on_map {
                window.click(MAP);
            }
            window.answer(|shell, _| shell.update(after(&state, move_to(2))));
            assert_eq!(is_map(&window), is_on_map);
            if is_on_map {
                window.click(BACK);
            }
            let rows = window.touched_rows();
            let its = TESTS_ROW.replace("in step 2", "in this step");
            assert!(rows.contains(&its), "{rows:?}");
            assert!(!rows.iter().any(|row| row == CALLS_ROW));
        }
    }

    #[test]
    fn it_is_as_you_left_it_when_you_come_back_to_the_pull_request() {
        let (_, _, mut window) = on_the_tests();
        let before = (window.touched_rows(), window.touched_selected());
        window.click(PICK);
        window.click("Back to #565");
        assert_eq!((window.touched_rows(), window.touched_selected()), before);
    }
}

mod to_the_diff {
    use super::*;

    #[test]
    fn a_press_on_one_of_the_step_opens_it_brings_its_lines_and_marks_it_in_both() {
        let (_, _, mut window) = opened();
        window.resize([1440.0, 420.0]);
        window.click("Fold all");
        window.panes_asked();
        assert!(!window.is_open(ROUTED));
        window.press_touched(ROUTED_ROW);
        assert!(window.is_open(ROUTED));
        assert!(!window.is_open(CALL));
        assert!(ROUTED_LINE.starts_with(window.at_the_top().trim_end()));
        assert_eq!(window.marked(), [ROUTED]);
        starts(window.touched_marked(), ROUTED_ROW);
        starts(window.touched_selected(), ROUTED_ROW);
        assert_eq!(window.focused().as_deref(), Some(LIST));
        assert_eq!(window.panes_asked(), []);
        // The File too, with the key.
        window.press(Key::ArrowLeft);
        window.press(Key::Enter);
        assert_eq!(window.at_the_top(), CALLS);
        starts(window.touched_marked(), CALLS_ROW);
    }

    /// The map goes to what the diff was led to since you saw it, once.
    #[test]
    fn the_map_goes_there_when_you_go_to_it_and_not_a_second_time() {
        let (_, _, mut window) = opened();
        window.press_touched(ROUTED_ROW);
        window.click(MAP);
        assert_eq!(window.here(), "claims_for_routed");
        assert_eq!(window.marked(), [ROUTED]);
        // Dragged, it stays there, though the diff is still at that Function (D-158).
        let before = window.written_on_map();
        let middle = window.part(Role::ListBox, MAP).center();
        window.drag(middle, middle + egui::vec2(60.0, 40.0));
        assert_eq!(window.marked(), [ROUTED]);
        let dragged = window.written_on_map();
        assert_ne!(dragged, before);
        window.click(BACK);
        window.click(MAP);
        assert_eq!(window.written_on_map(), dragged);
        // And so it does where you go to on the map.
        window.press(Key::Num0);
        let home = window.here();
        window.click(BACK);
        window.click(MAP);
        assert_eq!(window.here(), home);
    }

    #[test]
    fn on_the_way_back_the_row_of_what_the_map_led_to_is_selected() {
        let mut window = on_the_map(&with_tests().state());
        window.serve_diff_of(&with_tests());
        window.go_into("library Counterpoint");
        window.go_into("calls.rs");
        window.go_into("claims_for_routed");
        window.click(BACK);
        starts(window.touched_selected(), ROUTED_ROW);
        starts(window.touched_marked(), ROUTED_ROW);
    }

    /// It led the diff there itself, so it needn't go there again.
    #[test]
    fn the_map_stays_where_you_dragged_it_after_it_led_the_diff() {
        let (_, _, mut window) = opened();
        window.click(MAP);
        for thing in ["library Counterpoint", "calls.rs", "claims_for_routed"] {
            window.go_into(thing);
        }
        let middle = window.part(Role::ListBox, MAP).center();
        window.drag(middle, middle + egui::vec2(60.0, 40.0));
        let dragged = window.written_on_map();
        starts(window.marked().into_iter().next(), ROUTED);
        window.click(BACK);
        window.click(MAP);
        assert_eq!(window.written_on_map(), dragged);
    }
}

mod from_the_diff {
    use super::*;

    #[test]
    fn next_change_marks_and_selects_its_row_and_the_focus_stays() {
        let (_, _, mut window) = opened();
        // Its row comes back although you closed what it is in.
        window.press_touched(PACKAGE);
        assert!(!window.touched_rows().iter().any(|row| row == CALL_ROW));
        window.tab_to("Next change");
        window.press(Key::Space);
        starts(window.touched_marked(), CALL_ROW);
        starts(window.touched_selected(), CALL_ROW);
        assert_eq!(window.focused().as_deref(), Some("Next change"));
        window.press(Key::Space);
        starts(window.touched_marked(), ROUTED_ROW);
    }

    /// Neither a Function of a File of tests nor lines outside one have a row, so it is their File's.
    #[test]
    fn next_change_in_a_file_of_tests_marks_the_file() {
        let (making, state, mut window) = opened();
        window.answer(|shell, _| shell.update(after(&state, move_to(2))));
        window.serve_diff_of(&making);
        let its = TESTS_ROW.replace("in step 2", "in this step");
        let mut led_to = Vec::new();
        for _ in 0..20 {
            window.click("Next change");
            let marked = window.marked();
            if marked
                .iter()
                .any(|name| name.contains(ADDED) || name.contains(EDITED))
            {
                starts(window.touched_marked(), &its);
                led_to.extend(marked);
            }
        }
        led_to.sort();
        led_to.dedup();
        assert_eq!(led_to.len(), 2, "{led_to:?}");
    }
}

mod go_to_step {
    use super::*;

    const OTHER_PACKAGE: &str = "package counterpoint-wasm";

    #[test]
    fn it_moves_the_marker_and_then_brings_the_lines_and_the_row_stays_selected() {
        let (making, state, mut window) = on_the_tests();
        assert_eq!(window.marked(), Vec::<String>::new());
        window.panes_asked();
        window.click(GO);
        let walk = PaneAsk::Walk(state.id().clone(), move_to(2));
        assert_eq!(window.panes_asked(), [walk]);
        starts(window.touched_selected(), TESTS_ROW);
        assert_eq!(window.touched_marked(), None);
        window.answer(|shell, notes| {
            shell.answered(notes.last(), Ok(()));
            shell.update(after(&state, move_to(2)));
        });
        window.serve_diff_of(&making);
        let its = TESTS_ROW.replace("in step 2", "in this step");
        starts(window.touched_selected(), &its);
        starts(window.touched_marked(), &its);
        assert!(window.marked()[0].contains(TESTS), "{:?}", window.marked());
        assert!(!window.buttons().iter().any(|name| name == GO));
    }

    /// The one that you chose last is selected again (D-117), as its lines come only now.
    #[test]
    fn its_row_is_selected_again_when_you_selected_a_package_meanwhile() {
        let (_, state, mut window) = on_the_tests();
        window.click(GO);
        window.press_touched(OTHER_PACKAGE);
        starts(window.touched_selected(), OTHER_PACKAGE);
        window.answer(|shell, notes| {
            shell.answered(notes.last(), Ok(()));
            shell.update(after(&state, move_to(2)));
        });
        let its = TESTS_ROW.replace("in step 2", "in this step");
        starts(window.touched_selected(), &its);
        starts(window.touched_marked(), &its);
    }

    /// Only a move brings back the row that the diff was led to, not each news of the Pull request.
    #[test]
    fn the_row_that_you_selected_since_stays_when_nothing_moved() {
        let (_, state, mut window) = opened();
        window.press_touched(ROUTED_ROW);
        window.press(Key::ArrowUp);
        starts(window.touched_selected(), CALL_ROW);
        window.answer(|shell, _| shell.update(state.clone()));
        starts(window.touched_selected(), CALL_ROW);
        starts(window.touched_marked(), ROUTED_ROW);
    }

    #[test]
    fn refused_the_row_stays_selected_and_the_list_where_it_is() {
        let (_, _, mut window) = on_the_tests();
        let before = window.touched_rows();
        window.click(GO);
        window.answer(|shell, notes| shell.answered(notes.last(), Err(CommandError::NotOpen)));
        assert_eq!(window.touched_rows(), before);
        starts(window.touched_selected(), TESTS_ROW);
        assert_eq!(window.touched_marked(), None);
        assert!(window.buttons().iter().any(|name| name == GO));
    }

    /// The Narrator goes on to a third Step before your move is seen.
    #[test]
    fn overtaken_by_the_narrator_it_leads_nowhere() {
        let (_, state, mut window) = on_the_tests();
        window.click(GO);
        window.answer(|shell, notes| {
            shell.answered(notes.last(), Ok(()));
            shell.update(after(&state, move_to(3)));
        });
        assert_eq!(window.touched_marked(), None);
        assert_eq!(window.marked(), Vec::<String>::new());
        // Only the last Step had opened its Package, so that is the nearest row that is there.
        starts(window.touched_selected(), PACKAGE);
    }

    /// Only another File or Function of the same Step takes the place of the first (D-117).
    #[test]
    fn a_second_one_of_that_step_is_gone_to_instead_while_the_marker_is_on_its_way() {
        let (making, state, mut window) = on_the_tests();
        // In another Package.
        for start in [OTHER_PACKAGE, "Tests, in step 2: 1 file, +3 −2"] {
            window.press_touched(start);
        }
        let second = "file tests/entry_points.rs, changed, +3 −2, in step 2";
        window.press_touched(TESTS_ROW);
        window.click(GO);
        window.press_touched(second);
        assert_eq!(window.touched_marked(), None);
        window.answer(|shell, notes| {
            shell.answered(notes.last(), Ok(()));
            shell.update(after(&state, move_to(2)));
        });
        window.serve_diff_of(&making);
        let its = second.replace("in step 2", "in this step");
        starts(window.touched_marked(), &its);
        starts(window.touched_selected(), &its);
    }

    /// The other half of that: what a third Step has is only selected.
    #[test]
    fn one_of_a_third_step_does_not_take_its_place() {
        let (making, state, mut window) = on_the_tests();
        window.click(GO);
        for start in ["package (root)", "Documents, in step 3", "file GLOSSARY.md"] {
            window.press_touched(start);
        }
        starts(window.touched_selected(), "file GLOSSARY.md");
        window.answer(|shell, notes| {
            shell.answered(notes.last(), Ok(()));
            shell.update(after(&state, move_to(2)));
        });
        window.serve_diff_of(&making);
        let its = TESTS_ROW.replace("in step 2", "in this step");
        starts(window.touched_marked(), &its);
        starts(window.touched_selected(), &its);
        assert!(window.marked()[0].contains(TESTS), "{:?}", window.marked());
    }

    /// You see the Marker on Step 2 and press at once, before the answer to `Next step` is there.
    /// It comes when the second command is on its way (D-200).
    #[test]
    fn an_answer_to_the_command_before_leaves_where_it_goes() {
        const IT: &str = "file GLOSSARY.md, changed, +1 −1, in step 3";
        for late in [Ok(()), Err(CommandError::NotOpen)] {
            let (making, state, mut window) = opened();
            window.click("Next step");
            let mut first = None;
            let on_2 = after(&state, move_to(2));
            window.answer(|shell, notes| {
                first = Some(notes.last());
                shell.update(on_2.clone());
            });
            for start in ["package (root)", "Documents, in step 3", "file GLOSSARY.md"] {
                window.press_touched(start);
            }
            window.click("Go to step 3");
            window.answer(|shell, _| {
                shell.answered(first.unwrap(), late);
                shell.update(on_2.clone());
            });
            assert!(!window.tells(&CommandError::NotOpen.to_string()));
            window.answer(|shell, notes| {
                shell.update(after(&on_2, move_to(3)));
                shell.answered(notes.last(), Ok(()));
            });
            window.serve_diff_of(&making);
            let its = IT.replace("in step 3", "in this step");
            assert_eq!(window.touched_marked().as_deref(), Some(its.as_str()));
        }
    }
}

mod both_ways {
    use super::*;

    /// What a row is called, without what happened and its Step.
    fn name(row: &str) -> &str {
        row.split(',').next().unwrap()
    }

    /// The row of this name, or none while what it is in is closed.
    fn row_of(window: &Window, its: &str) -> Option<String> {
        window
            .touched_rows()
            .into_iter()
            .find(|row| name(row) == its)
    }

    /// A long walk with all that leads from one to the other, in an order that nobody would think
    /// of. After each act the list has to say what the diff does.
    #[test]
    fn whatever_you_do_the_list_and_the_diff_agree() {
        let mut done = [0; 6];
        for seed in 1..=3_usize {
            let (making, mut state, mut window) = opened();
            // What the diff was last led to, as its row is called.
            let mut led_to: Option<String> = None;
            let mut current = 1;
            let mut chance = seed * 7;
            for turn in 0..70 {
                chance = chance * 1_103 % 65_537;
                let rows = window.touched_rows();
                let closed =
                    |row: &&String| row.starts_with("Code, ") || row.starts_with("Tests, ");
                // What another Step has is opened more often, or few of its rows would ever be there.
                let closed = rows.iter().find(closed).filter(|_| chance % 3 == 0);
                let any = &rows[chance / 7 % rows.len()];
                let pressed = closed.unwrap_or(any).clone();
                let is_lines = pressed.starts_with("file ") || pressed.starts_with("function ");
                let is_there = |row: &&String| {
                    let is_lines = row.starts_with("file ") || row.starts_with("function ");
                    is_lines && !row.ends_with(", in this step")
                };
                let there = rows.iter().find(is_there).cloned();
                let act = match chance % 7 {
                    0 => 0,
                    1 => 1,
                    2 => 2,
                    3 | 4 if there.is_some() => 3,
                    _ if is_lines && pressed.ends_with(", in this step") => 4,
                    _ => 5,
                };
                done[act] += 1;
                let why = format!("seed {seed}, turn {turn}, act {act}, {pressed}");
                let move_on = |window: &mut Window, to: u32, state: &mut PullRequestState| {
                    let next = after(state, move_to(to));
                    window.answer(|shell, notes| {
                        shell.answered(notes.last(), Ok(()));
                        shell.update(next.clone());
                    });
                    *state = next;
                    window.serve_diff_of(&making);
                };
                if act == 3 {
                    window.press_touched(there.as_ref().unwrap());
                }
                let selected = window.touched_selected();
                match act {
                    // The Narrator moves the Marker.
                    0 => {
                        let to = u32::try_from(chance / 7 % 3).unwrap() + 1;
                        if to != current {
                            move_on(&mut window, to, &mut state);
                            led_to = None;
                        }
                        current = to;
                    }
                    // The last change is open by itself, and there is none after it.
                    1 if window.is_disabled("Next change") => {}
                    1 => {
                        window.click("Next change");
                        let its = window.touched_marked().unwrap_or_else(|| panic!("{why}"));
                        assert!(its.ends_with(", in this step"), "{why}: {its}");
                        assert_eq!(window.touched_selected(), Some(its.clone()), "{why}");
                        led_to = Some(name(&its).to_owned());
                    }
                    2 => {
                        window.click(MAP);
                        assert!(is_map(&window), "{why}");
                        window.click(BACK);
                        // The way back leads to the row of what the diff was led to.
                        let expected = led_to.clone().or(selected.map(|row| name(&row).to_owned()));
                        let now = window.touched_selected();
                        assert_eq!(now.as_deref().map(name), expected.as_deref(), "{why}");
                    }
                    3 => {
                        let mut buttons = window.buttons().into_iter();
                        let go = buttons.find(|name| name.starts_with("Go to step")).unwrap();
                        let to = go.rsplit(' ').next().unwrap().parse().unwrap();
                        window.click(&go);
                        assert_eq!(window.touched_selected(), selected, "{why}");
                        move_on(&mut window, to, &mut state);
                        current = to;
                        led_to = selected.map(|row| name(&row).to_owned());
                        let now = window.touched_selected();
                        assert_eq!(now.as_deref().map(name), led_to.as_deref(), "{why}");
                    }
                    4 => {
                        window.press_touched(&pressed);
                        assert_eq!(window.touched_selected().as_ref(), Some(&pressed), "{why}");
                        led_to = Some(name(&pressed).to_owned());
                    }
                    _ => {
                        window.press_touched(&pressed);
                        let now = window.touched_selected();
                        assert_eq!(now.as_deref().map(name), Some(name(&pressed)), "{why}");
                    }
                }

                let marked = window.touched_marked();
                match &led_to {
                    None => {
                        assert_eq!(marked, None, "{why}");
                        assert_eq!(window.marked(), Vec::<String>::new(), "{why}");
                    }
                    Some(its) if row_of(&window, its).is_some() => {
                        assert_eq!(marked.as_deref().map(name), Some(its.as_str()), "{why}");
                    }
                    // Closed over, it is at something around it.
                    Some(_) => {
                        let is_around = marked.is_some_and(|row| {
                            row.starts_with("package ") || row.starts_with("file ")
                        });
                        assert!(is_around, "{why}");
                    }
                }
                if matches!(act, 1 | 3 | 4) && led_to.is_some() {
                    // The diff has the mark at the same one. A File of tests stands for what is in it.
                    let there = window.marked();
                    let its = led_to.as_deref().unwrap();
                    let short = its.split_once(' ').unwrap().1;
                    let is_in_it = its.starts_with("file tests/");
                    let is_there = there.iter().any(|name| name.contains(short));
                    assert!(
                        is_there || (is_in_it && !there.is_empty()),
                        "{why}: {there:?}"
                    );
                }
            }
        }
        assert!(done.iter().all(|times| *times > 4), "{done:?}");
    }
}
