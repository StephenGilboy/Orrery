//! The window with a Pull request open: its bar and its three panes together.

use std::collections::BTreeSet;
use std::sync::Arc;

use app::panels::{AskedLines, DiffAsk};
use core_rules::map::{BlockState, PackageState, PlateName, Scene};
use egui::accesskit::Role;
use egui::{Key, Modifiers};
use service::api::commands::CommandError;
use service::api::queries::ReadError;
use service::api::{Command, DiffGaps, PullRequestState};
use service::open::OpenedPullRequest;

use super::answers::{CALLS, Made, Making, pull_request_565};
use super::changes::{after, step, wanted};
use super::opening::{DIAGNOSTICS, PICK, ROW_128, ROW_129, pull_request, with_one_open};
use super::scenes;
use super::window::{PaneAsk, Window, commits, window_of};

/// What the map tells when the File of Step 1 is selected on it.
fn calls_on_map() -> Option<String> {
    let id = scenes::file_id(CALLS).to_string();
    let path = id.strip_prefix("file:")?;
    Some(format!("{path}, changed: code, in this step"))
}

/// #565 with its map.
pub fn state_565() -> PullRequestState {
    with_map(pull_request_565().state(), scenes::pull_request_565())
}

pub fn with_map(state: PullRequestState, scene: Scene) -> PullRequestState {
    let opened = OpenedPullRequest {
        scene,
        ..OpenedPullRequest::clone(&state.opened)
    };
    PullRequestState {
        opened: Arc::new(opened),
        ..state
    }
}

impl Window {
    /// Answers the diff of #565 that was asked for last.
    pub fn serve_diff(&mut self) {
        self.serve_diff_of(&pull_request_565());
    }

    /// The same for what this makes.
    pub fn serve_diff_of(&mut self, making: &Making) {
        let ask = match self.panes_asked().pop() {
            Some(PaneAsk::Diff(of, number)) => wanted(&of, number),
            Some(PaneAsk::Part(ask)) => ask,
            other => panic!("no diff is asked for: {other:?}"),
        };
        let diff = making.answer(&ask);
        self.answer(|shell, _| shell.read(&ask, Ok(diff)));
    }
}

/// The window with this open.
pub fn with(state: &PullRequestState) -> Window {
    let mut window = Window::with(commits(30));
    let asked = window.open_row(ROW_128);
    window.pull_request(asked, Ok(state.clone()));
    window
}

fn narrated(state: &PullRequestState, text: &str) -> PullRequestState {
    let narration = Command::SetNarration {
        step: state.walkthrough.marker(),
        text: text.to_owned(),
        annotations: vec![],
        by: "Claude".to_owned(),
    };
    after(state, narration)
}

#[test]
fn an_opened_pull_request_has_its_bar_and_its_three_panes_of_one_step() {
    let state = state_565();
    let mut window = with(&state);
    for told in [
        "polyphony",
        "PR #565",
        "aaaaaaa → bbbbbbb",
        "Signed claims are for one call",
    ] {
        assert!(window.tells(told), "{told}");
    }
    assert_eq!(window.buttons()[..2], [DIAGNOSTICS, PICK]);
    let id = state.id().clone();
    assert_eq!(window.panes_asked(), [PaneAsk::Diff(id.clone(), 1)]);
    let diff = pull_request_565().diff(1);
    window.answer(|shell, _| shell.read(&wanted(&id, 1), Ok(diff)));
    window.place_of("crates/counterpoint/src/calls.rs");
    assert_eq!(window.on_map(), calls_on_map());

    let text = "The claims carry the one scope that the called tool requires.";
    window.answer(|shell, _| shell.update(narrated(&state, text)));
    // As in `development/design/one-change-at-a-time.png`.
    window.tab_to("Map");
    window.press(Key::PageDown);
    window.press(Key::Space);
    assert!(window.tells("2 changes, 1 folded"));
    window.assert_matches_stored("window");
}

