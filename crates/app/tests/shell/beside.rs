//! The code of a Function that Claude names, in the place of the diff (D-218).

use std::collections::BTreeMap;
use std::sync::Arc;

use app::zoom::ReadInside;
use core_rules::model::{
    BlobId, Content, FileEntry, Function, FunctionId, FunctionLines, LineCount, LineRange, Snapshot,
};
use egui::accesskit::Role;
use serde_json::json;
use service::api::inside::SaidOfFunction;
use service::api::queries::{FunctionSource, ReadError, Side};
use service::api::{
    Command, KeptExplanation, PullRequestState, QualifiedName, RepoPath, StepNumber,
};
use service::open::OpenedPullRequest;

use super::answers::CALLS;
use super::changes::after;
use super::followed::{CODE, source_from, sources, there_beside, whole};
use super::open::state_565;
use super::opening::{DIAGNOSTICS, PICK, ROW_128, pull_request};
use super::window::{SourceAsk, WINDOW};
use super::*;

const ON_MAP: &str = "claims_for_routed";
const RUN: &str = "runTool in tools.ts";
const PUBLISH: &str = "publishPage in tools.ts";
const TITLE: &str = "Called by";
const READING: &str = "Reading the code";
const CLOSE: &str = "Close";

fn named(name: &str) -> FunctionId {
    FunctionId {
        path: RepoPath::new("src/tools.ts").unwrap(),
        name: QualifiedName::new(name).unwrap(),
    }
}

/// #565 with a File more in its head, which has the Functions that a route goes through.
fn with_callers() -> PullRequestState {
    with_tools(&state_565())
}

fn with_tools(state: &PullRequestState) -> PullRequestState {
    let head = &state.opened.head;
    let path = RepoPath::new("src/tools.ts").unwrap();
    let blob = BlobId::new(&"d".repeat(40)).unwrap();
    let file = FileEntry::new(path, blob, Content::Text, LineCount::new(150)).unwrap();
    let files = head.files().iter().cloned().chain([file]).collect();
    let function = |(at, name): (u32, &str)| {
        let lines = LineRange::new(at * 50 + 1, at * 50 + 50).unwrap();
        Function {
            id: named(name),
            lines: FunctionLines::new(None, None, Some(lines)).unwrap(),
            is_test: false,
        }
    };
    let callers = (0..).zip(["runTool", "publishPage", "other"]).map(function);
    let functions = head.functions().iter().cloned().chain(callers).collect();
    let (commit, packages) = (head.commit().clone(), head.packages().clone());
    let head = Snapshot::new(commit, packages, files, functions, vec![]).unwrap();
    let opened = OpenedPullRequest {
        head,
        ..OpenedPullRequest::clone(&state.opened)
    };
    PullRequestState {
        opened: Arc::new(opened),
        ..state.clone()
    }
}

/// The state after Claude said how a call gets to the one on the map.
fn with_route(state: &PullRequestState, route: &[&str]) -> PullRequestState {
    let route: Vec<_> = route
        .iter()
        .map(|name| json!({"path": "src/tools.ts", "name": name}))
        .collect();
    let one = json!({
        "function": {"path": CALLS, "name": ON_MAP}, "side": "head",
        "steps": [{"number": 4, "name": "bytesFor", "line": "Counts.", "ends": null,
            "holds": null, "calls": null}],
        "inputs": [], "route": route, "by": "Claude", "generated": true,
    });
    let one = KeptExplanation::Whole(Arc::new(serde_json::from_value(one).unwrap()));
    let id = FunctionId {
        path: RepoPath::new(CALLS).unwrap(),
        name: QualifiedName::new(ON_MAP).unwrap(),
    };
    let mut all = BTreeMap::clone(&state.explanations);
    all.insert(id, one);
    PullRequestState {
        explanations: Arc::new(all),
        ..state.clone()
    }
}

/// In the Function that these lead to.
fn there(route: &[&str]) -> Window {
    let state = with_route(&with_callers(), route);
    there_beside(&state, ON_MAP, whole(), |of| Some(sources(of))).0
}

fn both() -> Window {
    there(&["runTool", "publishPage"])
}

fn code_of(name: &str) -> String {
    format!("Code of {name}")
}

/// The code of a caller, as the service gives it.
fn code(asked: &SourceAsk) -> FunctionSource {
    let its = |line: u32| format!("{} line {line}\n", asked.function.name.as_str());
    let mut source = source_from(&asked.of, asked.side, 1, (1..=50).map(its).collect());
    source.function.id = asked.function.clone();
    source.changed = vec![LineRange::new(3, 4).unwrap()];
    source
}

