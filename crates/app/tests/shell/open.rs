//! The window with a Pull request open: its bar and its three panes together.

use std::collections::BTreeSet;
use std::sync::Arc;

use app::panels::{AskedLines, DiffAsk};
use core_rules::world::{Changed, World};
use egui::Key;
use egui::accesskit::Role;
use service::api::commands::CommandError;
use service::api::queries::ReadError;
use service::api::{Command, DiffGaps, PullRequestState};
use service::open::OpenedPullRequest;

use super::answers::{CALLS, CALLS_TOLD, Made, Making, pull_request_565};
use super::changes::{after, step, wanted};
use super::opening::{DIAGNOSTICS, PICK, ROW_128, ROW_129, pull_request, with_one_open};
use super::window::{PaneAsk, Window, commits, window_of};
use super::worlds::{self, Edit, MadeFile, world_of};

/// What the map says in front of all of it.
const THE_SYSTEM: &str = "You are in polyphony";

/// #565 with its map.
pub fn state_565() -> PullRequestState {
    pull_request_565().state()
}

/// The same with another map.
fn with_world(state: PullRequestState, world: World) -> PullRequestState {
    let opened = OpenedPullRequest {
        world: Arc::new(world),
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
        self.answer(|shell, _| {
            shell.read(&ask, Ok(diff));
        });
    }
}

/// The list of what was touched (D-181).
pub const LIST: &str = "What this pull request touched";

/// The window with this open.
pub fn with(state: &PullRequestState) -> Window {
    let mut window = Window::with(commits(30));
    let asked = window.open_row(ROW_128);
    window.pull_request(asked, Ok(state.clone()));
    window
}

/// The same with the map in the place of the list.
pub fn on_the_map(state: &PullRequestState) -> Window {
    let mut window = with(state);
    window.click("Map");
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
    let mut window = on_the_map(&state);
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
    window.answer(|shell, _| {
        shell.read(&wanted(&id, 1), Ok(diff));
    });
    window.place_of(CALLS);
    // The map has all of the System, with the Repository's name. Nothing is selected on it, and the
    // diff was led nowhere.
    assert_eq!(
        (window.here(), window.on_map()),
        ("You are in polyphony".to_owned(), None)
    );
    assert_eq!(window.below().unwrap(), "polyphony, the whole system");
    assert_eq!(window.marked(), Vec::<String>::new());

    let text = "The claims carry the one scope that the called tool requires.";
    window.answer(|shell, _| shell.update(narrated(&state, text)));
    // As in `development/design/one-change-at-a-time.png`.
    window.go_into("library Counterpoint");
    window.go_into("calls.rs");
    window.focus("function claims_for_call, only the comment above it changed, +7 −6");
    window.press(Key::Space);
    assert!(window.tells("2 changes, 1 folded"));
    window.assert_matches_stored("map");
}

