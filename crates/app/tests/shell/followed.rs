//! A value that is followed in the window (D-184, D-190): what stands where, what each press moves,
//! and what ends it.

use std::collections::BTreeSet;
use std::sync::Arc;

use app::zoom::ReadInside;
use core_rules::inside::{Inside, InsideParts, NotOpened, Sides, compare, place_inside};
use core_rules::model::{
    Function, FunctionId, FunctionLines, LineRange, PullRequestId, QualifiedName, RepoPath,
};
use core_rules::walk::AnnotationDraft;
use egui::Rect;
use egui::accesskit::Role;
use service::api::inside::{ComparedWith, InsideInPlace, OpenedFunction, SaidOfFunction};
use service::api::queries::{FunctionSource, Side};
use service::api::{Command, PullRequestState, StepNumber};
use service::open::{CameFrom, OpenedPullRequest, OriginKind};

use super::answers::{CALLS, pull_request_565};
use super::changes::after;
use super::inside::function as function_id;
use super::insides::generated_lines;
use super::open::{state_565, with};
use super::tree::{PUBLISHING, function};
use super::window::{PaneAsk, WINDOW};
use super::*;

const FOLLOW: &str = "Follow slug";
const SLUG: &str = "slug string";
/// What a name that counts stands on.
const NAME: egui::Color32 = egui::Color32::from_rgb(0xFF, 0xCC, 0x33);
pub const CODE: &str = "Code of publishing";
/// The lines of the text. Step n of `publishing` stands on line n.
const LINES: u32 = 60;

fn publishing() -> InsideParts {
    function(PUBLISHING.0, PUBLISHING.1)
}

/// The same before `gate` was there.
fn without_gate() -> InsideParts {
    let rows = PUBLISHING.1.replace("<- gate, 13, 14", "<- 13, 14");
    function(
        &PUBLISHING.0.replace("gate: Gate, ", ""),
        &rows.replace("gate, ", ""),
    )
}

pub fn in_place(sides: Sides<InsideParts>) -> InsideInPlace {
    let made = |parts| Inside::new(generated_lines(), parts).unwrap();
    let list = compare(match sides {
        Sides::Base(base) => Sides::Base(made(base)),
        Sides::Head(head) => Sides::Head(made(head)),
        Sides::Both { base, head } => Sides::Both {
            base: made(base),
            head: made(head),
        },
    });
    let placed = place_inside(&list);
    InsideInPlace { list, placed }
}

pub fn whole() -> OpenedFunction {
    OpenedFunction::Whole(in_place(Sides::Both {
        base: without_gate(),
        head: publishing(),
    }))
}

fn source(of: &PullRequestId, side: Side) -> FunctionSource {
    let its = |line: u32| format!("{side:?} line {line}\n");
    source_from(of, side, 1, (1..=LINES).map(its).collect())
}

/// This text of a Function, which begins on this line.
pub fn source_from(of: &PullRequestId, side: Side, first: u32, text: String) -> FunctionSource {
    let last = first + text.lines().count() as u32 - 1;
    let lines = LineRange::new(first, last).unwrap();
    FunctionSource {
        pull_request: of.clone(),
        side,
        function: Function {
            id: FunctionId {
                path: RepoPath::new(CALLS).unwrap(),
                name: QualifiedName::new("publishing").unwrap(),
            },
            lines: FunctionLines::new(None, None, Some(lines)).unwrap(),
            is_test: false,
        },
        text,
        changed: vec![],
    }
}

pub fn sources(of: &PullRequestId) -> Sides<FunctionSource> {
    Sides::Both {
        base: source(of, Side::Base),
        head: source(of, Side::Head),
    }
}

impl Window {
    /// Answers with this for the Function that was gone into.
    fn read(&mut self, of: &PullRequestId, name: &str, read: ReadInside) {
        let id = function_id(name);
        let of = of.clone();
        self.answer(|shell, _| shell.inside(&of, &id, Ok((of.clone(), read))));
        self.wait();
    }