impl Window {
    fn one_source_asked(&mut self) -> SourceAsk {
        let mut asked = self.sources_asked();
        assert_eq!(asked.len(), 1, "{asked:?}");
        asked.remove(0)
    }

    fn gives_code(&mut self, asked: &SourceAsk, answer: Result<FunctionSource, ReadError>) {
        self.answer(|shell, _| shell.source(asked.number, answer));
    }

    /// Presses this name and answers.
    fn opens(&mut self, name: &str) -> SourceAsk {
        self.click(name);
        let asked = self.one_source_asked();
        self.gives_code(&asked, Ok(code(&asked)));
        assert_eq!(self.beside(), Some(asked.function.name.as_str().to_owned()));
        asked
    }

    /// Whose code is there. While any is, the diff isn't, and neither is that of the walk.
    fn beside(&self) -> Option<String> {
        let open = ["runTool", "publishPage"];
        let open = open
            .iter()
            .find(|name| self.has(Role::Group, &code_of(name)));
        let is_diff = self.has(Role::CheckBox, "Whole file");
        assert!(open.is_none() || (!is_diff && !self.has(Role::Group, CODE)));
        assert_eq!(open.is_some(), self.has(Role::Button, CLOSE));
        open.map(|name| (*name).to_owned())
    }

    fn is_on_name(&self, name: &str) -> bool {
        self.toggled(name) == Some(egui::accesskit::Toggled::True)
    }
}

#[test]
fn a_press_puts_the_code_of_a_caller_in_the_place_of_the_diff() {
    let mut window = both();
    assert!(window.has(Role::CheckBox, "Whole file"));
    let map = window.part(Role::ListBox, "Map");
    let was_at = window.on_map();
    window.click(PUBLISH);
    let asked = window.one_source_asked();
    assert_eq!(asked.of, *state_565().id());
    assert_eq!(
        (asked.side, &asked.function),
        (Side::Head, &named("publishPage"))
    );
    assert!(window.tells(READING) && window.is_said_aloud(READING));
    assert!(window.has(Role::Button, CLOSE) && !window.has(Role::CheckBox, "Whole file"));
    window.gives_code(&asked, Ok(code(&asked)));
    assert!(!window.tells(READING));
    assert_eq!(window.beside().as_deref(), Some("publishPage"));
    assert!(window.is_on_name(PUBLISH) && !window.is_on_name(RUN));
    // Its lines, with none of them lit, and beside the map.
    let lines = window.drawn().into_iter();
    let mut lines = lines.filter(|(text, ..)| text.contains("publishPage line 1"));
    assert!(lines.next().unwrap().1.min.x >= map.max.x);
    assert_eq!(window.lit_texts(), [""; 0]);
    assert_eq!(window.part(Role::ListBox, "Map"), map);
    assert_eq!(window.on_map(), was_at);
    // Another takes its place, and asks anew.
    let asked = window.opens(RUN);
    assert_eq!(asked.function, named("runTool"));
    // A second press closes it.
    window.click(RUN);
    assert_eq!((window.beside(), window.sources_asked()), (None, vec![]));
    assert!(window.has(Role::CheckBox, "Whole file"));
    assert_eq!(window.focused().as_deref(), Some(RUN));
}

/// `Close`, Escape on the name, on `Close` and in the code. The name has the focus after each.
#[test]
fn it_is_closed_with_its_button_and_with_escape() {
    for way in 0..4 {
        let mut window = both();
        window.opens(PUBLISH);
        match way {
            0 => window.click(CLOSE),
            1 => window.press(Key::Escape),
            2 => {
                window.focus(CLOSE);
                window.press(Key::Escape);
            }
            _ => {
                window.focus(CLOSE);
                window.press(Key::Tab);
                assert_eq!(window.focused(), Some(code_of("publishPage")));
                window.press(Key::PageDown);
                window.press(Key::Escape);
            }
        }
        window.wait();
        assert_eq!(window.beside(), None, "{way}");
        assert_eq!(window.focused().as_deref(), Some(PUBLISH), "{way}");
        assert_eq!(window.here(), ON_MAP);
        // The next Escape is nobody's.
        window.press(Key::Escape);
        assert_eq!(window.here(), ON_MAP);
    }
}

/// While something else has the focus, Escape is for that.
#[test]
fn escape_on_the_map_leaves_the_map() {
    let mut window = both();
    window.opens(PUBLISH);
    for name in [RUN, "Every step", "Next step"] {
        window.focus(name);
        window.press(Key::Escape);
        window.wait();
        assert_eq!(window.beside().as_deref(), Some("publishPage"), "{name}");
    }
    window.tab_to("Map");
    window.press(Key::Escape);
    window.wait();
    assert!(!window.has(Role::ListBox, "Map"));
    assert_eq!(window.beside(), None);
}