/// The widths of D-97.
#[test]
fn the_panes_share_a_window_of_any_width_and_all_its_height_below_the_bar() {
    for (width, steps, map) in [
        (1440.0, 420.0, 580.0),
        (2040.0, 420.0, 921.0),
        (1050.0, 420.0, 358.0),
        (1000.0, 400.0, 341.0),
        (1001.0, 400.0, 342.0),
        (500.0, 200.0, 171.0),
    ] {
        let mut window = with(&state_565());
        window.resize([width, 700.0]);
        let place = window.part(Role::ListBox, "Map");
        assert_eq!(place.x_range(), egui::Rangef::new(steps, steps + map));
        assert_eq!(place.y_range(), egui::Rangef::new(60.0, 700.0));
        let place = window.part(Role::Group, "Diff of Step 1 of 3");
        assert_eq!(place.x_range(), egui::Rangef::new(steps + map, width));
        assert_eq!(place.y_range(), egui::Rangef::new(60.0, 700.0));
        assert!(window.part(Role::ListBox, "Steps").max.x <= steps);
    }
}

#[test]
fn the_bar_tells_what_there_is_room_for_and_the_buttons_stay_whole() {
    let mut window = with(&state_565());
    let mut told = Vec::new();
    for width in [1440.0, 630.0, 550.0, 250.0] {
        window.resize([width, 700.0]);
        let button = window.button(DIAGNOSTICS).rect();
        let last = window.button(PICK).rect();
        assert!(button.min.x >= 20.0 && button.max.x < last.min.x);
        assert!(last.max.x <= width - 20.0 || width < 300.0);
        let mut end = 0.0;
        let all = ["polyphony", "PR #565", "aaaaaaa → bbbbbbb"];
        let shown = all.into_iter().filter(|text| window.tells(text));
        let shown: Vec<_> = shown.collect();
        for text in &shown {
            let place = window.place_of(text);
            assert!(place.min.x >= end && (place.max.x < button.min.x || width < 300.0));
            end = place.max.x;
        }
        told.push(shown.len());
    }
    assert_eq!(told, [3, 2, 1, 1]);
}

#[test]
fn a_commit_without_a_number_has_no_tag() {
    let window = with(&pull_request("Written on main", 'b'));
    assert!(!window.told().iter().any(|told| told.starts_with("PR ")));
    let name = window.place_of("polyphony").max.x;
    assert_eq!(window.place_of("aaaaaaa → bbbbbbb").min.x, name + 14.0);
}

/// The window with #565 open in a Repository with a name of 1,200 letters, and that name.
fn with_a_long_name() -> (Window, String) {
    let mut window = Window::with(commits(30));
    let name = "wide".repeat(300);
    let folder = format!("/{name}");
    let asked = window.choose(&folder);
    window.repository(asked, &folder, Ok(()));
    let asked = window.list_asked();
    window.list(asked, Ok(commits(30)));
    let asked = window.open_row(ROW_129);
    window.pull_request(asked, Ok(state_565()));
    (window, name)
}

#[test]
fn a_repository_with_a_long_name_leaves_room_for_the_pull_request() {
    let (window, name) = with_a_long_name();
    let name = window.place_of(&name).max.x;
    let [tag, ids] = ["PR #565", "aaaaaaa → bbbbbbb"].map(|text| window.place_of(text));
    assert!(name < tag.min.x && tag.max.x < ids.min.x);
    assert!(ids.max.x < window.button(PICK).rect().min.x);
}

/// The ids and then the tag go in the first window in which the name would have less than 120.
#[test]
fn a_long_name_keeps_120_and_the_ids_and_the_tag_make_way() {
    let (mut window, _) = with_a_long_name();
    let all = ["PR #565", "aaaaaaa → bbbbbbb"];
    // The tag has 8 free at each side of its letters, and 14 is between any two things.
    let [tag, ids] = all.map(|text| window.place_of(text).width());
    for (last, others) in [
        (all[1], 16.0 + tag + 14.0 + ids + 14.0),
        (all[0], 16.0 + tag + 14.0),
    ] {
        let (mut without, mut whole) = (300, 1440);
        while whole - without > 1 {
            let width = (without + whole) / 2;
            window.resize([width as f32, 700.0]);
            if window.tells(last) {
                whole = width;
            } else {
                without = width;
            }
        }
        window.resize([whole as f32, 700.0]);
        let for_the_name = window.button(DIAGNOSTICS).rect().min.x - 14.0 - others - 20.0;
        assert!((120.0..121.0).contains(&for_the_name), "{for_the_name}");
    }
}

