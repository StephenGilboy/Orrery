//! What is said of the Function on the open map follows what Claude says (D-211), and stands in the
//! card where you are (D-217).

use std::collections::BTreeMap;
use std::sync::Arc;

use app::zoom::ReadInside;
use core_rules::inside::NotOpened;
use core_rules::model::FunctionId;
use egui::Key;
use egui::accesskit::Role;
use serde_json::json;
use service::api::inside::{Explaining, OpenedFunction, SaidOfFunction, Sides};
use service::api::{KeptExplanation, PullRequestState, QualifiedName, RepoPath};

use super::answers::{CALLS, Made, Making, pull_request_565};
use super::followed::{followed, there};
use super::inside::{a_step, function};
use super::open::{state_565, with};
use super::opening::{DIAGNOSTICS, PICK, ROW_128, pull_request};
use super::window::{Ask, SaidAsk, Window, commits};

const ROUTED: &str = "claims_for_routed";
const CALL: &str = "claims_for_call";

fn named(name: &str) -> FunctionId {
    FunctionId {
        path: RepoPath::new(CALLS).unwrap(),
        name: QualifiedName::new(name).unwrap(),
    }
}

/// With this line for the one step of [`a_step`].
fn whole(name: &str, line: &str) -> KeptExplanation {
    let one = json!({
        "function": {"path": CALLS, "name": name}, "side": "head",
        "steps": [{"number": 1, "name": "f", "line": line, "ends": null, "holds": null,
            "calls": null}],
        "inputs": [], "route": [], "by": "Claude", "generated": true,
    });
    KeptExplanation::Whole(Arc::new(serde_json::from_value(one).unwrap()))
}

/// The state after this was said of this Function too.
fn after(state: &PullRequestState, name: &str, said: KeptExplanation) -> PullRequestState {
    let mut all = BTreeMap::clone(&state.explanations);
    all.insert(named(name), said);
    PullRequestState {
        explanations: Arc::new(all),
        ..state.clone()
    }
}

/// What the service gives with the steps in this state.
fn of(state: &PullRequestState, name: &str, opened: &Arc<OpenedFunction>) -> SaidOfFunction {
    let function = Sides::Both {
        base: named(name),
        head: named(name),
    };
    SaidOfFunction::of(function, opened.clone(), None, state)
}

/// The line that is said, or why there is none.
fn line(said: &SaidOfFunction) -> String {
    match said.explanation() {
        Explaining::Fits(whole) => whole.steps()[0].line().to_string(),
        other => format!("{other:?}"),
    }
}

impl Window {
    /// Answers with these steps, and what this state has of them.
    fn reads(&mut self, state: &PullRequestState, name: &str, opened: OpenedFunction) {
        let (id, opened) = (function(name), Arc::new(opened));
        let said = Arc::new(of(state, name, &opened));
        let read = ReadInside::of(id.clone(), opened).with_said(said);
        let pull_request = state.id().clone();
        self.answer(|shell, _| {
            shell.inside(&pull_request, &id, Ok((pull_request.clone(), read)));
        });
    }

    fn becomes(&mut self, state: &PullRequestState) {
        self.answer(|shell, _| shell.update(state.clone()));
    }

    /// The one ask since the last time.
    fn one_said_asked(&mut self) -> SaidAsk {
        let mut asked = self.saids_asked();
        assert_eq!(asked.len(), 1, "{asked:?}");
        asked.remove(0)
    }

    /// As the service answers it.
    fn answers(&mut self, asked: &SaidAsk) {
        let said = asked.old.again(&asked.now);
        assert!(said.is_some());
        self.gives(asked, said);
    }

    fn gives(&mut self, asked: &SaidAsk, said: Option<SaidOfFunction>) {
        let of = asked.now.id();
        self.answer(|shell, _| shell.said(asked.number, of, &asked.function, said));
    }

    fn line(&self) -> String {
        line(&self.said_on_map().unwrap())
    }
}