#[test]
fn what_leads_elsewhere_closes_it() {
    type Way = fn(&mut Window);
    let ways: [(&str, Way); 8] = [
        ("a walk begins", |window| window.click("Follow slug")),
        ("another value", |window| window.click("gate Gate")),
        ("the other version", |window| {
            window.tab_to("Map");
            window.press(Key::B);
        }),
        ("a press in the steps", |window| {
            let row = window.rows().swap_remove(0);
            window.click_row(&row);
        }),
        ("the description", |window| {
            window.click("About this pull request")
        }),
        ("back to the list", |window| {
            window.click("What was touched")
        }),
        ("another pull request", |window| {
            window.click(PICK);
            let list = window.list_asked();
            window.list(list, Ok(commits(30)));
            let number = window.open_row(ROW_128);
            window.pull_request(number, Ok(pull_request("One (#128)", 'c')));
        }),
        ("the next step", |window| window.click("Next step")),
    ];
    for (what, lead) in ways {
        let mut window = both();
        let asked = window.opens(PUBLISH);
        lead(&mut window);
        window.wait();
        assert_eq!(window.beside(), None, "{what}");
        // An answer that is late opens nothing.
        window.gives_code(&asked, Ok(code(&asked)));
        assert_eq!(window.beside(), None, "{what}");
        assert_eq!(window.sources_asked(), []);
    }
}

#[test]
fn a_move_of_the_walk_closes_it_and_the_code_of_the_walk_is_back() {
    type Way = fn(&mut Window);
    let ways: [(&str, Way); 5] = [
        ("next", |window| window.click("Next")),
        ("back", |window| window.click("Back")),
        ("a key", |window| {
            window.tab_to("Map");
            window.press(Key::N);
        }),
        ("a step", |window| {
            window.go_into("publishPageIndex");
        }),
        ("the end", |window| window.click("slug string")),
    ];
    for (what, lead) in ways {
        let mut window = both();
        window.click("Follow slug");
        window.wait();
        let place = *window.places(Role::Button, "Next").last().unwrap();
        window.click_at(place.center());
        window.wait();
        assert!(window.has(Role::Group, CODE));
        window.opens(PUBLISH);
        assert!(!window.has(Role::Group, CODE));
        match what {
            // Those of the Steps have the same names.
            "next" | "back" => {
                let name = if what == "next" { "Next" } else { "Back" };
                let place = *window.places(Role::Button, name).last().unwrap();
                window.click_at(place.center());
            }
            _ => lead(&mut window),
        }
        window.wait();
        assert_eq!(window.beside(), None, "{what}");
        assert_eq!(window.has(Role::Group, CODE), what != "the end", "{what}");
    }
}

/// Neither says anything about where you want to be.
#[test]
fn a_newer_route_and_a_moved_marker_leave_it_open() {
    let mut window = both();
    window.opens(PUBLISH);
    let state = with_route(&with_callers(), &["other"]);
    window.answer(|shell, _| shell.update(state.clone()));
    let asked = window.saids_asked().remove(0);
    let said = asked.old.again(&asked.now);
    window.answer(|shell, _| shell.said(asked.number, asked.now.id(), &asked.function, said));
    assert!(window.has(Role::Button, "other in tools.ts"));
    assert_eq!(window.beside().as_deref(), Some("publishPage"));
    // Its name is gone, so the map has the focus, also once it is closed.
    assert_eq!(window.focused().as_deref(), Some("Map"));
    window.click(CLOSE);
    window.wait();
    assert_eq!(window.focused().as_deref(), Some("Map"));

    let mut window = both();
    window.opens(PUBLISH);
    let moved = after(
        &with_callers(),
        Command::MoveMarker(StepNumber::new(2).unwrap()),
    );
    window.answer(|shell, _| shell.update(with_route(&moved, &["runTool", "publishPage"])));
    assert_eq!(window.beside().as_deref(), Some("publishPage"));
    assert_eq!(window.focused().as_deref(), Some(PUBLISH));
}