#[test]
fn what_has_the_focus_keeps_it_when_the_bar_tells_less() {
    let mut window = with(&state_565());
    for name in ["Understood", "Map", "Diff of Step 1 of 3", PICK] {
        window.tab_to(name);
        for (width, ids) in [(420.0, false), (1440.0, true)] {
            window.resize([width, 700.0]);
            assert_eq!(window.tells("aaaaaaa → bbbbbbb"), ids);
            assert_eq!(window.focused().as_deref(), Some(name));
        }
    }
}

mod walking {
    use super::*;

    #[test]
    fn the_map_follows_the_marker_whoever_moved_it() {
        let state = state_565();
        let mut window = with(&state);
        window.panes_asked();
        window.press(Key::ArrowRight);
        let id = state.id().clone();
        let command = Command::MoveMarker(step(2));
        assert_eq!(
            window.panes_asked(),
            [PaneAsk::Walk(id.clone(), command.clone())]
        );
        // Nothing moves before the answer.
        assert_eq!(window.on_map(), calls_on_map());
        let second = after(&state, command);
        window.answer(|shell, _| {
            shell.update(second.clone());
            shell.answered(&id, Ok(()));
        });
        let on_map = window.on_map().unwrap();
        assert!(on_map.ends_with("changed: tests, in this step"), "{on_map}");
        assert_eq!(window.panes_asked(), [PaneAsk::Diff(id.clone(), 2)]);

        // On the list too, so that you come back to where Claude went.
        window.click(PICK);
        window.answer(|shell, _| shell.update(after(&second, Command::MoveMarker(step(1)))));
        window.click("Back to #565");
        assert_eq!(window.on_map(), calls_on_map());
        assert_eq!(window.panes_asked(), [PaneAsk::Diff(id, 1)]);
    }

    #[test]
    fn one_that_opens_on_another_step_has_the_map_there_too() {
        let second = after(&state_565(), Command::MoveMarker(step(2)));
        let mut window = with(&second);
        let on_map = window.on_map().unwrap();
        assert!(on_map.ends_with("changed: tests, in this step"), "{on_map}");
        window.answer(|shell, _| shell.update(after(&second, Command::MoveMarker(step(1)))));
        assert_eq!(window.on_map(), calls_on_map());
    }

    #[test]
    fn a_narration_leaves_what_you_selected_on_the_map() {
        let state = state_565();
        let mut window = with(&state);
        window.tab_to("Map");
        window.press(Key::PageUp);
        let selected = window.on_map();
        assert_ne!(selected, calls_on_map());
        window.answer(|shell, _| shell.update(narrated(&state, "Here it is.")));
        assert!(window.tells("Here it is."));
        assert_eq!(window.on_map(), selected);
        assert_eq!(window.focused().as_deref(), Some("Map"));
    }

    #[test]
    fn a_refused_command_says_why_and_the_next_one_is_sent() {
        let state = state_565();
        let mut window = with(&state);
        window.panes_asked();
        window.press(Key::ArrowRight);
        window.press(Key::ArrowRight);
        assert_eq!(window.panes_asked().len(), 1);
        window.answer(|shell, _| shell.answered(state.id(), Err(CommandError::NotOpen)));
        assert!(window.tells(&CommandError::NotOpen.to_string()));
        window.press(Key::ArrowRight);
        assert_eq!(window.panes_asked().len(), 1);
    }

