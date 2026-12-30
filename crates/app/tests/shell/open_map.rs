//! The window says whose map is open, for whoever asks for the open one (D-211).

use egui::Key;
use egui::accesskit::Role;
use service::api::{PullRequestId, PullRequestState};
use service::world::BlockId;

use super::inside::function;
use super::open::{state_565, with};
use super::opening::{DIAGNOSTICS, PICK, ROW_128, ROW_129, pull_request};
use super::window::{Ask, Window, commits};

const ROUTED: &str = "claims_for_routed";
const CALL: &str = "claims_for_call";

type Told = Option<(PullRequestId, BlockId)>;

fn opened() -> (Window, PullRequestState) {
    let state = state_565();
    let mut window = with(&state);
    window.serve_diff();
    window.asked();
    (window, state)
}

fn of(state: &PullRequestState, name: &str) -> Told {
    Some((state.id().clone(), function(name)))
}

#[test]
fn each_map_that_opens_or_closes_is_told_once() {
    let (mut window, state) = opened();
    assert_eq!(window.maps_told(), []);
    window.open_map(ROUTED);
    assert_eq!(window.maps_told(), [of(&state, ROUTED)]);
    window.run();
    window.answer(|shell, _| shell.update(state.clone()));
    assert_eq!(window.maps_told(), []);
    window.press_map_button(CALL);
    assert_eq!(window.maps_told(), [of(&state, CALL)]);
    window.press(Key::Escape);
    assert_eq!(window.maps_told(), [None]);
    window.open_map(ROUTED);
    window.click("What was touched");
    assert_eq!(window.maps_told(), [of(&state, ROUTED), None]);
}

/// You come back to it when you close what stands there.
#[test]
fn a_map_that_something_stands_in_front_of_is_open() {
    let (mut window, state) = opened();
    window.open_map(ROUTED);
    assert_eq!(window.maps_told(), [of(&state, ROUTED)]);
    for (there, back) in [
        ("About this pull request", "About this pull request"),
        (DIAGNOSTICS, "Close"),
    ] {
        window.click(there);
        window.click(back);
        assert_eq!(window.here(), ROUTED, "{there}");
    }
    window.asked();
    window.click(PICK);
    let asked = window.list_asked();
    window.list(asked, Ok(commits(30)));
    // Another one that doesn't open takes nothing away.
    window.open_row(ROW_129);
    assert_eq!(window.maps_told(), []);
}

/// The next frame can come late, so it is told with the answer.
#[test]
fn a_map_ends_with_its_pull_request_before_anything_is_drawn() {
    for is_the_same in [true, false] {
        let (mut window, state) = opened();
        window.open_map(ROUTED);
        window.click(PICK);
        window.asked();
        let asked = window.open_row(ROW_128);
        window.maps_told();
        let next = if is_the_same {
            state.clone()
        } else {
            pull_request("One (#128)", 'c')
        };
        window.answer_undrawn(|shell, ask| {
            shell.pull_request_opened(asked, Ok(next), ask);
            assert_eq!(ask.maps(), [None]);
        });
        window.run();
        assert_eq!(window.maps_told(), [None], "{is_the_same}");
        if is_the_same {
            window.open_map(ROUTED);
            assert_eq!(window.maps_told(), [of(&state, ROUTED)]);
        }
    }
}

#[test]
fn a_map_ends_with_its_repository_before_anything_is_drawn() {
    let (mut window, _) = opened();
    window.open_map(ROUTED);
    window.maps_told();
    let asked = window.choose_while_there("/code/orrery");
    assert_eq!(window.maps_told(), []);
    window.answer_undrawn(|shell, ask| {
        shell.repository_opened(asked, "/code/orrery".as_ref(), Ok(()), ask);
        assert_eq!(ask.maps(), [None]);
    });
    window.run();
    assert_eq!(window.maps_told(), [None]);
    assert!(matches!(window.asked_one(), Ask::History(_)));
}

/// Nothing else may draw another frame soon, and Claude can be asked in between.
#[test]
fn a_map_is_told_in_the_frame_in_which_it_opens_or_closes() {
    let (mut window, state) = opened();
    let at = window.map_buttons(ROUTED)[0].center();
    window.wait();
    window.click_at(at);
    assert_eq!(window.maps_told(), [of(&state, ROUTED)]);
    window.wait();
    let list = window.part(Role::Button, "What was touched").center();
    window.click_at(list);
    assert_eq!(window.maps_told(), [None]);
}
