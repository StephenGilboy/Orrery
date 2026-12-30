//! A new Function that came from another, on both sides of the map (D-183, D-206).

use app::zoom::Following;
use core_rules::inside::{Inside, InsideParts, NotOpened, Sides, Symbol};
use core_rules::model::{FunctionId, QualifiedName, RepoPath};
use core_rules::world::Presence;
use egui::Event;
use service::api::inside::{ComparedWith, OpenedFunction};
use service::open::{CameFrom, OriginKind, Origins};

use super::asking::HIDDEN;
use super::below::{SIZE, below};
use super::hand::Hand;
use super::inside::{made, opened, solid_at, whole};
use super::insides::generated_lines;
use super::moved::marks;
use super::told::{PAGE, items, selected_in, texts};
use super::way::{drawn, hand_on, names, place_of};
use super::*;

const COMES: &str = "function:app/src/both.rs//comes";
const FILE: &str = "file:app/src/both.rs";
const OLD: &str = "Page::publish";
const LACKING: &str = "not in this version";

/// The map in front of this, where `comes` came from this one.
fn from(old: &str, kind: OriginKind, on: Camera, side: Side) -> Zoom {
    let mut zoom = zoom(&EDITED, on, side);
    zoom.name_origins(Arc::new(origins(old, kind)));
    zoom
}

fn origins(old: &str, kind: OriginKind) -> Origins {
    let function = Arc::new(old_id(old));
    [(id(COMES), CameFrom { function, kind })]
        .into_iter()
        .collect()
}

fn old_id(name: &str) -> FunctionId {
    FunctionId {
        path: RepoPath::new("app/src/was.rs").unwrap(),
        name: QualifiedName::new(name).unwrap(),
    }
}

/// The same once its steps were compared with those of the old one.
fn compared(old: &str, kind: OriginKind, on: Camera, side: Side) -> Zoom {
    let mut zoom = from(old, kind, on, side);
    with_steps(&mut zoom, old, &before_and_after(), false);
    zoom
}

/// Gives `comes` these steps, those before being of this one.
fn with_steps(zoom: &mut Zoom, old: &str, opened: &OpenedFunction, hides_a_change: bool) {
    let old = ComparedWith {
        function: Arc::new(old_id(old)),
        hides_a_change,
    };
    zoom.show_inside(read(&id(COMES), opened).with_origin(Some(Arc::new(old))));
}

fn before() -> InsideParts {
    made(1, &[(Symbol::Cube, "f"), (Symbol::Cube, "g")], true)
}

fn after() -> InsideParts {
    let steps = ["f", "gate", "g"].map(|name| (Symbol::Cube, name));
    made(1, &steps, true)
}

fn before_and_after() -> OpenedFunction {
    whole(before(), after())
}

/// `comes` alone, taken apart, as when the old one can't be.
fn alone() -> OpenedFunction {
    let inside = Inside::new(generated_lines(), after()).unwrap();
    OpenedFunction::Whole(opened(Sides::Head(inside)))
}

fn function() -> Camera {
    on(COMES)
}

/// What a reader hears of it on the floor of its File, which is also the line below the map.
fn told(make: impl Fn() -> Zoom) -> String {
    let selected = || {
        let mut zoom = make();
        zoom.select(Some(id(COMES)));
        zoom
    };
    let heard = selected_in(selected());
    assert_eq!(below(&mut selected(), SIZE).words, heard);
    heard
}

#[test]
fn the_words_name_the_other_one_on_both_sides() {
    use OriginKind::{Copied, Moved};
    for (kind, side, is_compared, words) in [
        (
            Moved,
            Side::Head,
            true,
            "function comes, moved from Page::publish, in this step",
        ),
        (
            Moved,
            Side::Base,
            true,
            "function Page::publish, moved to comes, in this step",
        ),
        (
            Copied,
            Side::Head,
            true,
            "function comes, most of its code is from Page::publish, in this step",
        ),
        (
            Copied,
            Side::Base,
            true,
            "function Page::publish, most of its code is in comes too, in this step",
        ),
        // Nobody knows yet whether the old one can be shown.
        (
            Moved,
            Side::Head,
            false,
            "function comes, moved from Page::publish, in this step",
        ),
        (
            Moved,
            Side::Base,
            false,
            "function comes, moved from Page::publish, in this step, not in this version",
        ),
        (
            Copied,
            Side::Base,
            false,
            "function comes, most of its code is from Page::publish, in this step, not in this version",
        ),
    ] {
        let make = if is_compared { compared } else { from };
        assert_eq!(told(|| make(OLD, kind, on(FILE), side)), words);
    }
}