    /// The same for `claims_for_routed` of #565, which is `publishing` inside.
    pub fn read_publishing(&mut self) {
        let of = state_565().id().clone();
        let read = ReadInside::of(function_id("claims_for_routed"), Arc::new(whole()));
        self.read(&of, "claims_for_routed", read);
    }

    /// The texts on the first lit rows beside the map.
    pub fn lit_texts(&self) -> Vec<String> {
        let mut shapes = self.shapes().into_iter();
        let lit = shapes.find_map(|shape| match shape {
            egui::Shape::Rect(rect) if rect.fill == look::LIT => Some(rect.rect),
            _ => None,
        });
        let is_on_it = |at: Rect| lit.is_some_and(|lit| lit.contains(at.center()));
        let texts = self.drawn().into_iter();
        let on_it = texts.filter(|(_, at, _)| is_on_it(*at));
        on_it.map(|(text, ..)| text).collect()
    }

    /// Where the names that count are lit.
    pub fn lit_names(&self) -> Vec<Rect> {
        let shapes = self.shapes().into_iter();
        let places = shapes.filter_map(|shape| match shape {
            egui::Shape::Rect(rect) if rect.fill == NAME => Some(rect.rect),
            _ => None,
        });
        places.collect()
    }

    /// The number of the line at the top of the lit ones, as drawn. The text of one has it.
    pub fn lit(&self) -> Option<u32> {
        let texts = self.lit_texts();
        let mut numbers = texts.iter().filter_map(|text| text.split("line ").nth(1));
        numbers.find_map(|number| number.parse().ok())
    }

    /// Whether something is told that has these words in it.
    fn tells_part(&self, words: &str) -> bool {
        self.told().iter().any(|told| told.contains(words))
    }

    fn is_followed(&self) -> bool {
        let is_code = self.has(Role::Group, CODE) || self.has(Role::Group, "Code");
        let is_card = !self.part_named("From the start").is_empty()
            || !self.part_named("Next").is_empty()
            || !self.part_named("Back out").is_empty();
        assert_eq!(is_code, is_card);
        assert_eq!(is_code, !self.has(Role::CheckBox, "Whole file"));
        assert!(!is_code || self.part_named(FOLLOW).is_empty());
        is_code
    }

    /// The colours of the solids on the map.
    fn fills(&self) -> BTreeSet<[u8; 4]> {
        let map = self.part(Role::ListBox, "Map");
        let mut fills = BTreeSet::new();
        for it in self.shapes() {
            if let egui::Shape::Path(path) = &it
                && map.contains_rect(path.visual_bounding_rect())
            {
                fills.insert(path.fill.to_array());
            }
        }
        fills
    }

    pub fn part_named(&self, name: &str) -> Vec<Rect> {
        self.places(Role::Button, name)
    }

    /// The step that is selected on the map.
    pub fn at(&self) -> String {
        self.on_map().unwrap_or_default()
    }

    /// The button of this name that belongs to the walk. Those of the Steps are further left.
    fn walks(&mut self, name: &str) {
        let place = *self.part_named(name).last().unwrap();
        self.click_at(place.center());
        self.wait();
    }
}

/// #565 in the window, in the Function `claims_for_routed`, which is `publishing` inside.
pub fn there() -> (Window, PullRequestId) {
    there_with(whole(), true)
}

fn there_with(opened: OpenedFunction, has_code: bool) -> (Window, PullRequestId) {
    there_in(&state_565(), "claims_for_routed", opened, has_code)
}

/// The same in this state and in another Function of the File.
fn there_in(
    state: &PullRequestState,
    name: &str,
    opened: OpenedFunction,
    has_code: bool,
) -> (Window, PullRequestId) {
    let code = |of: &PullRequestId| has_code.then(|| sources(of));
    there_beside(state, name, opened, code)
}

