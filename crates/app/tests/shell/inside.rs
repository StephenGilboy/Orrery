//! Going into a Function asks for its steps, and what comes of the answers (D-176).

use std::collections::BTreeSet;
use std::sync::Arc;

use app::zoom::ReadInside;
use core_rules::inside::{
    CodeText, InnerNumber, InnerStep, Inside, InsideParts, NotOpened, Sides, Symbol, compare,
    place_inside,
};
use core_rules::model::{LineNumber, LineRange};
use egui::Key;
use service::api::inside::{InsideInPlace, OpenFunctionError, OpenedFunction};
use service::api::{PullRequestId, RepoError};
use service::world::BlockId;

use super::answers::CALLS;
use super::open::{state_565, with};
use super::opening::ROW_128;
use super::window::{Ask, Window, commits};

const READING: &str = "Reading the steps";
const ROUTED: &str = "claims_for_routed";
const CALL: &str = "claims_for_call";

pub fn function(name: &str) -> BlockId {
    BlockId::parse(&format!("function:{CALLS}//{name}")).unwrap()
}

/// A Function with one step that has this name.
pub fn a_step(name: &str) -> OpenedFunction {
    let text = |text: &str| CodeText::new(text);
    let line = LineNumber::new(1).unwrap();
    let lines = LineRange::new(1, 9).unwrap();
    let step = InnerStep {
        number: InnerNumber::new(1).unwrap(),
        symbol: Symbol::Cube,
        name: text(name),
        bound_to: None,
        text: text(name),
        lines: LineRange::new(line.get(), line.get()).unwrap(),
        may_leave: None,
        only_in_closures: BTreeSet::new(),
        called: None,
        calls: vec![],
        uses: [].into(),
        inside: vec![],
        ways: vec![],
    };
    let inside = Inside::new(
        lines,
        InsideParts {
            takes: vec![],
            gives: None,
            steps: vec![step],
            left_out: vec![],
            text: text("{ }"),
        },
    )
    .unwrap();
    let list = compare(Sides::Both {
        base: inside.clone(),
        head: inside,
    });
    let placed = place_inside(&list);
    OpenedFunction::Whole(InsideInPlace { list, placed })
}

/// #565 in the window, with the list beside the diff.
fn opened() -> (Window, PullRequestId) {
    let state = state_565();
    let mut window = with(&state);
    window.serve_diff();
    window.asked();
    (window, state.id().clone())
}

impl Window {
    fn inside(
        &mut self,
        of: &PullRequestId,
        name: &str,
        answer: Result<OpenedFunction, OpenFunctionError>,
    ) {
        let read = |opened| ReadInside::of(function(name), Arc::new(opened));
        let answer = answer.map(|opened| (of.clone(), read(opened)));
        self.answer(|shell, _| shell.inside(of, &function(name), answer));
    }
}

#[test]
fn going_into_a_function_asks_for_its_steps_and_shows_them() {
    let (mut window, of) = opened();
    window.open_map(ROUTED);
    let asked = Ask::Inside(of.clone(), function(ROUTED));
    assert_eq!(window.asked(), [asked]);
    assert!(window.draws(READING) && window.is_said_aloud(READING));
    window.run();
    assert_eq!(window.asked(), []);
    window.inside(&of, ROUTED, Ok(a_step("f")));
    assert!(!window.draws(READING));
    assert_eq!(window.things(), ["step f"]);
    // Out and in again it is there at once.
    window.press(Key::Escape);
    window.open_map(ROUTED);
    assert_eq!(window.things(), ["step f"]);
    assert_eq!(window.asked(), []);
}

/// From the diff as from the list. What is pressed in the diff later leaves the map (D-199).
#[test]
fn only_a_press_on_a_button_asks() {
    let (mut window, of) = opened();
    window.click("Next change");
    window.press_touched("function claims_for_routed");
    assert_eq!(window.asked(), []);
    window.press_map_button(CALL);
    let call = Ask::Inside(of, function(CALL));
    assert_eq!(window.asked(), std::slice::from_ref(&call));
    window.click("Next change");
    window.click("Fold all");
    assert_eq!(window.asked(), []);
    assert_eq!(window.here(), CALL);
}

#[test]
fn an_answer_that_comes_too_late_is_dropped() {
    let (mut window, of) = opened();
    window.open_map(ROUTED);
    window.press(Key::Escape);
    window.open_map(CALL);
    let [first, second] = [ROUTED, CALL].map(|name| Ask::Inside(of.clone(), function(name)));
    assert_eq!(window.asked(), [first.clone(), second]);
    window.inside(&of, ROUTED, Ok(a_step("late")));
    assert!(window.draws(READING));
    window.inside(&of, CALL, Ok(a_step("f")));
    assert_eq!(window.things(), ["step f"]);
    // It wasn't kept either.
    window.press(Key::Escape);
    window.open_map(ROUTED);
    assert_eq!(window.asked(), [first]);
    assert!(window.draws(READING));
    // An error of another one says nothing here.
    window.inside(&of, CALL, Err(OpenFunctionError::NoThread));
    assert!(window.draws(READING));
}

#[test]
fn an_answer_of_another_pull_request_is_dropped() {
    let (mut window, of) = opened();
    window.open_map(ROUTED);
    window.asked();
    let other = PullRequestId {
        base: of.head.clone(),
        head: of.base.clone(),
    };
    // Asked for in another one, and asked for here while another one opened.
    window.inside(&other, ROUTED, Ok(a_step("late")));
    assert!(window.draws(READING));
    window.inside(&other, ROUTED, Err(OpenFunctionError::NoThread));
    assert!(window.draws(READING));
    let late = Arc::new(a_step("late"));
    let answer = Ok((other, ReadInside::of(function(ROUTED), late)));
    window.answer(|shell, _| shell.inside(&of, &function(ROUTED), answer));
    assert!(window.draws(READING));
    window.inside(&of, ROUTED, Err(OpenFunctionError::NotOpen));
    assert!(window.draws(READING));
    window.inside(&of, ROUTED, Ok(a_step("f")));
    assert_eq!(window.things(), ["step f"]);
    // With nothing open there is nobody to tell.
    let mut window = Window::with(commits(30));
    window.inside(&of, ROUTED, Ok(a_step("f")));
    assert!(window.has(egui::accesskit::Role::ListBoxOption, ROW_128) || !window.rows().is_empty());
}

#[test]
fn what_cannot_be_read_can_be_tried_again() {
    let (mut window, of) = opened();
    window.open_map(ROUTED);
    let asked = window.asked();
    let gone = RepoError::NotARepository("/tmp/x".into());
    let why = format!("The steps can't be read: {gone}");
    window.inside(&of, ROUTED, Err(gone.into()));
    assert!(window.is_said_aloud(&why));
    window.run();
    assert_eq!(window.asked(), []);
    window.click("Try again");
    assert_eq!(window.asked(), asked);
    assert!(window.is_said_aloud(READING));
    assert_eq!(window.focused().as_deref(), Some("Map"));
    window.inside(&of, ROUTED, Ok(a_step("f")));
    assert_eq!(window.things(), ["step f"]);
}

#[test]
fn a_function_that_cannot_be_opened_says_why_in_the_window() {
    let (mut window, of) = opened();
    window.open_map(ROUTED);
    let refused = OpenedFunction::Refused(Sides::Head(NotOpened::NoBody));
    window.inside(&of, ROUTED, Ok(refused));
    assert!(window.is_said_aloud("This function is only declared, so it has no steps"));
    assert!(!window.buttons().contains(&"Try again".to_owned()));
}