/// The others are told as ever, and so is this one without an origin.
#[test]
fn nothing_else_is_said_to_come_from_anywhere() {
    for side in [Side::Base, Side::Head] {
        let with = items(compared(OLD, OriginKind::Moved, on(FILE), side));
        let without = items(zoom(&EDITED, on(FILE), side));
        assert_eq!(with.len(), 4);
        for (with, without) in with.iter().zip(&without) {
            let is_it = without.0.starts_with("function comes, new");
            assert_eq!(with.0 != without.0, is_it, "{with:?} {without:?}");
            assert_eq!(with.1, without.1);
        }
    }
}

#[test]
fn on_before_it_has_the_old_name_on_the_map_and_in_the_row_above_it() {
    for (is_compared, side, name, last) in [
        (true, Side::Head, "comes", "comes"),
        (true, Side::Base, OLD, "publish"),
        (false, Side::Head, "comes", "comes"),
        (false, Side::Base, "comes", "comes"),
    ] {
        let make = if is_compared { compared } else { from };
        let is_lacking = !is_compared && side == Side::Base;
        let mut hand = hand_on(make(OLD, OriginKind::Moved, on(FILE), side));
        for one in ["comes", "publish"] {
            assert_eq!(drawn(&hand).contains(&one.to_owned()), one == last, "{one}");
        }
        // Its whole name, which stands there once it is selected.
        hand.zoom.select(Some(id(COMES)));
        hand.waits();
        assert!(
            drawn(&hand).contains(&name.to_owned()),
            "{:?}",
            drawn(&hand)
        );

        let hand = hand_on(make(OLD, OriginKind::Moved, function(), side));
        assert_eq!(names(&hand)[3], name);
        assert_eq!(drawn(&hand).iter().any(|it| it == LACKING), is_lacking);
        let way = texts(make(OLD, OriginKind::Moved, function(), side)).remove(0);
        let end = if is_lacking {
            ", not in this version"
        } else {
            ""
        };
        assert_eq!(
            way,
            format!("You are in Polyphony › app › both.rs › {name}{end}")
        );
    }
}

/// With an old one of the same name nothing but the steps tells the sides apart.
#[test]
fn its_floor_on_before_is_that_of_one_that_was_there() {
    let floor = |make: fn(&str, OriginKind, Camera, Side) -> Zoom, side| {
        let mut zoom = make("comes", OriginKind::Moved, function(), side);
        let shapes = shapes(&mut zoom, PANE);
        let fills = shapes.iter().filter_map(|shape| match shape {
            Shape::Path(path) if path.fill != Color32::TRANSPARENT => Some(path.fill),
            _ => None,
        });
        let fills: Vec<_> = fills.collect();
        let is_dash = |shape: &&Shape| matches!(shape, Shape::LineSegment { stroke, .. } if stroke.color == look::CHANGED_EDGE);
        let dashes = shapes.iter().filter(is_dash);
        (fills, dashes.count())
    };
    let (after, on_after) = floor(compared, Side::Head);
    let (before, of_gate) = floor(compared, Side::Base);
    // Those of the System, the group, the File and itself.
    assert_eq!(after[..4], before[..4]);
    let (lacking, all) = floor(from, Side::Base);
    assert_eq!(lacking, before[..3]);
    // Only the step that is new has them, and else the whole floor.
    let counts = [on_after, of_gate, all];
    assert!(counts.is_sorted_by(|one, next| one < next), "{counts:?}");
}