/// The same with this code.
pub fn there_beside(
    state: &PullRequestState,
    name: &str,
    opened: OpenedFunction,
    code: impl FnOnce(&PullRequestId) -> Option<Sides<FunctionSource>>,
) -> (Window, PullRequestId) {
    let of = state.id().clone();
    let mut window = with(state);
    window.serve_diff();
    window.open_map(name);
    window.asked();
    let opened = Arc::new(opened);
    let named = FunctionId {
        path: RepoPath::new(CALLS).unwrap(),
        name: QualifiedName::new(name).unwrap(),
    };
    let said = SaidOfFunction::of(Sides::Head(named), opened.clone(), None, state);
    let read = ReadInside::of(function_id(name), opened).with_said(Arc::new(said));
    let read = match code(&of) {
        Some(code) => read.with_sources(&of, code),
        None => read,
    };
    window.read(&of, name, read);
    (window, of)
}

pub fn followed() -> (Window, PullRequestId) {
    let (mut window, of) = there();
    window.walks(FOLLOW);
    assert!(window.is_followed());
    (window, of)
}

/// The steps of `publishing` that `slug` stops at.
const STOPS: [(&str, u32); 13] = [
    ("bytesFor", 4),
    ("typeof text", 5),
    ("publishPageIndex", 7),
    ("!next.ok", 8),
    ("unchanged", 11),
    ("nextPageIndexQuestion", 13),
    ("gate", 15),
    ("stop !== undefined", 16),
    ("signAndSwap", 17),
    ("typeof done", 18),
    ("recordListed", 19),
    ("dropDraftIf", 20),
    ("pagePublishedAnswer", 21),
];

// What stands where.

#[test]
fn a_value_is_followed_to_its_end_and_back_by_one_key() {
    let (mut window, _) = there();
    assert!(!window.is_followed());
    window.focus(FOLLOW);
    window.press(egui::Key::Enter);
    window.wait();
    for (at, (name, _)) in STOPS.iter().enumerate() {
        assert!(window.at().contains(name), "{at}: {}", window.at());
        assert!(window.draws(&format!("{} of 13", at + 1)));
        let lit = window.lit();
        assert_eq!(lit, Some(line_of(name)), "{name}");
        let main = if at == 12 { "From the start" } else { "Next" };
        assert_eq!(window.focused().as_deref(), Some(main));
        window.press(egui::Key::Enter);
        window.wait();
    }
    assert!(window.at().contains(STOPS[0].0));
    window.press(egui::Key::Enter);
    window.walks("Back");
    assert!(window.at().contains(STOPS[0].0));
}

/// On which line a step stands, from the tree.
fn line_of(name: &str) -> u32 {
    let steps = publishing().steps;
    let step = steps.iter().rfind(|it| it.name.as_str().contains(name));
    step.unwrap().lines.first().get()
}

/// From top to bottom the way, the inputs, the map, the card and its buttons, and the code beside
/// all of it.
#[test]
fn nothing_covers_anything_in_a_large_window_or_a_small_one() {
    for size in [WINDOW, [820.0, 600.0], [1440.0, 480.0]] {
        let (mut window, of) = {
            let mut window = window_of(size);
            window.open_with(commits(30));
            let state = state_565();
            let asked = window.open_row(super::opening::ROW_128);
            window.pull_request(asked, Ok(state.clone()));
            (window, state.id().clone())
        };
        window.serve_diff();
        window.open_map("claims_for_routed");
        window.asked();
        let read = ReadInside::of(function_id("claims_for_routed"), Arc::new(whole()));
        window.read(
            &of,
            "claims_for_routed",
            read.with_sources(&of, sources(&of)),
        );
        let place = |window: &Window, name| *window.part_named(name).last().unwrap();
        let map = |window: &Window| window.part(Role::ListBox, "Map");
        assert!(place(&window, "Every step").max.y <= map(&window).min.y + 0.5);
        assert!(place(&window, FOLLOW).min.y >= map(&window).max.y - 0.5);
        window.walks(FOLLOW);
        for _ in 0..13 {
            let map = map(&window);
            assert!(map.height() >= 160.0, "{size:?} {map}");
            assert!(place(&window, "Every step").max.y <= map.min.y + 0.5);
            for name in ["Back", "Next", "From the start"] {
                for at in window.part_named(name) {
                    let is_below = at.min.y >= map.max.y - 0.5;
                    assert!(is_below || at.max.x <= map.min.x, "{name} {at}");
                    assert!(at.max.y <= size[1]);
                }
            }
            let code = window.part(Role::Group, CODE);
            assert!((code.min.x - map.max.x).abs() < 1.0);
            assert!(window.assert_buttons_whole() > 5);
            let main = window.part_named("Next");
            if main.is_empty() {
                break;
            }
            window.walks("Next");
        }
        assert!(!window.part_named("From the start").is_empty());
    }
}