/// #565 with the map of `claims_for_routed` open. Nothing was said yet.
fn opened() -> (Window, PullRequestState) {
    let state = state_565();
    let mut window = with(&state);
    window.serve_diff();
    window.open_map(ROUTED);
    assert_eq!(window.said_on_map(), None);
    window.reads(&state, ROUTED, a_step("f"));
    window.asked();
    assert_eq!(window.line(), "Missing");
    (window, state)
}

#[test]
fn what_is_new_is_asked_for_once_and_takes_the_place_of_the_old() {
    let (mut window, state) = opened();
    let first = after(&state, ROUTED, whole(ROUTED, "First."));
    window.becomes(&first);
    let asked = window.one_said_asked();
    assert_eq!(asked.function, function(ROUTED));
    assert_eq!((line(&asked.old), &asked.now), ("Missing".into(), &first));
    // One is on its way at a time, however much is said meanwhile.
    let second = after(&first, ROUTED, whole(ROUTED, "Second."));
    let third = after(&second, ROUTED, whole(ROUTED, "Third."));
    for state in [&first, &second, &third] {
        window.becomes(state);
        window.run();
        assert_eq!(window.saids_asked(), []);
    }
    window.answers(&asked);
    assert_eq!(window.line(), "First.");
    let asked = window.one_said_asked();
    assert_eq!((line(&asked.old), &asked.now), ("First.".into(), &third));
    window.answers(&asked);
    assert_eq!(window.line(), "Third.");
    window.becomes(&third);
    window.run();
    assert_eq!(window.saids_asked(), []);
    // Nothing is read for any of it.
    assert_eq!(window.asked(), []);
}

/// If that asked too, it would go on without end.
#[test]
fn what_is_the_same_and_what_is_of_another_function_asks_for_nothing() {
    let (mut window, state) = opened();
    let other = after(&state, CALL, whole(CALL, "Other."));
    window.becomes(&other);
    assert_eq!(window.saids_asked(), []);
    for (kept, expected) in [
        (KeptExplanation::Unreadable, "Unreadable"),
        (whole(ROUTED, "It."), "It."),
        (whole(CALL, "It is of another."), "DoesNotFit"),
    ] {
        window.becomes(&after(&other, ROUTED, kept.clone()));
        let asked = window.one_said_asked();
        window.answers(&asked);
        assert_eq!(window.line(), expected);
        // Another copy of the same state.
        window.becomes(&after(
            &after(&state, ROUTED, kept),
            CALL,
            whole(CALL, "New."),
        ));
        assert_eq!(window.saids_asked(), []);
    }
}

#[test]
fn an_answer_ends_only_its_own_waiting_and_is_there_when_you_go_back() {
    let (mut window, state) = opened();
    let state = after(&state, ROUTED, whole(ROUTED, "Of routed."));
    window.becomes(&state);
    let of_routed = window.one_said_asked();
    window.press(Key::Escape);
    window.open_map(CALL);
    window.reads(&state, CALL, a_step("f"));
    window.asked();
    let state = after(&state, CALL, whole(CALL, "Of call."));
    window.becomes(&state);
    let of_call = window.one_said_asked();
    assert_eq!(of_call.function, function(CALL));
    // The one for this map is still on its way.
    window.answers(&of_routed);
    assert_eq!(window.line(), "Missing");
    assert_eq!(window.saids_asked(), []);
    window.answers(&of_call);
    assert_eq!(window.line(), "Of call.");
    window.press(Key::Escape);
    window.open_map(ROUTED);
    assert_eq!(window.line(), "Of routed.");
    assert_eq!(window.saids_asked(), []);
    assert_eq!(window.asked(), []);
}