/// In front of its File it is a closed block, which is flat only where the Commit lacks it.
#[test]
fn as_a_closed_block_it_is_a_solid_on_before() {
    let (all, screen) = solids(&EDITED, &on(FILE), PANE);
    let it = all.iter().find(|it| it.id == id(COMES)).unwrap();
    let top = screen.top(it);
    let low = it.outline.iter().map(|corner| screen.at(*corner, 0.0));
    let [top_edge, low_edge] = [top.clone(), low.collect()].map(|corners: Vec<Pos2>| {
        let front = corners.iter().map(|corner| corner.y);
        front.fold(0.0, f32::max)
    });
    let middle = Rect::from_points(&top).center().x;
    let front = pos2(middle, (top_edge + low_edge) / 2.0);
    for is_compared in [true, false] {
        let make = if is_compared { compared } else { from };
        let map = || make("comes", OriginKind::Moved, on(FILE), Side::Base);
        let mut hand = Hand::on(map(), PANE);
        hand.waits();
        assert_eq!(solid_at(hand.shapes(), &top).is_some(), is_compared);
        hand.zoom.select(Some(id(COMES)));
        hand.waits();
        // The line goes around all of it, or around the top alone.
        let [line] = marks(&hand).try_into().unwrap();
        let around = Rect::from_points(&line).bottom();
        let off = [top_edge, low_edge].map(|edge| (edge - around).abs());
        assert_eq!(off[1] < off[0], is_compared, "{off:?}");
        let mut hand = Hand::on(map(), PANE);
        let gone_into = hand.clicks(front).gone_into;
        assert_eq!(gone_into == Some(id(COMES)), is_compared, "{gone_into:?}");
    }
}

#[test]
fn its_steps_are_those_of_the_old_one_and_only_the_new_one_is_marked() {
    let words = |side| {
        let all = items(compared(OLD, OriginKind::Moved, function(), side));
        all.into_iter().map(|(words, ..)| words).collect::<Vec<_>>()
    };
    let rest = ["goes in a1: T", "step f", "step g", "comes out R"];
    for (side, gate) in [
        (Side::Head, "step gate, new"),
        (Side::Base, "step gate, new, not in this version"),
    ] {
        let words = words(side);
        assert_eq!(words[2], gate);
        assert_eq!(
            [&words[0], &words[1], &words[3], &words[4]],
            rest.each_ref()
        );
    }
}

/// The World calls it new, so only the answer knows this.
#[test]
fn a_change_that_nothing_drawn_shows_is_said_of_it_too() {
    for (is_hidden, side) in [
        (true, Side::Base),
        (true, Side::Head),
        (false, Side::Base),
        (false, Side::Head),
    ] {
        let make = |on| {
            let mut zoom = from(OLD, OriginKind::Moved, on, side);
            with_steps(&mut zoom, OLD, &whole(before(), before()), is_hidden);
            zoom
        };
        assert_eq!(
            texts(make(function())).remove(0).ends_with(HIDDEN),
            is_hidden
        );
        let words = below(&mut make(function()), SIZE).words;
        assert_eq!(words.ends_with(HIDDEN), is_hidden, "{words}");
    }
    // Of one that nothing was compared with, nobody says so.
    let mut zoom = from(OLD, OriginKind::Moved, function(), Side::Head);
    zoom.show_inside(read(&id(COMES), &alone()));
    assert!(!below(&mut zoom, SIZE).words.contains(HIDDEN));
}

/// It can't be shown beside the old one, so all is as for a new one, and the words still say where
/// it came from.
#[test]
fn if_the_old_one_cannot_be_taken_apart_before_lacks_it() {
    for side in [Side::Head, Side::Base] {
        let make = |on| {
            let mut zoom = from(OLD, OriginKind::Moved, on, side);
            zoom.show_inside(read(&id(COMES), &alone()));
            zoom
        };
        let words = told(|| make(on(FILE)));
        assert!(words.starts_with("function comes, moved from Page::publish"));
        assert_eq!(words.ends_with(LACKING), side == Side::Base);
        assert_eq!(
            texts(make(function()))[0].ends_with(LACKING),
            side == Side::Base
        );
        for (words, ..) in items(make(function())) {
            assert_eq!(words.contains(LACKING), side == Side::Base, "{words}");
            assert!(words.contains("new"), "{words}");
        }
        assert_eq!(make(function()).opened().unwrap().1, Presence::OnlyHead);
    }
}

/// Whoever follows a value asks this.
#[test]
fn both_versions_have_it_once_it_is_compared() {
    for side in [Side::Head, Side::Base] {
        let mut zoom = compared(OLD, OriginKind::Moved, function(), side);
        let (function, presence, _) = zoom.opened().unwrap();
        assert_eq!((function, presence), (id(COMES), Presence::InBoth));
        zoom.follow(Some(Following {
            function: id(COMES),
            faint: BTreeSet::new(),
        }));
        assert_eq!(zoom.opened().unwrap().1, Presence::InBoth);
    }
}