/// At the check of `gate`, which is new.
#[test]
fn a_stop_in_the_window_matches_the_stored_image() {
    let (mut window, _) = followed();
    for _ in 0..6 {
        window.walks("Next");
    }
    assert!(window.at().contains("gate") && window.draws("7 of 13"));
    window.assert_matches_stored("followed");
}

#[test]
fn without_a_plain_input_or_any_input_the_button_goes_through_every_step() {
    let mut parts = publishing();
    parts.takes.clear();
    for step in &mut parts.steps {
        clear(step);
    }
    let opened = OpenedFunction::Whole(in_place(Sides::Head(parts)));
    let (mut window, _) = there_with(opened, true);
    window.walks("Go through every step");
    assert!(window.draws("1 of 18"));
    assert!(window.at().contains("ready"));
    // One without steps has nothing of it.
    let mut none = publishing();
    none.steps.clear();
    let opened = OpenedFunction::Whole(in_place(Sides::Head(none)));
    let (window, _) = there_with(opened, true);
    for name in [FOLLOW, "Go through every step", "Every step", SLUG] {
        assert!(window.part_named(name).is_empty(), "{name}");
    }
}

fn clear(step: &mut core_rules::inside::InnerStep) {
    step.uses.clear();
    step.only_in_closures.clear();
    let ways = step.ways.iter_mut().flat_map(|way| &mut way.steps);
    for step in step.inside.iter_mut().chain(ways) {
        clear(step);
    }
}

// What moves it.

#[test]
fn the_keys_and_a_click_on_the_map_move_the_card_and_the_code() {
    let (mut window, _) = followed();
    window.tab_to("Map");
    window.press(egui::Key::N);
    assert_eq!(window.lit(), Some(line_of(STOPS[1].0)));
    window.press(egui::Key::P);
    assert_eq!(window.lit(), Some(line_of(STOPS[0].0)));
    // A stop is gone to, and one that doesn't belong is only shown.
    window.go_into("signAndSwap");
    assert!(window.draws("9 of 13"));
    assert_eq!(window.lit(), Some(17));
    window.go_into("ready");
    assert!(
        window.draws("9 of 13")
            && window
                .told()
                .iter()
                .any(|it| it.contains("doesn't use slug"))
    );
    assert_eq!(window.lit(), Some(1));
    window.walks("Next");
    assert!(window.draws("10 of 13"));
}

/// Into a step by its button and by a second click, and out by the button and by Escape. The map
/// and the card are on the same floor each time, and it is the same stop as before.
#[test]
fn going_in_and_out_takes_the_walk_along() {
    let (mut window, _) = followed();
    for _ in 0..3 {
        window.walks("Next");
    }
    let stop = window.at();
    assert!(stop.contains("!next.ok"));
    let into = "Go into it: 1 step with slug";
    for (by_button, out) in [(true, true), (false, false), (true, false), (false, true)] {
        if by_button {
            window.walks(into);
        } else {
            window.go_into("!next.ok");
        }
        assert!(window.at().contains("nextRefusedAnswer"), "{}", window.at());
        assert_eq!(window.lit(), Some(10));
        assert!(window.draws("1 of 1"));
        if out {
            window.walks("Back out");
        } else {
            window.tab_to("Map");
            window.press(egui::Key::Escape);
            window.wait();
        }
        assert_eq!(window.at(), stop);
        assert!(window.draws("4 of 13") && window.is_followed());
    }
}