    #[test]
    fn a_state_of_another_pull_request_changes_nothing() {
        let state = state_565();
        let mut window = with(&state);
        let mut other = pull_request_565();
        other.head = 'c';
        other.title = "Another (#566)".to_owned();
        let other = with_map(other.state(), scenes::pull_request_565());
        let before = (window.told(), window.on_map());
        window.answer(|shell, _| {
            shell.update(after(&other, Command::MoveMarker(step(2))));
            shell.read(&wanted(other.id(), 1), Err(ReadError::NotOpen));
            shell.answered(other.id(), Err(CommandError::NotOpen));
        });
        assert_eq!((window.told(), window.on_map()), before);
    }

    /// Goes with the arrows to the first Block of this Plate that says so.
    fn select(window: &mut Window, plate: Key, times: usize, words: &str) {
        window.tab_to("Map");
        for _ in 0..times {
            window.press(plate);
        }
        for _ in 0..8 {
            for _ in 0..5 {
                window.press(Key::ArrowLeft);
            }
            for _ in 0..5 {
                if window.on_map().unwrap().contains(words) {
                    return;
                }
                window.press(Key::ArrowRight);
            }
            window.press(Key::ArrowDown);
        }
        panic!("no Block says {words}");
    }

    #[test]
    fn return_on_the_block_of_a_file_moves_the_marker_to_its_step() {
        let first = state_565();
        let last = after(&first, Command::MoveMarker(step(3)));
        for (state, words, to) in [
            (&first, "changed: tests", 2),
            (&first, "changed: paper trail", 3),
            (&last, "changed: tests", 2),
            (&last, "changed: code", 1),
        ] {
            let mut window = with(state);
            window.panes_asked();
            select(&mut window, Key::PageDown, 0, words);
            let selected = window.on_map().unwrap();
            window.press(Key::Enter);
            let id = state.id().clone();
            let command = Command::MoveMarker(step(to));
            let asked = window.panes_asked();
            assert_eq!(asked, [PaneAsk::Walk(id.clone(), command.clone())]);
            assert_eq!(window.asked(), []);

            // The File that you chose stays selected, also if it isn't the first of its Step.
            window.answer(|shell, _| {
                shell.update(after(state, command));
                shell.answered(&id, Ok(()));
            });
            assert_eq!(window.on_map(), Some(format!("{selected}, in this step")));
            assert_eq!(window.focused().as_deref(), Some("Map"));
            assert!(window.tells(&format!("Step {to} of 3")));
        }
    }

    #[test]
    fn a_double_click_on_the_block_of_a_file_moves_the_marker_too() {
        let state = state_565();
        let mut window = with(&state);
        window.panes_asked();
        let at = window.click_on_map(".test.ts, changed: tests");
        window.click_at(at);
        assert_eq!(window.panes_asked(), []);
        window.click_at(at);
        let command = Command::MoveMarker(step(2));
        let asked = window.panes_asked();
        assert_eq!(asked, [PaneAsk::Walk(state.id().clone(), command)]);
    }

    #[test]
    fn return_on_what_is_in_the_current_step_or_on_a_package_asks_for_nothing() {
        for (plate, words) in [
            (None, ", in this step"),
            (Some(Key::PageUp), "changed: tests"),
            (Some(Key::PageDown), "its code changed, in this step"),
        ] {
            let mut window = with(&state_565());
            window.panes_asked();
            let times = usize::from(plate.is_some());
            select(&mut window, plate.unwrap_or(Key::PageUp), times, words);
            window.press(Key::Enter);
            assert_eq!(
                (window.asked(), window.panes_asked()),
                (vec![], vec![]),
                "{words}"
            );
        }
    }

    #[test]
    fn return_on_a_file_waits_for_the_command_before_it_as_every_other_way_to_walk_does() {
        let mut window = with(&state_565());
        window.press(Key::ArrowRight);
        window.panes_asked();
        select(&mut window, Key::PageDown, 0, "changed: paper trail");
        window.press(Key::Enter);
        assert_eq!(window.panes_asked(), []);
    }