/// The widths of D-97.
#[test]
fn the_panes_share_a_window_of_any_width_and_all_its_height_below_the_bar() {
    // Where the way to the map has no room beside the two buttons it takes another row.
    for (width, steps, map, top) in [
        (1440.0, 420.0, 580.0, 100.0),
        (2040.0, 420.0, 921.0, 100.0),
        (1050.0, 420.0, 358.0, 100.0),
        (1000.0, 400.0, 341.0, 132.0),
        (1001.0, 400.0, 342.0, 132.0),
        (500.0, 200.0, 171.0, 132.0),
    ] {
        let mut window = on_the_map(&state_565());
        window.resize([width, 700.0]);
        let place = window.part(Role::ListBox, "Map");
        assert_eq!(place.x_range(), egui::Rangef::new(steps, steps + map));
        // Below the way there and above the words for one thing.
        assert_eq!(place.y_range(), egui::Rangef::new(top, 603.0));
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

    /// The map says for each thing of the System whether it changed in the Step that you are in.
    fn assert_on(window: &Window, number: usize) {
        let expected = [
            [
                "library Counterpoint, changed, in this step",
                "root, changed, in step 3",
            ],
            [
                "library Counterpoint, changed, in this step",
                "root, changed, in step 3",
            ],
            [
                "library Counterpoint, changed, in steps 1 and 2",
                "root, changed, in this step",
            ],
        ];
        assert_eq!(window.things(), expected[number - 1]);
    }

    #[test]
    fn the_map_follows_the_marker_whoever_moved_it() {
        let state = state_565();
        let mut window = on_the_map(&state);
        window.panes_asked();
        assert_on(&window, 1);
        window.tab_to("Steps");
        window.press(Key::ArrowRight);
        let id = state.id().clone();
        let command = Command::MoveMarker(step(2));
        assert_eq!(
            window.panes_asked(),
            [PaneAsk::Walk(id.clone(), command.clone())]
        );
        // Nothing changes before the answer.
        assert_on(&window, 1);
        let second = after(&state, command);
        window.answer(|shell, notes| {
            shell.update(second.clone());
            shell.answered(notes.last(), Ok(()));
        });
        assert_on(&window, 2);
        assert_eq!(window.panes_asked(), [PaneAsk::Diff(id.clone(), 2)]);

        // On the list too, so that you come back to where Claude went.
        window.click(PICK);
        window.answer(|shell, _| shell.update(after(&second, Command::MoveMarker(step(3)))));
        window.click("Back to #565");
        assert_on(&window, 3);
        assert_eq!(window.panes_asked(), [PaneAsk::Diff(id, 3)]);
    }

    #[test]
    fn one_that_opens_on_another_step_has_the_map_there_too() {
        let third = after(&state_565(), Command::MoveMarker(step(3)));
        let mut window = on_the_map(&third);
        assert_on(&window, 3);
        assert_eq!(
            (window.here(), window.on_map()),
            (THE_SYSTEM.to_owned(), None)
        );
        window.answer(|shell, _| shell.update(after(&third, Command::MoveMarker(step(1)))));
        assert_on(&window, 1);
    }

    /// Where the map is and what is selected on it are yours, whoever moves the Marker (D-158).
    #[test]
    fn where_you_are_on_the_map_and_what_you_selected_stays() {
        let state = state_565();
        let mut window = on_the_map(&state);
        window.go_into("library Counterpoint");
        window.select("calls_behaviour.rs");
        let told = |window: &Window| {
            let selected = window.on_map().unwrap();
            let name = selected.split(',').next().unwrap().to_owned();
            (window.here(), name, window.at_thing("calls.rs"))
        };
        let before = told(&window);
        assert_eq!(before.0, "Counterpoint");
        window.answer(|shell, _| shell.update(narrated(&state, "Here it is.")));
        assert!(window.tells("Here it is."));
        assert_eq!(told(&window), before);
        assert_eq!(window.focused().as_deref(), Some("Map"));
        for number in [2, 3, 1] {
            window.answer(|shell, _| {
                shell.update(after(&state, Command::MoveMarker(step(number))));
            });
            assert_eq!(told(&window), before, "{number}");
        }
    }

    /// So does a move of the map: it goes on as without the Marker's.
    #[test]
    fn a_move_goes_on_while_the_marker_moves() {
        let state = state_565();
        let [mut alone, mut window] = [(); 2].map(|()| {
            let mut window = Window::with(commits(30));
            window.moves_less(false);
            let asked = window.open_row(ROW_128);
            window.pull_request(asked, Ok(state.clone()));
            window.click("Map");
            let at = window.at_thing("library Counterpoint");
            window.click_at(at);
            for _ in 0..12 {
                window.frame([]);
            }
            window
        });
        // What is written on the map but the numbers of the Steps, which change their colour only.
        let names = |window: &Window| {
            let mut written = window.written_on_map();
            written.retain(|(text, _)| text.parse::<u32>().is_err());
            written
        };
        let before = names(&window);
        window.answer_undrawn(|shell, _| {
            shell.update(after(&state, Command::MoveMarker(step(2))));
        });
        for _ in 0..12 {
            alone.frame([]);
            window.frame([]);
            assert_eq!(names(&window), names(&alone));
        }
        assert_ne!(names(&window), before, "it is still on its way");
        assert!(window.tells("Step 2 of 3"));
    }

    #[test]
    fn a_refused_command_says_why_and_the_next_one_is_sent() {
        let state = state_565();
        let mut window = with(&state);
        window.panes_asked();
        window.press(Key::ArrowRight);
        window.press(Key::ArrowRight);
        assert_eq!(window.panes_asked().len(), 1);
        window.answer(|shell, notes| shell.answered(notes.last(), Err(CommandError::NotOpen)));
        assert!(window.tells(&CommandError::NotOpen.to_string()));
        window.press(Key::ArrowRight);
        assert_eq!(window.panes_asked().len(), 1);
    }

    #[test]
    fn a_state_of_another_pull_request_changes_nothing() {
        let state = state_565();
        let mut window = on_the_map(&state);
        let mut other = pull_request_565();
        other.head = 'c';
        other.title = "Another (#566)".to_owned();
        let other = other.state();
        let before = (window.told(), window.on_map());
        window.answer(|shell, notes| {
            shell.update(after(&other, Command::MoveMarker(step(2))));
            shell.read(&wanted(other.id(), 1), Err(ReadError::NotOpen));
            shell.answered(notes.last(), Err(CommandError::NotOpen));
        });
        assert_eq!((window.told(), window.on_map()), before);
    }

    #[test]
    fn answers_before_any_pull_request_is_open_are_dropped() {
        let mut window = Window::with(commits(3));
        let state = state_565();
        window.answer(|shell, notes| {
            shell.update(state.clone());
            shell.answered(notes.last(), Ok(()));
            shell.read(&wanted(state.id(), 1), Err(ReadError::NotOpen));
        });
        assert_eq!(window.rows().len(), 3);
    }
}

#[test]
fn tab_goes_from_the_steps_to_the_map_the_diff_and_the_bar() {
    let mut window = on_the_map(&state_565());
    window.tab_to("Steps");
    let mut stops = Vec::new();
    for _ in 0..20 {
        stops.push(window.focused().unwrap());
        window.press(Key::Tab);
    }
    let expected = [
        "Steps",
        "Copy the message",
        "Back",
        "Next step",
        "Understood",
        "What was touched",
        "polyphony",
        "Before",
        "After",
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
    let window = with(&making.state());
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
    const CALL_ON_MAP: &str =
        "function claims_for_call, only the comment above it changed, in this step";
    const ROUTED_ON_MAP: &str = "function claims_for_routed, its code changed, in this step";

    /// #565 with its diff, in the File of code, with `claims_for_call` selected.
    fn on_call() -> Window {
        let mut window = on_the_map(&state_565());
        window.serve_diff();
        window.go_into("library Counterpoint");
        window.go_into("calls.rs");
        window.select("claims_for_call");
        window
    }

    /// Both panes say the same of the two changes: whether each is open.
    fn assert_open(window: &Window, [call, routed]: [bool; 2]) {
        let things = window.things();
        for (words, is_open) in [(CALL_ON_MAP, call), (ROUTED_ON_MAP, routed)] {
            let folded = format!("{words}, folded");
            assert_eq!(things.iter().any(|it| it == words), is_open, "{things:?}");
            assert_eq!(things.contains(&folded), !is_open, "{things:?}");
        }
        assert_eq!(
            [CALL, ROUTED].map(|name| window.is_open(name)),
            [call, routed]
        );
    }

    #[test]
    fn space_on_a_function_folds_its_change_in_both_panes_and_the_same_again_opens_it() {
        let mut window = on_call();
        window.panes_asked();
        window.press(Key::Space);
        assert_open(&window, [false, true]);
        assert_eq!(window.below(), Some(format!("{CALL_ON_MAP}, folded")));
        // The bar names the one that is left, before its lines are there.
        assert!(
            window.tells("function claims_for_routed") && !window.tells("function claims_for_call")
        );
        // The lines of both are there already.
        assert_eq!(window.panes_asked(), []);
        window.select("claims_for_routed");
        window.press(Key::Space);
        assert_open(&window, [false, false]);
        window.press(Key::Space);
        window.select("claims_for_call");
        window.press(Key::Space);
        assert_open(&window, [true, true]);
        assert_eq!(window.asked(), []);
    }

    /// After a click nothing is selected, so it means the Function that you are in (D-158).
    #[test]
    fn it_does_so_in_a_function_too_and_there_the_map_stays() {
        let mut window = on_call();
        window.go_into("claims_for_routed");
        window.press(Key::Space);
        assert_eq!(window.here(), "claims_for_routed");
        assert_eq!(window.below(), Some(format!("{ROUTED_ON_MAP}, folded")));
        window.press(Key::Escape);
        assert_open(&window, [true, false]);
        // Return goes back in, which opens it.
        window.press(Key::Enter);
        assert_eq!(window.below().as_deref(), Some(ROUTED_ON_MAP));
        window.press(Key::Escape);
        assert_open(&window, [true, true]);
    }

    /// The File is grey with its last change, and so is the group with its last File.
    #[test]
    fn what_holds_nothing_else_of_the_step_is_folded_with_it() {
        let mut window = on_call();
        let file = "file of code crates/counterpoint/src/calls.rs, its code changed, in this step";
        let group = "library Counterpoint, changed, in this step";
        let said = |window: &mut Window| {
            window.press(Key::Escape);
            let file = window.below().unwrap();
            window.press(Key::Escape);
            let group = window.below().unwrap();
            window.press(Key::Enter);
            window.go_into("calls.rs");
            [file, group]
        };
        let is_folded = |all: &[String; 2]| all.each_ref().map(|it| it.contains(", folded"));
        window.press(Key::Space);
        let both = said(&mut window);
        assert!(
            both[0].starts_with(file) && both[1].starts_with(group),
            "{both:?}"
        );
        assert_eq!(is_folded(&both), [false, false]);
        // Going into the File opened nothing in it.
        assert_open(&window, [false, true]);
        window.select("claims_for_routed");
        window.press(Key::Space);
        // The lines outside every Function are the third change of nobody here.
        assert_eq!(is_folded(&said(&mut window)), [true, true]);
        window.select("claims_for_call");
        window.press(Key::Space);
        assert_eq!(is_folded(&said(&mut window)), [false, false]);
    }

    #[test]
    fn a_key_held_down_counts_once_and_two_presses_in_one_frame_change_nothing() {
        let mut window = on_call();
        window.panes_asked();
        window.hold(Key::Space, 9);
        assert_open(&window, [false, true]);
        window.press(Key::Space);
        window.press_at_once(&[Key::Space, Key::Space]);
        assert_open(&window, [true, true]);
        window.press_with(egui::Modifiers::COMMAND, Key::Space);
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
        // The File, the group and the System, each as the one you are in and as the selected one.
        for _ in 0..4 {
            window.press(Key::Escape);
            window.press(Key::Space);
        }
        window.press(Key::Num0);
        window.press(Key::Space);
        // A File of Step 2, selected and gone into.
        window.go_into("library Counterpoint");
        window.select("calls_behaviour.rs");
        assert!(window.on_map().unwrap().contains("in step 2"));
        window.press(Key::Space);
        window.press(Key::Enter);
        window.press(Key::Space);
        window.click("Counterpoint");
        window.go_into("calls.rs");
        assert_open(&window, [true, true]);
        assert_eq!(window.panes_asked(), []);
    }

    /// Only the map takes it: on a button it is a press on that.
    #[test]
    fn space_on_a_button_above_the_map_is_a_press_on_that_and_folds_nothing() {
        let mut window = on_call();
        window.go_into("claims_for_routed");
        window.tab_to("Before");
        window.press(Key::Space);
        window.tab_to("calls.rs");
        window.press(Key::Space);
        assert_eq!(window.here(), "calls.rs");
        assert_open(&window, [true, true]);
    }

    #[test]
    fn an_arrow_or_a_button_of_the_bar_folds_it_on_the_map_too() {
        let mut window = on_call();
        window.click("Next change");
        window.press(Key::Tab);
        window.click("calls.rs");
        assert_open(&window, [true, false]);
        window.focus(CALL);
        window.press(Key::Space);
        assert_open(&window, [false, false]);
        window.click("Unfold all");
        assert_open(&window, [true, true]);
        window.click("Fold all");
        assert_open(&window, [false, false]);
    }

    /// The number of folded changes stays the same, and the map still shows the other one.
    #[test]
    fn the_map_follows_when_one_change_is_folded_in_place_of_another() {
        let mut window = on_call();
        window.click("Next change");
        window.press(Key::Tab);
        window.click("calls.rs");
        assert_open(&window, [true, false]);
        window.click("Next change");
        window.click("calls.rs");
        assert_open(&window, [false, true]);
    }

    /// What a File holds counts as folded with it, and so does the File.
    #[test]
    fn the_arrow_of_the_file_folds_all_of_it_on_the_map() {
        let mut window = on_call();
        window.focus("file crates/counterpoint/src/calls.rs, +10 −14, the one you went to");
        window.press(Key::Space);
        let is_folded = |words: &String| words.ends_with(", in this step, folded");
        assert!(window.things().iter().filter(|it| is_folded(it)).count() == 2);
        window.press(Key::Tab);
        // On the map Space opens the File with the change.
        window.select("claims_for_call");
        window.press(Key::Space);
        assert_open(&window, [true, true]);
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
            if fails {
                let asked = window.panes_asked();
                let [PaneAsk::Part(ask)] = asked.as_slice() else {
                    panic!("one diff is asked for: {asked:?}")
                };
                let ask = ask.clone();
                window.answer(move |shell, _| {
                    shell.read(&ask, Err(ReadError::NotOpen));
                });
            }
            if goes_astray {
                window.tab_to("Map");
                window.click_at(window.part(Role::ListBox, "Map").center());
                window.press(Key::Num0);
                window.press(Key::Space);
            }
            if fails {
                window.click("Try again");
            }
            window.serve_diff();
            // The diff starts at the change, below the path.
            assert!(!window.tells(CALLS_TOLD), "{goes_astray}, {fails}");
        }
    }

    #[test]
    fn the_only_change_of_a_step_is_folded_on_the_map_too() {
        let rows = ["-    old", "+    new"];
        let rows = [&[" fn claims_for_call() {"][..], &rows, &[" }"]].concat();
        let calls = Made::new(CALLS, 20, &[(5, &rows)]);
        let calls = calls.function("claims_for_call", "fn claims_for_call() {");
        let state = with_world(
            Making::of(vec![calls]).state(),
            World::clone(&state_565().opened.world),
        );
        let mut window = on_the_map(&state);
        window.panes_asked();
        window.go_into("library Counterpoint");
        window.go_into("calls.rs");
        window.select("claims_for_call");
        let folded = format!("{CALL_ON_MAP}, folded");
        window.press(Key::Space);
        assert_eq!(window.on_map().as_ref(), Some(&folded));
        assert!(window.tells("1 change, folded"));
        window.press(Key::Space);
        assert_eq!(window.on_map().as_deref(), Some(CALL_ON_MAP));
        assert_eq!(window.panes_asked(), []);
    }

    /// Neither where you are nor what is selected changes with it.
    #[test]
    fn folding_selects_nothing_on_the_map() {
        let mut window = on_call();
        window.press(Key::Space);
        assert_eq!(window.on_map(), Some(format!("{CALL_ON_MAP}, folded")));
        window.click("Unfold all");
        assert_eq!(window.on_map().as_deref(), Some(CALL_ON_MAP));
        window.focus(ROUTED);
        window.press(Key::Space);
        assert_open(&window, [true, false]);
        assert_eq!(window.on_map().as_deref(), Some(CALL_ON_MAP));
        // In a Function nothing is selected, and it stays so.
        window.go_into("claims_for_routed");
        assert_eq!(window.on_map(), None);
        window.press(Key::Space);
        assert_eq!(
            (window.on_map(), window.here()),
            (None, "claims_for_routed".to_owned())
        );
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
        window.click("Map");
        window.go_into("library Counterpoint");
        window.go_into("calls.rs");
        assert_open(&window, [true, true]);
    }
}

#[test]
fn you_come_back_to_the_panes_as_you_left_them_with_the_focus_on_the_steps() {
    let mut window = on_the_map(&state_565());
    window.panes_asked();
    window.go_into("library Counterpoint");
    window.select("calls.rs");
    let map = (window.here(), window.things(), window.on_map());
    window.click(PICK);
    window.click("Back to #565");
    assert!(window.is_on("#565"));
    assert_eq!((window.here(), window.things(), window.on_map()), map);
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

/// The groups have a place of their own in the Repository, so you find them again.
#[test]
fn another_pull_request_shows_all_of_the_system_again_with_its_groups_where_they_were() {
    let mut window = on_the_map(&state_565());
    let groups = ["library Counterpoint", "root"];
    let places = groups.map(|group| window.at_thing(group));
    window.go_into(groups[0]);
    window.go_into("calls.rs");
    window.click(PICK);
    let asked = window.list_asked();
    window.list(asked, Ok(commits(30)));
    let asked = window.open_row(ROW_129);
    let mut other = pull_request_565();
    other.head = 'c';
    window.pull_request(asked, Ok(other.state()));
    // It starts with the list.
    assert!(window.has(Role::Tree, LIST) && !window.has(Role::ListBox, "Map"));
    window.click("Map");
    assert!(window.tells("aaaaaaa → ccccccc"));
    assert_eq!(
        (window.here().as_str(), window.on_map()),
        (THE_SYSTEM, None)
    );
    assert_eq!(groups.map(|group| window.at_thing(group)), places);
}

/// The map has its room first, and what is written below it only with some left for the map.
#[test]
fn in_a_window_too_low_for_both_the_map_has_all_the_room() {
    for (height, below) in [(260.0, 97.0), (198.0, 97.0), (197.0, 0.0), (150.0, 0.0)] {
        let mut window = on_the_map(&state_565());
        window.resize([1440.0, height]);
        let map = window.part(Role::ListBox, "Map");
        assert_eq!(map.y_range(), egui::Rangef::new(100.0, height - below));
        let line = "polyphony, the whole system";
        assert_eq!(window.tells(line), below > 0.0, "{height}");
    }
}

/// Then the row above the map stays in its pane, so that no press on the diff is one on the row.
#[test]
fn in_a_window_too_small_for_the_row_above_the_map_it_reaches_into_no_other_pane() {
    for size in [[300.0, 700.0], [300.0, 85.0], [1440.0, 70.0]] {
        let mut window = on_the_map(&state_565());
        window.resize(size);
        let map = window.part(Role::ListBox, "Map");
        assert!(!map.is_negative(), "{size:?}: {map}");
        let steps = (size[0] * 0.4_f32).min(420.0);
        let pane = egui::Rangef::new(steps, steps + (size[0] - steps) * 580.0 / 1020.0);
        for (text, place, clip) in window.drawn() {
            if ["Before", "After"].contains(&text.as_str()) {
                let seen = place.intersect(clip).x_range();
                assert!(
                    seen.min >= pane.min - 1.0 && seen.max <= pane.max + 1.0,
                    "{seen:?}"
                );
            }
        }
    }
}

#[test]
fn a_system_without_groups_is_named_and_has_no_button() {
    let nothing = World {
        changed: Changed::Nothing,
        steps: vec![],
        groups: vec![],
    };
    let mut window = on_the_map(&with_world(state_565(), nothing));
    window.serve_diff();
    assert_eq!(window.here(), THE_SYSTEM);
    assert!(window.tells("Nothing to show"));
    assert_eq!(window.below().unwrap(), "polyphony, the whole system");
    let is_there = |name: &String| name.starts_with("Go to step");
    assert!(!window.buttons().iter().any(is_there));
    // The diff goes on without a map.
    window.click("Next change");
    assert!(window.tells("2 changes, 1 folded"));
    assert_eq!(window.here(), THE_SYSTEM);
}

/// Whole file is about how you read, and not about one Pull request. How far you scrolled is.
#[test]
fn whole_file_stays_on_in_another_pull_request_and_its_diff_starts_at_the_top() {
    let long = Making::of(vec![Made::counted("src/long.rs", 1, 200)]);
    let mut window = with(&long.state());
    // The list has the name of the File too.
    window.click("Map");
    let whole = AskedLines::WholeFile {
        folded: BTreeSet::new(),
        annotated: vec![],
    };
    let lines = |window: &mut Window| -> Vec<AskedLines> {
        let asked = window.panes_asked().into_iter();
        let lines = asked.filter_map(|ask| match ask {
            PaneAsk::Diff(..) => Some(AskedLines::ByChange { annotated: vec![] }),
            PaneAsk::Part(ask) => Some(ask.lines),
            PaneAsk::Walk(..) => None,
        });
        lines.collect()
    };
    let answer = |window: &mut Window, making: &Making| {
        let (id, diff) = (making.state().id().clone(), making.diff(1));
        for lines in [AskedLines::ByChange { annotated: vec![] }, whole.clone()] {
            let asked = DiffAsk {
                lines,
                ..wanted(&id, 1)
            };
            let diff = diff.clone();
            window.answer(move |shell, _| {
                shell.read(&asked, Ok(diff));
            });
        }
    };
    assert_eq!(
        lines(&mut window),
        [AskedLines::ByChange { annotated: vec![] }]
    );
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
    let edits = [
        Edit::Same,
        Edit::Changed,
        Edit::Comment,
        Edit::Added,
        Edit::Removed,
    ];
    let functions = edits.map(|edit| ("one", edit));
    let files = edits.map(|edit| {
        let its: Vec<_> = functions
            .iter()
            .filter(|(_, its)| *its == edit)
            .copied()
            .collect();
        MadeFile::new(&format!("a/{edit:?}.rs"), edit, &its)
    });
    let maps = [
        worlds::pull_request_565(),
        worlds::pull_request_538(),
        world_of(&[("a", "a", 900)], 10, &files),
        World {
            changed: Changed::Nothing,
            steps: vec![],
            groups: vec![],
        },
    ];
    for map in maps {
        let state = with_world(state_565(), map);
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