#[test]
fn without_any_steps_both_sides_say_so_and_where_it_came_from() {
    let none = || made(0, &[], false);
    for (side, words) in [
        (Side::Head, "function comes, moved from Page::publish"),
        (Side::Base, "function Page::publish, moved to comes"),
    ] {
        let make = || {
            let mut zoom = from(OLD, OriginKind::Moved, function(), side);
            with_steps(&mut zoom, OLD, &whole(none(), none()), false);
            zoom
        };
        assert_eq!(texts(make())[1..], ["No steps to show here"]);
        assert!(below(&mut make(), SIZE).words.starts_with(words));
    }
    // One that can't be taken apart says why, as ever.
    let refused = OpenedFunction::Refused(Sides::Head(NotOpened::NoBody));
    let mut zoom = from(OLD, OriginKind::Moved, function(), Side::Head);
    zoom.show_inside(read(&id(COMES), &refused));
    assert_eq!(
        texts(zoom)[1..],
        ["This function is only declared, so it has no steps"]
    );
}

/// Whoever writes the Repository names both.
#[test]
fn odd_names_are_told_by_their_numbers_and_without_their_end() {
    let old = format!("a\u{202E}b\nc{}", "x".repeat(100_000));
    let old = old.as_str();
    let shown = |letters: usize| format!("a[U+202E]b[U+000A]c{}…", "x".repeat(letters));
    let whole = shown(995);
    let make = |on, side| compared(old, OriginKind::Moved, on, side);
    let words = told(|| make(on(FILE), Side::Head));
    assert_eq!(
        words,
        format!("function comes, moved from {whole}, in this step")
    );
    let words = told(|| make(on(FILE), Side::Base));
    assert_eq!(
        words,
        format!("function {whole}, moved to comes, in this step")
    );
    let way = texts(make(function(), Side::Base)).remove(0);
    assert!(way.ends_with(&format!(" › {whole}")));

    let mut hand = hand_on(make(function(), Side::Base));
    assert_eq!(names(&hand)[3], whole);
    hand.frame(vec![Event::PointerMoved(place_of(&hand, &whole).center())]);
    hand.time += 1.0;
    (0..3).for_each(|_| hand.waits());
    assert!(drawn(&hand).contains(&whole));
    let on_file = hand_on(make(on(FILE), Side::Base));
    for hand in [&hand, &on_file] {
        let texts = drawn(hand);
        assert!(
            texts.iter().any(|it| it.contains("a[U+202E]b")),
            "{texts:?}"
        );
        assert!(!texts.iter().any(|it| it.contains(['\u{202E}', '\n'])));
    }
}

/// The new one's name stands in the words of the old one.
#[test]
fn so_is_an_odd_name_that_it_has_now() {
    let new = format!("a\u{202E}b{}", "x".repeat(100_000));
    let functions = [("stays", Edit::Same), (new.as_str(), Edit::Added)];
    let file = MadeFile::new("app/src/both.rs", Edit::Changed, &functions);
    let world = Arc::new(world_of(&[("app", "app", 900)], 10, &[file]));
    let functions = &world.groups[0].files[0].functions;
    let it = functions.iter().find(|it| it.name.as_str() == new).unwrap();
    let it = it.thing.id.clone();
    for (kind, before, after) in [
        (OriginKind::Moved, "moved to ", ""),
        (OriginKind::Copied, "most of its code is in ", " too"),
    ] {
        let function = Arc::new(old_id("was"));
        let came_from = CameFrom {
            function: function.clone(),
            kind,
        };
        let old = ComparedWith {
            function,
            hides_a_change: false,
        };
        let mut zoom = zoom(&world, on(FILE), Side::Base);
        zoom.name_origins(Arc::new([(it.clone(), came_from)].into_iter().collect()));
        zoom.show_inside(read(&it, &before_and_after()).with_origin(Some(Arc::new(old))));
        zoom.select(Some(it.clone()));
        let shown = format!("a[U+202E]b{}…", "x".repeat(997));
        let words = format!("function was, {before}{shown}{after}, in this step");
        assert_eq!(selected_in(zoom), words);
    }
}

#[test]
fn the_design_page_has_the_words_for_where_it_came_from() {
    for words in [
        "function publishing, moved from publishPage",
        "function publishPage, moved to publishing",
        "function shareable_link_with, most of its code is from shareable_link",
        "function shareable_link, most of its code is in shareable_link_with too",
    ] {
        assert!(PAGE.contains(&format!("`{words}`")), "the page has {words}");
    }
}