/// The arrows select a step and leave the walk where it is. So the first click on one is no second
/// click, and Return at a faint one without steps in it does nothing.
#[test]
fn a_step_that_the_arrows_selected_is_clicked_like_any_other() {
    let (mut window, _) = followed();
    window.select("indexOf");
    let selected = window.at();
    window.press(egui::Key::Enter);
    window.wait();
    assert_eq!(window.at(), selected);
    assert!(window.draws("1 of 13") && window.lit() == Some(line_of("bytesFor")));
    window.go_into("indexOf");
    assert_eq!(window.at(), selected);
    let mut texts = window.drawn().into_iter();
    assert!(texts.any(|(text, ..)| text.contains("doesn't use slug")));
    // Return goes to one of the value, and into a faint one with steps in it.
    window.select("publishPageIndex");
    window.press(egui::Key::Enter);
    assert!(window.draws("3 of 13") && window.lit() == Some(line_of("publishPageIndex")));
    let (mut gate, _) = there();
    gate.click("gate Gate");
    gate.wait();
    gate.select("!next.ok");
    gate.press(egui::Key::Enter);
    gate.wait();
    assert!(gate.here().contains("!next.ok") && gate.is_followed());
    // One of the value with steps in it is gone to first, and into by the second click.
    window.select("!next.ok");
    window.go_into("!next.ok");
    assert!(window.at().contains("!next.ok") && window.draws("4 of 13"));
    window.go_into("!next.ok");
    assert!(window.at().contains("nextRefusedAnswer"));
}

#[test]
fn the_other_version_has_its_own_code_and_leads_back_to_the_stop() {
    let (mut window, _) = followed();
    let before = |window: &Window| window.draws("Base line 4");
    assert!(!before(&window));
    window.click("Before");
    window.wait();
    assert!(before(&window) && window.draws("1 of 13"));
    assert!(window.at().contains(STOPS[0].0));
    // By the key too.
    window.tab_to("Map");
    window.press(egui::Key::B);
    assert!(!before(&window) && window.draws("1 of 13"));
    // What only one version has.
    let unfollowed = there().0.fills();
    window.click("gate Gate");
    window.wait();
    let followed = window.fills();
    assert!(!(&followed - &unfollowed).is_empty());
    assert!(window.draws("1 of 2") && window.at().contains("gate"));
    window.tab_to("Map");
    window.press(egui::Key::B);
    assert!(!window.draws("1 of 2") && window.is_followed());
    assert_eq!(window.at(), "");
    // Nothing is faint in the version that lacks it.
    let (mut before, _) = there();
    before.tab_to("Map");
    before.press(egui::Key::B);
    assert_eq!(window.fills(), before.fills());
    window.press(egui::Key::B);
    assert_eq!(window.fills(), followed);
    assert!(window.draws("1 of 2") && window.at().contains("gate"));
}

/// The step is seen as one that this version lacks, on the map and beside it, and is left for where
/// you were.
#[test]
fn a_floor_of_one_version_is_there_again_with_it() {
    let mut base = without_gate();
    base.steps.truncate(6);
    let without_the_step = OpenedFunction::Whole(in_place(Sides::Both {
        base,
        head: publishing(),
    }));
    let without_any = OpenedFunction::InPart {
        inside: in_place(Sides::Head(publishing())),
        missing: Side::Base,
        reason: NotOpened::NotUnderstood,
    };
    for (opened, here) in [
        (without_the_step, "!next.ok"),
        (without_any, "claims_for_routed"),
    ] {
        let (mut window, _) = there_with(opened, true);
        window.walks(FOLLOW);
        for _ in 0..3 {
            window.walks("Next");
        }
        window.walks("Go into it: 1 step with slug");
        assert!(window.at().contains("nextRefusedAnswer"));
        window.tab_to("Map");
        window.press(egui::Key::B);
        window.wait();
        assert!(window.here().contains(here), "{}", window.here());
        assert_eq!((window.at().as_str(), window.lit()), ("", None));
        window.press(egui::Key::B);
        window.wait();
        assert!(window.here().contains("!next.ok"), "{}", window.here());
        assert!(window.at().contains("nextRefusedAnswer") && window.draws("1 of 1"));
        assert_eq!(window.lit(), Some(10));
    }
}