    #[test]
    fn answers_before_any_pull_request_is_open_are_dropped() {
        let mut window = Window::with(commits(3));
        let state = state_565();
        window.answer(|shell, _| {
            shell.update(state.clone());
            shell.answered(state.id(), Ok(()));
            shell.read(&wanted(state.id(), 1), Err(ReadError::NotOpen));
        });
        assert_eq!(window.rows().len(), 3);
    }
}

#[test]
fn tab_goes_from_the_steps_to_the_map_the_diff_and_the_bar() {
    let mut window = with(&state_565());
    let mut stops = Vec::new();
    for _ in 0..16 {
        stops.push(window.focused().unwrap());
        window.press(Key::Tab);
    }
    let expected = [
        "Steps",
        "Copy the message",
        "Back",
        "Next step",
        "Understood",
        "Map",
        "Diff of Step 1 of 3",
        "Fold all",
        "Unfold all",
        "Previous change",
        "Next change",
        "Whole file",
        DIAGNOSTICS,
        PICK,
        "About this pull request",
        "Steps",
    ];
    assert_eq!(stops, expected);
}

/// The narrowest window in which everything has its place.
#[test]
fn two_packages_with_a_scope_can_be_told_apart_in_a_window_820_wide() {
    let packages = ["motif-antiphon", "motif-fugue"];
    let files = packages.map(|name| Made::counted(&format!("{name}/src/lib.ts"), 14, 10));
    let making = Making {
        packages: packages
            .map(|name| (name.to_owned(), format!("@polyphony/{name}")))
            .into(),
        ..Making::of(files.into())
    };
    let understood = |state, number| after(&state, Command::SetUnderstood(step(number)));
    let mut window = with(&understood(understood(making.state(), 1), 2));
    window.resize([820.0, 900.0]);
    let list = window.part(Role::ListBox, "Steps");
    let drawn: Vec<_> = window
        .drawn()
        .into_iter()
        .filter(|(_, place, _)| list.contains_rect(*place))
        .collect();
    for name in packages {
        let is_it = |(text, _, _): &&(String, _, _)| text.starts_with('…') && text.ends_with(name);
        assert_eq!(drawn.iter().filter(is_it).count(), 1, "{name}: {drawn:?}");
    }
    for whole in ["✓ understood", "1 file, +10 −14"] {
        let count = drawn.iter().filter(|(text, _, _)| text == whole).count();
        assert_eq!(count, 2, "{whole}: {drawn:?}");
    }
    for (at, (text, place, _)) in drawn.iter().enumerate() {
        let mut others = drawn[at + 1..].iter();
        assert!(
            !others.any(|(_, other, _)| other.intersects(place.shrink(0.5))),
            "{text}"
        );
    }
}

/// Below the smallest window, where nothing but the words before the counts can give way.
#[test]
fn in_a_pane_too_narrow_for_both_the_counts_stay_whole_and_the_title_before_them_is_cut() {
    let mut window = with(&state_565());
    window.resize([560.0, 900.0]);
    let list = window.part(Role::ListBox, "Steps");
    let drawn = window.drawn();
    let place = |wanted: fn(&str) -> bool| {
        let mut found = drawn.iter().filter(|(text, _, _)| wanted(text));
        found.next().unwrap_or_else(|| panic!("{drawn:?}")).1
    };
    let counts = place(|text| text == "1 file, +10 −14");
    let title = place(|text| text.starts_with("What"));
    assert!(list.contains_rect(counts), "{counts} in {list}");
    assert!(title.max.x <= counts.min.x, "{title} and {counts}");
}

/// The message can be read and copied without scrolling in the design's window, also with all that
/// may be said above it.
#[test]
fn the_message_and_its_button_are_in_view_in_pull_request_565() {
    let making = Making {
        gaps: DiffGaps {
            refused_changed: true,
            renames_cut_short: true,
        },
        ..pull_request_565()
    };
    let window = with(&with_map(making.state(), scenes::pull_request_565()));
    let button = window.part(Role::Button, "Copy the message");
    let buttons = window.part(Role::Button, "Next step");
    assert!(
        button.max.y + 20.0 < buttons.min.y,
        "{button} and {buttons}"
    );
}

mod one_change {
    use super::*;

