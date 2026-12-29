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
use super::open::{on_the_map, state_565};
use super::opening::ROW_128;
use super::window::{Ask, Window, commits};

const READING: &str = "Reading the steps";
pub const ROUTED: &str = "function claims_for_routed";
pub const CALL: &str = "function claims_for_call";

pub fn function(name: &str) -> BlockId {
    BlockId::parse(&format!("function:{CALLS}//{name}")).unwrap()
}

/// A Function with one step that has this name.
fn a_step(name: &str) -> OpenedFunction {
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

/// #565 in the window, in the File of code.
pub fn in_the_file() -> (Window, PullRequestId) {
    let state = state_565();
    let mut window = on_the_map(&state);
    for thing in ["library Counterpoint", "calls.rs"] {
        window.go_into(thing);
    }
    assert_eq!(window.asked(), []);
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
    let (mut window, of) = in_the_file();
    window.go_into(ROUTED);
    let asked = Ask::Inside(of.clone(), function("claims_for_routed"));
    assert_eq!(window.asked(), [asked]);
    assert!(window.draws(READING) && window.is_said_aloud(READING));
    window.run();
    assert_eq!(window.asked(), []);
    window.inside(&of, "claims_for_routed", Ok(a_step("f")));
    assert!(!window.draws(READING));
    assert_eq!(window.things(), ["step f"]);
    // Out and in again it is there at once.
    window.press(Key::Escape);
    window.go_into(ROUTED);
    assert_eq!(window.things(), ["step f"]);
    assert_eq!(window.asked(), []);
}

/// By `Next change` in the diff the map moves too.
#[test]
fn every_way_into_a_function_asks() {
    let (mut window, of) = in_the_file();
    window.serve_diff();
    window.asked();
    window.click("Next change");
    let asked = window.asked();
    assert!(
        matches!(&asked[..], [Ask::Inside(id, _)] if *id == of),
        "{asked:?}"
    );
    let (mut window, of) = in_the_file();
    window.select(ROUTED);
    window.press(Key::Enter);
    let asked = Ask::Inside(of, function("claims_for_routed"));
    assert_eq!(window.asked(), [asked]);
}

#[test]
fn an_answer_that_comes_too_late_is_dropped() {
    let (mut window, of) = in_the_file();
    window.go_into(ROUTED);
    window.press(Key::Escape);
    window.go_into(CALL);
    let [first, second] = ["claims_for_routed", "claims_for_call"]
        .map(|name| Ask::Inside(of.clone(), function(name)));
    assert_eq!(window.asked(), [first.clone(), second]);
    window.inside(&of, "claims_for_routed", Ok(a_step("late")));
    assert!(window.draws(READING));
    window.inside(&of, "claims_for_call", Ok(a_step("f")));
    assert_eq!(window.things(), ["step f"]);
    // It wasn't kept either.
    window.press(Key::Escape);
    window.go_into(ROUTED);
    assert_eq!(window.asked(), [first]);
    assert!(window.draws(READING));
    // An error of another one says nothing here.
    window.inside(&of, "claims_for_call", Err(OpenFunctionError::NoThread));
    assert!(window.draws(READING));
}

#[test]
fn an_answer_of_another_pull_request_is_dropped() {
    let (mut window, of) = in_the_file();
    window.go_into(ROUTED);
    window.asked();
    let other = PullRequestId {
        base: of.head.clone(),
        head: of.base.clone(),
    };
    // Asked for in another one, and asked for here while another one opened.
    window.inside(&other, "claims_for_routed", Ok(a_step("late")));
    assert!(window.draws(READING));
    window.inside(
        &other,
        "claims_for_routed",
        Err(OpenFunctionError::NoThread),
    );
    assert!(window.draws(READING));
    let late = Arc::new(a_step("late"));
    let answer = Ok((other, ReadInside::of(function("claims_for_routed"), late)));
    window.answer(|shell, _| shell.inside(&of, &function("claims_for_routed"), answer));
    assert!(window.draws(READING));
    window.inside(&of, "claims_for_routed", Err(OpenFunctionError::NotOpen));
    assert!(window.draws(READING));
    window.inside(&of, "claims_for_routed", Ok(a_step("f")));
    assert_eq!(window.things(), ["step f"]);
    // With nothing open there is nobody to tell.
    let mut window = Window::with(commits(30));
    window.inside(&of, "claims_for_routed", Ok(a_step("f")));
    assert!(window.has(egui::accesskit::Role::ListBoxOption, ROW_128) || !window.rows().is_empty());
}

#[test]
fn what_cannot_be_read_can_be_tried_again() {
    let (mut window, of) = in_the_file();
    window.go_into(ROUTED);
    let asked = window.asked();
    let gone = RepoError::NotARepository("/tmp/x".into());
    let why = format!("The steps can't be read: {gone}");
    window.inside(&of, "claims_for_routed", Err(gone.into()));
    assert!(window.is_said_aloud(&why));
    window.run();
    assert_eq!(window.asked(), []);
    window.click("Try again");
    assert_eq!(window.asked(), asked);
    assert!(window.is_said_aloud(READING));
    assert_eq!(window.focused().as_deref(), Some("Map"));
    window.inside(&of, "claims_for_routed", Ok(a_step("f")));
    assert_eq!(window.things(), ["step f"]);
}

#[test]
fn a_function_that_cannot_be_opened_says_why_in_the_window() {
    let (mut window, of) = in_the_file();
    window.go_into(ROUTED);
    let refused = OpenedFunction::Refused(Sides::Head(NotOpened::NoBody));
    window.inside(&of, "claims_for_routed", Ok(refused));
    assert!(window.is_said_aloud("This function is only declared, so it has no steps"));
    assert!(!window.buttons().contains(&"Try again".to_owned()));
}