/// #565 in the window, in `is_alone`, which only the head has and which came from `was_there`. The
/// service hands out the code of both, whether it could compare their steps or not.
fn there_moved(is_compared: bool) -> Window {
    let mut making = pull_request_565();
    let calls = &mut making.files[0];
    for (at, row) in ["fn is_alone() {", "", "}"].into_iter().enumerate() {
        calls.rows[at + 10] = format!("+{row}");
    }
    *calls = calls.clone().function("is_alone", "fn is_alone() {");
    let state = making.state();
    let old = Arc::new(FunctionId {
        path: RepoPath::new(CALLS).unwrap(),
        name: QualifiedName::new("was_there").unwrap(),
    });
    let came_from = CameFrom {
        function: old.clone(),
        kind: OriginKind::Moved,
    };
    let opened = OpenedPullRequest {
        origins: Arc::new([(function_id("is_alone"), came_from)].into_iter().collect()),
        ..OpenedPullRequest::clone(&state.opened)
    };
    let state = PullRequestState {
        opened: Arc::new(opened),
        ..state
    };
    let of = state.id().clone();
    let mut window = with(&state);
    window.serve_diff_of(&making);
    // The list and the diff say it as the map does.
    let rows = window.touched_rows();
    let its = rows.iter().find(|row| row.starts_with("function is_alone"));
    assert_eq!(
        its.unwrap(),
        "function is_alone, moved from was_there, +3 −0, in this step"
    );
    assert!(window.has(
        Role::Button,
        "function is_alone, new function, moved from was_there, +3 −0"
    ));
    window.open_map("is_alone");
    window.asked();
    let steps = if is_compared {
        whole()
    } else {
        OpenedFunction::Whole(in_place(Sides::Head(publishing())))
    };
    let compared_with = is_compared.then(|| {
        Arc::new(ComparedWith {
            function: old,
            hides_a_change: false,
        })
    });
    let read = ReadInside::of(function_id("is_alone"), Arc::new(steps));
    let read = read.with_origin(compared_with);
    window.read(&of, "is_alone", read.with_sources(&of, sources(&of)));
    window
}

/// A value goes on through the old Function, whose code is beside it.
#[test]
fn of_a_function_that_moved_before_has_the_one_it_came_from() {
    let mut window = there_moved(true);
    assert_eq!(window.here(), "is_alone");
    assert!(window.tells_part("function is_alone, moved from was_there"));
    window.walks(FOLLOW);
    window.walks("Next");
    assert!(window.draws("Head line 5"));
    window.click("Before");
    window.wait();
    assert_eq!(window.here(), "was_there");
    assert!(window.draws("Base line 5") && !window.draws("Head line 5"));
    assert!(window.draws("2 of 13") && !window.tells_part("not in this version"));
    window.walks("Next");
    assert!(window.at().contains(STOPS[2].0) && window.draws("Base line 7"));
}

/// The code and the steps are always of the same Function.
#[test]
fn of_one_that_could_not_be_compared_before_shows_neither_steps_nor_code() {
    let mut window = there_moved(false);
    assert!(window.tells_part("function is_alone, moved from was_there"));
    for is_followed in [false, true] {
        if is_followed {
            window.walks(FOLLOW);
            assert!(window.draws("Head line 4"));
        }
        window.click("Before");
        window.wait();
        assert_eq!(window.here(), "is_alone, not in this version");
        assert!(!window.draws("Base line 4"));
        let why = "This function isn't in the version before.".to_owned();
        assert_eq!(window.told().contains(&why), is_followed);
        window.click("After");
        window.wait();
    }
}

#[test]
fn the_way_leads_out_of_a_step() {
    let (mut window, _) = followed();
    for _ in 0..3 {
        window.walks("Next");
    }
    let stop = window.at();
    window.walks("Go into it: 1 step with slug");
    window.click("claims_for_routed");
    window.wait();
    assert_eq!(window.at(), stop);
    assert!(window.draws("4 of 13") && window.is_followed());
}