    const CALL: &str = "function claims_for_call, only the comment above it changed, +7 −6";
    const ROUTED: &str = "function claims_for_routed, its code changed, +3 −8";
    const CALL_ON_MAP: &str = "claims_for_call, only the comment above it changed, in this step";
    const ROUTED_ON_MAP: &str = "claims_for_routed, its code changed, in this step";

    /// #565 with its diff, and the focus on `claims_for_call` on the map.
    fn on_call() -> Window {
        let mut window = with(&state_565());
        window.serve_diff();
        window.tab_to("Map");
        window.press(Key::PageDown);
        assert_eq!(window.on_map().as_deref(), Some(CALL_ON_MAP));
        window
    }

    /// Both panes say the same of the two changes: whether each is open.
    fn assert_open(window: &Window, [call, routed]: [bool; 2]) {
        let map = [(CALL_ON_MAP, call), (ROUTED_ON_MAP, routed)];
        for (words, is_open) in map {
            let folded = words.replace(", in this step", ", folded, in this step");
            assert_eq!(window.map_tells(words), is_open, "{words}");
            assert_eq!(window.map_tells(&folded), !is_open, "{words}");
        }
        assert_eq!(
            [CALL, ROUTED].map(|name| window.is_open(name)),
            [call, routed]
        );
    }

    #[test]
    fn space_on_a_function_folds_its_change_in_both_panes_and_the_same_again_opens_it() {
        let mut window = on_call();
        window.press(Key::Space);
        assert_open(&window, [false, true]);
        // The bar names the one that is left, before its lines are there.
        assert!(
            window.tells("function claims_for_routed") && !window.tells("function claims_for_call")
        );
        // The lines of both are there already.
        assert_eq!(window.panes_asked(), []);
        window.press(Key::ArrowRight);
        window.press(Key::Space);
        assert_open(&window, [false, false]);
        window.press(Key::Space);
        window.press(Key::ArrowLeft);
        window.press(Key::Space);
        assert_open(&window, [true, true]);
        assert_eq!(window.asked(), []);
    }

    #[test]
    fn an_arrow_or_a_button_of_the_bar_folds_it_on_the_map_too() {
        let mut window = on_call();
        window.click("Next change");
        assert_open(&window, [true, false]);
        window.press(Key::Space);
        assert_open(&window, [false, true]);
        // Past `Whole file` and the arrow of the File.
        for _ in 0..3 {
            window.press(Key::Tab);
        }
        window.press(Key::Space);
        assert_open(&window, [true, true]);
        // With the File both are.
        window.press_with(Modifiers::SHIFT, Key::Tab);
        window.press(Key::Space);
        for words in [CALL_ON_MAP, ROUTED_ON_MAP] {
            let folded = words.replace(", in this step", ", folded, in this step");
            assert!(window.map_tells(&folded) && !window.map_tells(words));
        }
        // Space on the map opens one and its File, and the other is open with it.
        window.tab_to("Map");
        window.press(Key::Space);
        assert_open(&window, [true, true]);
    }

    #[test]
    fn two_presses_in_one_frame_change_nothing_and_ask_for_nothing() {
        let mut window = on_call();
        window.panes_asked();
        window.press_at_once(&[Key::Space, Key::Space]);
        assert_open(&window, [true, true]);
        assert_eq!(window.panes_asked(), []);
    }

    #[test]
    fn after_a_press_both_panes_agree_in_the_next_frame_and_then_nothing_more_is_drawn() {
        let mut window = on_call();
        let before = window.frames();
        window.press_at_once(&[Key::Space]);
        assert_open(&window, [false, true]);
        assert!(
            window.frames() - before <= 3,
            "{}",
            window.frames() - before
        );
    }

    #[test]
    fn space_on_what_is_no_change_of_this_step_does_nothing() {
        let mut window = on_call();
        window.panes_asked();
        // A test of Step 2, the File of this one and its Package.
        window.press(Key::ArrowDown);
        let of_another_step = window.on_map().unwrap();
        assert!(of_another_step.ends_with(", test"), "{of_another_step}");
        window.press(Key::Space);
        for _ in 0..2 {
            window.press(Key::PageUp);
            window.press(Key::Space);
        }
        assert_open(&window, [true, true]);
        assert_eq!(window.panes_asked(), []);
    }