#[test]
fn a_refusal_is_told_and_it_can_be_tried_again() {
    let mut window = both();
    window.click(PUBLISH);
    let asked = window.one_source_asked();
    let refused = || {
        Err(ReadError::UnknownFunction {
            side: Side::Head,
            function: named("publishPage"),
        })
    };
    let reason = refused().unwrap_err();
    let why = format!("The code of this function can't be read: {reason}");
    window.gives_code(&asked, refused());
    assert!(
        window.tells(&why) && window.is_said_aloud(&why),
        "{:?}",
        window.told()
    );
    assert!(window.is_on_name(PUBLISH));
    // Escape on the button closes it as in the code.
    window.focus("Try again");
    window.press(Key::Escape);
    assert!(!window.has(Role::Button, CLOSE));
    assert_eq!(window.focused().as_deref(), Some(PUBLISH));
    window.click(PUBLISH);
    let asked = window.one_source_asked();
    window.gives_code(&asked, refused());
    window.click("Try again");
    let again = window.one_source_asked();
    assert_ne!(again.number, asked.number);
    assert_eq!((again.side, &again.function), (asked.side, &asked.function));
    assert!(window.tells(READING));
    assert_eq!(window.focused().as_deref(), Some(CLOSE));
    // The first one doesn't count any more.
    window.gives_code(&asked, Ok(code(&asked)));
    assert!(window.tells(READING));
    window.gives_code(&again, Ok(code(&again)));
    assert_eq!(window.beside().as_deref(), Some("publishPage"));
}

#[test]
fn an_answer_for_one_that_was_pressed_before_is_dropped() {
    let mut window = both();
    window.click(PUBLISH);
    let first = window.one_source_asked();
    window.click(RUN);
    let second = window.one_source_asked();
    window.gives_code(&first, Ok(code(&first)));
    assert!(window.tells(READING));
    window.gives_code(&second, Ok(code(&second)));
    assert_eq!(window.beside().as_deref(), Some("runTool"));
    window.gives_code(&first, Ok(code(&first)));
    assert_eq!(window.beside().as_deref(), Some("runTool"));
}

/// The map has the same room, whether Claude has said it or not, and in both versions.
#[test]
fn the_room_of_the_row_is_always_kept() {
    let places = |window: &Window| {
        let every = window.part(Role::Button, "Every step");
        (every, window.part(Role::ListBox, "Map"))
    };
    let with_row = both();
    let mut without = there(&[]);
    assert!(with_row.tells(TITLE) && !without.tells(TITLE));
    assert_eq!(places(&with_row), places(&without));
    let (every, map) = places(&without);
    assert!(
        (map.min.y - every.max.y - 40.0).abs() < 12.0,
        "{every} {map}"
    );
    without.focus("Every step");
    without.press(Key::Tab);
    assert_eq!(without.focused().as_deref(), Some("Follow slug"));

    let mut window = with_row;
    window.focus("Every step");
    for name in [RUN, PUBLISH, "Follow slug", "Map"] {
        window.press(Key::Tab);
        assert_eq!(window.focused().as_deref(), Some(name));
    }
    let before = places(&window);
    window.press(Key::B);
    window.wait();
    assert!(!window.tells(TITLE));
    assert_eq!(places(&window).1, before.1);
    window.press(Key::B);
    window.wait();
    assert!(window.tells(TITLE));
}

/// In a small window, and with a card below.
#[test]
fn the_map_keeps_its_least_height() {
    let state = with_route(&with_callers(), &["runTool", "publishPage"]);
    for size in [WINDOW, [820.0, 600.0], [1440.0, 480.0]] {
        let mut window = window_of(size);
        window.open_with(commits(30));
        let asked = window.open_row(ROW_128);
        window.pull_request(asked, Ok(state.clone()));
        window.serve_diff();
        window.open_map(ON_MAP);
        let of = state.id().clone();
        let opened = Arc::new(whole());
        let function = super::inside::function(ON_MAP);
        let named = FunctionId {
            path: RepoPath::new(CALLS).unwrap(),
            name: QualifiedName::new(ON_MAP).unwrap(),
        };
        let sides = core_rules::inside::Sides::Head(named);
        let said = SaidOfFunction::of(sides, opened.clone(), None, &state);
        let read = ReadInside::of(function.clone(), opened).with_said(Arc::new(said));
        let read = read.with_sources(&of, sources(&of));
        window.answer(|shell, _| shell.inside(&of, &function, Ok((of.clone(), read))));
        window.wait();
        window.click("Follow slug");
        window.wait();
        let map = window.part(Role::ListBox, "Map");
        let row = window.place_of(TITLE);
        assert!(row.max.y <= map.min.y, "{size:?}");
        println!("{size:?} {map}");
        assert!(map.height() >= 110.0, "{size:?} {map}");
    }
}

/// With the diagnostics in front of it, it is there again afterwards.
#[test]
fn the_diagnostics_hide_it_for_a_while() {
    let mut window = both();
    window.opens(PUBLISH);
    window.click(DIAGNOSTICS);
    window.click(CLOSE);
    assert_eq!(window.beside().as_deref(), Some("publishPage"));
}