/// What was said of the other one of the two that are kept while you were not on it.
#[test]
fn going_back_to_a_function_asks_for_what_is_new_there() {
    let (mut window, state) = opened();
    window.press(Key::Escape);
    let state = after(&state, ROUTED, whole(ROUTED, "Of routed."));
    window.becomes(&state);
    assert_eq!(window.said_on_map(), None);
    assert_eq!(window.saids_asked(), []);
    window.open_map(ROUTED);
    let first = window.one_said_asked();
    // Closed and opened again, it doesn't wait for the one before.
    window.press(Key::Escape);
    window.open_map(ROUTED);
    let second = window.one_said_asked();
    assert_ne!(first.number, second.number);
    let state = after(&state, ROUTED, whole(ROUTED, "Newer."));
    window.becomes(&state);
    window.answers(&first);
    assert_eq!(window.line(), "Of routed.");
    assert_eq!(window.saids_asked(), []);
    window.answers(&second);
    assert_eq!(window.line(), "Of routed.");
    let third = window.one_said_asked();
    window.answers(&third);
    assert_eq!(window.line(), "Newer.");
}

#[test]
fn an_ask_that_is_answered_with_none_can_be_made_again() {
    let (mut window, state) = opened();
    window.becomes(&after(&state, ROUTED, whole(ROUTED, "It.")));
    let asked = window.one_said_asked();
    window.gives(&asked, None);
    assert_eq!(window.line(), "Missing");
    let again = window.one_said_asked();
    window.answers(&again);
    assert_eq!(window.line(), "It.");
}

/// It stands beside the steps, so one without any has it too.
#[test]
fn a_function_that_cannot_be_taken_apart_has_it_too() {
    let state = after(&state_565(), ROUTED, KeptExplanation::Unreadable);
    let mut window = with(&state);
    window.serve_diff();
    window.open_map(ROUTED);
    let why = Sides::Both {
        base: NotOpened::TooDeep,
        head: NotOpened::TooDeep,
    };
    window.reads(&state, ROUTED, OpenedFunction::Refused(why));
    assert_eq!(window.line(), "Unreadable");
    window.becomes(&after(&state, ROUTED, whole(ROUTED, "It.")));
    let asked = window.one_said_asked();
    window.answers(&asked);
    assert_eq!(window.line(), "DoesNotFit");
    assert_eq!(window.saids_asked(), []);
}

/// The map keeps the last two.
#[test]
fn an_answer_for_a_function_that_is_not_kept_is_dropped() {
    let names = ["one", "two", "three"];
    let rows = names.map(|name| [format!(" fn {name}() {{"), "+    f();".into(), " }".into()]);
    let rows = rows.concat();
    let rows: Vec<_> = rows.iter().map(String::as_str).collect();
    let file = Made::new(CALLS, 20, &[(1, &rows)]);
    let file = names.into_iter().fold(file, |file, name| {
        file.function(name, &format!("fn {name}() {{"))
    });
    let making = Making::of(vec![file]);
    let state = making.state();
    let mut window = with(&state);
    window.serve_diff_of(&making);
    window.open_map("one");
    window.reads(&state, "one", a_step("f"));
    let state = after(&state, "one", whole("one", "It."));
    window.becomes(&state);
    let asked = window.one_said_asked();
    for name in ["two", "three"] {
        window.press(Key::Escape);
        window.open_map(name);
        window.reads(&state, name, a_step("f"));
    }
    window.asked();
    window.answers(&asked);
    assert_eq!(window.line(), "Missing");
    window.press(Key::Escape);
    window.open_map("one");
    assert_eq!(window.said_on_map(), None);
    let inside = Ask::Inside(state.id().clone(), function("one"));
    assert_eq!(window.asked(), [inside]);
    // Its steps are on their way, and bring it.
    window.answers(&asked);
    assert_eq!(window.said_on_map(), None);
    window.reads(&state, "one", a_step("f"));
    assert_eq!(window.line(), "It.");
    assert_eq!(window.saids_asked(), []);
}

/// With no words to show nothing changes, neither where you are nor what is selected, followed or
/// has the focus.
#[test]
fn nothing_that_is_drawn_changes_with_one_that_cannot_be_read() {
    for is_followed in [false, true] {
        let (mut window, _) = if is_followed { followed() } else { there() };
        if !is_followed {
            window.select("bytesFor");
            assert!(window.on_map().is_some());
        }
        let before = (window.shapes(), window.on_map(), window.focused());
        window.becomes(&after(&state_565(), ROUTED, KeptExplanation::Unreadable));
        let asked = window.one_said_asked();
        window.answers(&asked);
        assert_eq!(window.line(), "Unreadable");
        let now = (window.shapes(), window.on_map(), window.focused());
        assert!(before == now, "{is_followed}");
    }
}