    /// Nor does it change where the diff is about to go.
    #[test]
    fn space_on_what_is_no_change_of_this_step_leaves_the_diff_on_its_way_to_a_change() {
        for (goes_astray, fails) in [(false, false), (true, false), (false, true), (true, true)] {
            let mut window = on_call();
            // So low that not all of a change fits.
            window.resize([1440.0, 420.0]);
            // With the whole File each choice is read anew.
            window.tab_to("Whole file");
            window.press(Key::Space);
            window.serve_diff();
            window.click("Previous change");
            window.tab_to("Map");
            if fails {
                let asked = window.panes_asked();
                let [PaneAsk::Part(ask)] = asked.as_slice() else {
                    panic!("one diff is asked for: {asked:?}")
                };
                let ask = ask.clone();
                window.answer(move |shell, _| shell.read(&ask, Err(ReadError::NotOpen)));
            }
            // `Previous change` selected its Block.
            assert_eq!(window.on_map().as_deref(), Some(ROUTED_ON_MAP));
            if goes_astray {
                window.press(Key::ArrowDown);
                assert!(!window.on_map().unwrap().ends_with(", in this step"));
                window.press(Key::Space);
            }
            if fails {
                window.click("Try again");
            }
            window.serve_diff();
            // The diff starts at the change, below the path.
            assert!(!window.draws(CALLS), "{goes_astray}, {fails}");
        }
    }

    #[test]
    fn the_only_change_of_a_step_is_folded_on_the_map_too() {
        let rows = ["-    old", "+    new"];
        let rows = [&[" fn claims_for_call() {"][..], &rows, &[" }"]].concat();
        let calls = Made::new(CALLS, 20, &[(5, &rows)]);
        let calls = calls.function("claims_for_call", "fn claims_for_call() {");
        let state = Making::of(vec![calls]).state();
        let mut window = with(&with_map(state, scenes::pull_request_565()));
        window.panes_asked();
        window.tab_to("Map");
        window.press(Key::PageDown);
        assert_eq!(window.on_map().as_deref(), Some(CALL_ON_MAP));
        window.press(Key::Space);
        let folded = CALL_ON_MAP.replace(", in this", ", folded, in this");
        assert!(window.map_tells(&folded) && !window.map_tells(CALL_ON_MAP));
        assert!(window.tells("1 change, folded"));
        window.press(Key::Space);
        assert!(window.map_tells(CALL_ON_MAP));
        assert_eq!(window.panes_asked(), []);
    }

    #[test]
    fn on_another_step_everything_is_open_in_both_panes() {
        let state = state_565();
        let mut window = on_call();
        window.press(Key::Space);
        window.answer(|shell, _| {
            shell.update(after(&state, Command::MoveMarker(step(2))));
        });
        window.answer(|shell, _| shell.update(state.clone()));
        window.serve_diff();
        assert_open(&window, [true, true]);
    }

    #[test]
    fn a_narration_and_the_way_to_the_list_and_back_leave_it_as_it_is() {
        let mut window = on_call();
        window.press(Key::Space);
        window.answer(|shell, _| shell.update(narrated(&state_565(), "Here it is.")));
        assert_open(&window, [false, true]);
        window.click(PICK);
        window.click("Back to #565");
        assert_open(&window, [false, true]);
        // Opened again it shows everything.
        window.click(PICK);
        let asked = window.open_row(ROW_128);
        window.pull_request(asked, Ok(state_565()));
        window.serve_diff();
        assert_open(&window, [true, true]);
    }
}

#[test]
fn you_come_back_to_the_panes_as_you_left_them_with_the_focus_on_the_steps() {
    let mut window = with(&state_565());
    window.panes_asked();
    window.tab_to("Map");
    window.press(Key::PageUp);
    let selected = window.on_map();
    window.click(PICK);
    window.click("Back to #565");
    assert!(window.is_on("#565"));
    assert_eq!(window.on_map(), selected);
    // The diff is still there.
    assert_eq!(window.panes_asked(), []);
}