#[test]
fn without_a_version_or_its_code_the_pane_says_so_and_the_walk_goes_on() {
    let new = || OpenedFunction::Whole(in_place(Sides::Head(publishing())));
    let (mut window, _) = there_with(new(), false);
    window.walks(FOLLOW);
    let cant = "The code of this function can't be read.";
    assert!(window.told().contains(&cant.to_owned()));
    window.walks("Next");
    assert!(window.draws("2 of 13"));
    // That of another Pull request is not shown beside the steps of this one.
    let mut making = pull_request_565();
    making.head = 'c';
    let making = making.state();
    let other = |_: &PullRequestId| Some(sources(making.id()));
    let (mut others, _) = there_beside(&state_565(), "claims_for_routed", new(), other);
    others.walks(FOLLOW);
    assert!(others.told().contains(&cant.to_owned()));
    // Both versions have it by what is on the map, so neither lacks it.
    window.tab_to("Map");
    window.press(egui::Key::B);
    assert!(window.told().contains(&cant.to_owned()));
    // One that is new, and one that is gone. The card says the same there, so what counts is that
    // the pane no longer says that it can't be read.
    let gone = || OpenedFunction::Whole(in_place(Sides::Base(publishing())));
    for (sign, opened, lacks) in [("+", new(), Side::Base), ("-", gone(), Side::Head)] {
        let mut making = pull_request_565();
        let calls = &mut making.files[0];
        for (at, row) in ["fn is_alone() {", "", "}"].into_iter().enumerate() {
            calls.rows[at + 10] = format!("{sign}{row}");
        }
        *calls = calls.clone().function("is_alone", "fn is_alone() {");
        let (mut window, _) = there_in(&making.state(), "is_alone", opened, false);
        if lacks == Side::Head {
            window.click("Before");
        }
        window.walks(FOLLOW);
        assert!(window.told().contains(&cant.to_owned()));
        window.tab_to("Map");
        window.press(egui::Key::B);
        let version = if lacks == Side::Base {
            "before"
        } else {
            "after"
        };
        let why = format!("This function isn't in the version {version}.");
        let told = window.told();
        assert!(
            told.contains(&why) && !told.contains(&cant.to_owned()),
            "{told:?}"
        );
    }
    let in_part = OpenedFunction::InPart {
        inside: in_place(Sides::Head(publishing())),
        missing: Side::Base,
        reason: NotOpened::NotUnderstood,
    };
    let (mut window, _) = there_with(in_part, true);
    window.walks(FOLLOW);
    window.walks("Next");
    window.tab_to("Map");
    window.press(egui::Key::B);
    assert!(window.draws("Base line 1"));
    assert_eq!(window.lit(), None);
    window.press(egui::Key::B);
    window.wait();
    assert!(window.draws("2 of 13"));
}

// What ends it.

/// The diff is then where it was, with the same rows folded.
#[test]
fn what_ends_it_brings_the_diff_back_as_it_was() {
    type End = fn(&mut Window);
    let ends: [(&str, End); 4] = [
        ("the input", |window| window.click(SLUG)),
        ("out of the Function", |window| {
            window.tab_to("Map");
            window.press(egui::Key::Escape);
        }),
        ("to the list", |window| window.click("What was touched")),
        ("the Step you are in", |window| {
            let row = window.rows().swap_remove(0);
            window.click_row(&row);
        }),
    ];
    for (name, end) in ends {
        let is_out = name == "out of the Function" || name == "to the list";
        let (mut window, _) = there();
        window.panes_asked();
        let rows = window.rows_at_the_top(12);
        let unfollowed = window.fills();
        window.walks(FOLLOW);
        assert!(window.is_followed());
        let faint = &window.fills() - &unfollowed;
        assert!(!faint.is_empty());
        end(&mut window);
        window.wait();
        assert!(!window.is_followed(), "{name}");
        assert_eq!(window.rows_at_the_top(12), rows, "{name}");
        assert_eq!(window.has(Role::Tree, super::open::LIST), is_out);
        if is_out {
            window.open_map("claims_for_routed");
            assert!(!window.is_followed(), "{name}");
        }
        let mut left = &window.fills() & &faint;
        // The step you were at is still selected.
        left.remove(&egui::Color32::WHITE.to_array());
        assert!(left.is_empty(), "{name}: {left:?}");
        // The walk asked for nothing.
        let asked = window.panes_asked();
        assert!(
            asked.iter().all(|it| !matches!(it, PaneAsk::Walk(..))),
            "{name}: {asked:?}"
        );
    }
}