/// Only the card changes.
#[test]
fn a_line_comes_into_the_card_and_moves_nothing_around_it() {
    let (mut window, _) = followed();
    window.click("Next");
    window.press(Key::P);
    window.wait();
    let map = window.part(Role::ListBox, "Map");
    let around = |window: &Window| {
        assert_eq!(window.part(Role::ListBox, "Map"), map);
        let mut shapes = window.shapes();
        shapes.retain(|shape| {
            let at = shape.visual_bounding_rect();
            at.is_positive() && (at.max.y <= map.max.y || at.min.x >= map.max.x)
        });
        assert!(shapes.len() > 100);
        (shapes, window.on_map(), window.focused(), window.lit())
    };
    let before = around(&window);
    assert_eq!(before.2.as_deref(), Some("Next"));
    let card = |window: &Window| {
        let mut told = window.told().into_iter();
        told.find(|told| told.starts_with("1 of 13, ")).unwrap()
    };
    let heard = card(&window);
    for words in ["Counts the bytes.", "Reads the page."] {
        let one = json!({
            "function": {"path": CALLS, "name": ROUTED}, "side": "head",
            "steps": [{"number": 4, "name": "bytesFor", "line": words, "ends": null,
                "holds": "the page", "calls": null}],
            "inputs": [], "route": [], "by": "Claude", "generated": true,
        });
        let one = KeptExplanation::Whole(Arc::new(serde_json::from_value(one).unwrap()));
        window.becomes(&after(&state_565(), ROUTED, one));
        let asked = window.one_said_asked();
        window.answers(&asked);
        let said = format!("{heard} generated by Claude. {words} text: “the page”.");
        assert_eq!(card(&window), said);
        assert!(around(&window) == before);
    }
}

/// You come back to it, and it is asked for then.
#[test]
fn with_something_in_front_of_the_map_nothing_is_asked_until_it_is_there_again() {
    for (there, back) in [
        ("About this pull request", "About this pull request"),
        (DIAGNOSTICS, "Close"),
    ] {
        let (mut window, state) = opened();
        window.click(there);
        window.becomes(&after(&state, ROUTED, whole(ROUTED, "It.")));
        assert_eq!(window.saids_asked(), [], "{there}");
        window.click(back);
        let asked = window.one_said_asked();
        window.answers(&asked);
        assert_eq!(window.line(), "It.");
    }
}

#[test]
fn an_answer_that_comes_after_another_pull_request_opened_goes_nowhere() {
    let (mut window, state) = opened();
    window.becomes(&after(&state, ROUTED, whole(ROUTED, "It.")));
    let asked = window.one_said_asked();
    window.click(PICK);
    let list = window.list_asked();
    window.list(list, Ok(commits(30)));
    let number = window.open_row(ROW_128);
    let next = pull_request("One (#128)", 'c');
    window.answer(|shell, ask| shell.pull_request_opened(number, Ok(next), ask));
    window.answers(&asked);
    assert_eq!(window.said_on_map(), None);
    assert_eq!(window.saids_asked(), []);
}

/// The next one can have a Function with the same path and name on its map.
#[test]
fn an_answer_of_another_pull_request_says_nothing_of_the_same_function_here() {
    let (mut window, state) = opened();
    let said = after(&state, ROUTED, whole(ROUTED, "It."));
    window.becomes(&said);
    let mut asked = window.one_said_asked();
    let answer = asked.old.again(&said);
    let mut other = pull_request_565();
    other.head = 'c';
    asked.now = other.state();
    assert_ne!(asked.now.id(), state.id());
    window.gives(&asked, answer.clone());
    assert_eq!(window.line(), "Missing");
    asked.now = said;
    window.gives(&asked, answer);
    assert_eq!(window.line(), "It.");
}