#[test]
fn one_that_took_the_place_of_another_has_its_own_panes() {
    let mut window = with_one_open();
    window.panes_asked();
    let asked = window.open_row(ROW_129);
    window.press(Key::Escape);
    window.click("Back to #128");
    window.tab_to("Map");
    let mut making = Making::of(vec![Made::counted("src/other.rs", 1, 2)]);
    making.title = "Other (#129)".to_owned();
    making.head = 'c';
    let state = making.state();
    window.pull_request(asked, Ok(state.clone()));
    assert!(window.is_on("#129") && window.tells("Other"));
    assert!(window.tells("aaaaaaa → ccccccc"));
    assert_eq!(
        window.panes_asked().last(),
        Some(&PaneAsk::Diff(state.id().clone(), 1))
    );
}

/// Whole file is about how you read, and not about one Pull request. How far you scrolled is.
#[test]
fn whole_file_stays_on_in_another_pull_request_and_its_diff_starts_at_the_top() {
    let long = Making::of(vec![Made::counted("src/long.rs", 1, 200)]);
    let mut window = with(&long.state());
    let whole = AskedLines::WholeFile {
        folded: BTreeSet::new(),
    };
    let lines = |window: &mut Window| -> Vec<AskedLines> {
        let asked = window.panes_asked().into_iter();
        let lines = asked.filter_map(|ask| match ask {
            PaneAsk::Diff(..) => Some(AskedLines::ByChange),
            PaneAsk::Part(ask) => Some(ask.lines),
            PaneAsk::Walk(..) => None,
        });
        lines.collect()
    };
    let answer = |window: &mut Window, making: &Making| {
        let (id, diff) = (making.state().id().clone(), making.diff(1));
        for lines in [AskedLines::ByChange, whole.clone()] {
            let asked = DiffAsk {
                lines,
                ..wanted(&id, 1)
            };
            let diff = diff.clone();
            window.answer(move |shell, _| shell.read(&asked, Ok(diff)));
        }
    };
    assert_eq!(lines(&mut window), [AskedLines::ByChange]);
    answer(&mut window, &long);
    window.tab_to("Whole file");
    window.press(Key::Space);
    window.press(Key::PageDown);
    assert_eq!(lines(&mut window), std::slice::from_ref(&whole));
    answer(&mut window, &long);
    assert!(!window.draws("src/long.rs"));

    window.click(PICK);
    let asked = window.open_row(ROW_129);
    let mut other = Making::of(vec![Made::counted("src/other.rs", 1, 200)]);
    other.head = 'c';
    window.pull_request(asked, Ok(other.state()));
    assert_eq!(lines(&mut window), std::slice::from_ref(&whole));
    answer(&mut window, &other);
    assert!(window.is_whole_file());
    assert!(window.draws("src/other.rs"));
}

#[test]
fn a_window_of_any_size_draws_whatever_the_map_holds() {
    let untouched = BlockState::Package(PackageState::Untouched);
    let maps = [
        scenes::pull_request_565(),
        scenes::crowd(40, 60, 90),
        scenes::one_block(untouched),
        scenes::empty_sheets(&[PlateName::Files]),
    ];
    for map in maps {
        let state = with_map(pull_request_565().state(), map);
        let mut window = window_of([1440.0, 900.0]);
        window.open_with(commits(30));
        let asked = window.open_row(ROW_128);
        window.pull_request(asked, Ok(state.clone()));
        let diff = pull_request_565().diff(1);
        window.answer(|shell, _| {
            shell.update(narrated(&state, "Here it is."));
            shell.read(&wanted(state.id(), 1), Ok(diff));
        });
        for size in [[1.0, 1.0], [40.0, 300.0], [300.0, 40.0], [500.0, 400.0]] {
            window.resize(size);
            window.press(Key::Tab);
        }
    }
}