/// The list has no value to follow. Its map opens anew, so you can begin again.
#[test]
fn going_to_the_list_ends_it() {
    let (mut window, _) = there();
    let rows = window.rows_at_the_top(12);
    window.walks(FOLLOW);
    window.click("What was touched");
    window.wait();
    assert!(!window.has(Role::ListBox, "Map"));
    assert!(!window.is_followed());
    assert_eq!(window.rows_at_the_top(12), rows);
    window.open_map("claims_for_routed");
    assert!(!window.is_followed());
    window.walks(FOLLOW);
    assert!(window.is_followed() && window.draws("1 of 13"));
}

#[test]
fn what_leads_the_diff_somewhere_ends_it_and_what_does_not_leaves_it() {
    let (mut window, of) = followed();
    window.click("Understood");
    assert!(window.is_followed());
    let asked = window.panes_asked();
    assert!(
        matches!(&asked[..], [PaneAsk::Walk(id, Command::SetUnderstood(_))] if *id == of),
        "{asked:?}"
    );
    window.answer(|shell, notes| shell.answered(notes.last(), Ok(())));
    window.click("Next step");
    assert!(!window.is_followed());
    let asked = window.panes_asked();
    assert!(
        matches!(&asked[..], [PaneAsk::Walk(_, Command::MoveMarker(_))]),
        "{asked:?}"
    );
}

/// Also if the Step is the one that you are in, so that the Marker stays.
#[test]
fn going_through_the_code_ends_it() {
    let narration = Command::SetNarration {
        step: StepNumber::new(1).unwrap(),
        text: "What changed".to_owned(),
        annotations: vec![AnnotationDraft {
            side: Side::Head,
            path: CALLS.to_owned(),
            first: 470,
            last: 470,
            part: None,
            words: "Here.".to_owned(),
        }],
        by: "Claude".to_owned(),
    };
    let state = after(&state_565(), narration);
    let (mut window, _) = there_in(&state, "claims_for_routed", whole(), true);
    window.walks(FOLLOW);
    assert!(window.is_followed());
    window.click("Go through the code (1)");
    // The bar of the notes stands where `Whole file` does otherwise.
    assert!(!window.has(Role::Group, CODE));
}

#[test]
fn another_function_ends_it_and_so_does_the_description() {
    let (mut window, _) = followed();
    window.click("About this pull request");
    assert!(!window.has(Role::Group, CODE));
    window.press(egui::Key::Escape);
    window.wait();
    assert!(!window.is_followed());
    let (mut window, _) = followed();
    window.click("What was touched");
    window.open_map("claims_for_call");
    assert!(!window.is_followed());
    // Back in there it begins anew.
    window.press(egui::Key::Escape);
    window.open_map("claims_for_routed");
    assert!(!window.is_followed());
    assert_eq!(window.part_named(FOLLOW).len(), 1);
}

/// Claude can move the Marker meanwhile. Then the diff is that of the new Step, once it is there.
#[test]
fn claude_leaves_it_as_it_is() {
    let (mut window, _) = followed();
    window.walks("Next");
    let at = window.at();
    let next = StepNumber::new(2).unwrap();
    let moved = after(&state_565(), Command::MoveMarker(next));
    window.answer(|shell, _| shell.update(moved));
    window.wait();
    assert!(window.is_followed());
    assert_eq!(window.at(), at);
    assert_eq!(window.panes_asked(), []);
    window.click(SLUG);
    let of = state_565().id().clone();
    assert_eq!(window.panes_asked(), [PaneAsk::Diff(of, 2)]);
}
