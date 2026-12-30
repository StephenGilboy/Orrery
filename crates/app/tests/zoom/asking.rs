//! When the map asks for the steps of a Function, what its floor says until they are there, and why
//! there are none (D-176).

use core_rules::inside::{Inside, InsideParts, NotOpened, Sides, Symbol};
use core_rules::world::{Changed, Presence};
use egui::{Key, MouseWheelSource};
use service::api::RepoError;
use service::api::inside::{OpenFunctionError, OpenedFunction};

use super::below::{SIZE, below};
use super::hand::{Hand, wheel};
use super::in_and_out::{calls, claims};
use super::inside::{made, opened, same, whole, words_on};
use super::insides::generated_lines;
use super::told::{PAGE, texts};
use super::*;

const READING: &str = "Reading the steps";
const NOTHING_YET: &str = "Nothing here yet";

fn with_a_step() -> OpenedFunction {
    same(made(1, &[(Symbol::Cube, "f")], true))
}

fn function(name: &str) -> BlockId {
    id(&format!("function:app/src/both.rs//{name}"))
}

/// The map in front of this one, which was asked for.
fn awaiting(name: &str) -> Zoom {
    let mut zoom = zoom(&EDITED, on(&function(name).to_string()), Side::Head);
    assert_eq!(zoom.wants_inside(), Some(function(name)));
    zoom
}

#[test]
fn a_function_is_asked_for_once_when_you_set_off_to_it() {
    let mut hand = Hand::on(zoom(&OF_565, on(&calls()), Side::Head), PANE);
    assert_eq!(hand.zoom.wants_inside(), None);
    hand.zoom.select(Some(id(&claims())));
    hand.types(Key::Tab);
    hand.types(Key::Enter);
    assert!(hand.zoom.is_moving());
    // Long before it is there.
    assert_eq!(hand.zoom.wants_inside(), Some(id(&claims())));
    assert!(hand.zoom.is_awaited(&id(&claims())));
    hand.arrives();
    assert_eq!(hand.zoom.wants_inside(), None);
    hand.zoom.show_inside(read(&id(&claims()), &with_a_step()));
    assert_eq!(hand.zoom.wants_inside(), None);
    assert!(!hand.zoom.is_awaited(&id(&claims())));
}

/// From where its floor begins to open, which is before you are in it.
#[test]
fn a_wheel_asks_as_soon_as_the_floor_begins_to_open() {
    // It is under the middle, but far away.
    let camera = Camera {
        size: 0.2,
        ..on(&claims())
    };
    let mut hand = Hand::on(zoom(&OF_565, camera, Side::Head), PANE);
    assert_eq!(hand.zoom.wants_inside(), None);
    hand.frame(vec![egui::Event::PointerMoved((PANE / 2.0).to_pos2())]);
    let mut sizes = vec![];
    for _ in 0..200 {
        hand.frame(vec![wheel(MouseWheelSource::Wheel, vec2(0.0, 5.0))]);
        let (all, _) = solids(&OF_565, hand.zoom.camera(), PANE);
        let size = all.iter().find(|it| it.id == id(&claims())).unwrap().size;
        sizes.push(size);
        if let Some(wanted) = hand.zoom.wants_inside() {
            assert_eq!(wanted, id(&claims()));
            break;
        }
    }
    // D-147: a floor opens from 0.34 to 0.74 of the pane, and you are in it from 0.54 on.
    let size = *sizes.last().unwrap();
    assert!(size > 0.34 && size < 0.54, "{sizes:?}");
    assert!(sizes[..sizes.len() - 1].iter().all(|it| *it <= 0.34));
}

#[test]
fn nothing_else_is_asked_for() {
    for thing in ["system:", "file:app/src/both.rs", "file:app/README.md"] {
        let mut zoom = zoom(&EDITED, on(thing), Side::Head);
        assert_eq!(zoom.wants_inside(), None, "{thing}");
    }
    // What the World lacks is never waited for.
    let mut zoom = zoom(&EDITED, on("system:"), Side::Head);
    zoom.say_why_not(&id(&claims()), OpenFunctionError::NoThread);
    zoom.say_why_not(&id("file:app/src/both.rs"), OpenFunctionError::NoThread);
    assert!(!zoom.is_awaited(&id(&claims())));
}

#[test]
fn the_floor_says_that_the_steps_are_read_until_they_are_there() {
    let mut zoom = zoom(&EDITED, on(&function("changes").to_string()), Side::Head);
    assert_eq!(words_on(from_same(&zoom)), [NOTHING_YET]);
    zoom.wants_inside();
    let mut hand = Hand::on(zoom, PANE);
    let line = empty::lines(hand.shapes());
    assert_eq!(line.len(), 1);
    assert_eq!(line[0].text, READING);
    hand.zoom
        .show_inside(read(&function("changes"), &with_a_step()));
    hand.waits();
    assert!(empty::lines(hand.shapes()).is_empty());
    assert_eq!(texts(awaiting("changes"))[1..], [READING]);
}

/// Another map from the same place, which asked for nothing.
fn from_same(other: &Zoom) -> Zoom {
    zoom(&EDITED, other.camera().clone(), Side::Head)
}

/// So an answer is dropped by whoever asks [`Zoom::is_awaited`].
#[test]
fn only_the_last_function_is_waited_for() {
    let mut zoom = awaiting("changes");
    // Out to the File and in again, it is still on its way.
    zoom.look_from(on("file:app/src/both.rs"));
    assert_eq!(zoom.wants_inside(), None);
    assert!(zoom.is_awaited(&function("changes")));
    zoom.look_from(on(&function("changes").to_string()));
    assert_eq!(zoom.wants_inside(), None);
    // Another one takes its place, and it has to be asked for anew.
    zoom.look_from(on(&function("stays").to_string()));
    assert_eq!(zoom.wants_inside(), Some(function("stays")));
    assert!(!zoom.is_awaited(&function("changes")));
    zoom.look_from(on(&function("changes").to_string()));
    assert_eq!(zoom.wants_inside(), Some(function("changes")));
    // So it does if it is known already.
    zoom.show_inside(read(&function("changes"), &with_a_step()));
    zoom.look_from(on(&function("stays").to_string()));
    assert_eq!(zoom.wants_inside(), Some(function("stays")));
    zoom.look_from(on(&function("changes").to_string()));
    assert_eq!(zoom.wants_inside(), None);
    assert!(!zoom.is_awaited(&function("stays")));
}

/// Also that one can't be opened is known.
#[test]
fn the_last_two_functions_are_there_at_once_and_a_third_is_asked_for() {
    let refused = OpenedFunction::Refused(Sides::Head(NotOpened::NoBody));
    let mut zoom = awaiting("changes");
    zoom.show_inside(read(&function("changes"), &refused));
    let mut goes = |name: &str, is_asked: bool| {
        zoom.look_from(on(&function(name).to_string()));
        let wanted = zoom.wants_inside();
        assert_eq!(wanted, is_asked.then(|| function(name)), "{name}");
        if is_asked {
            zoom.show_inside(read(&function(name), &with_a_step()));
        }
    };
    goes("comes", true);
    goes("changes", false);
    // The one that you were in longer ago gives way, and not the one that was asked for first.
    goes("stays", true);
    goes("changes", false);
    goes("comes", true);
    goes("stays", true);
}

const REASONS: [(NotOpened, &str); 6] = [
    (
        NotOpened::NoSuchFunction,
        "Orrery can't find this function in its file",
    ),
    (
        NotOpened::NoBody,
        "This function is only declared, so it has no steps",
    ),
    (
        NotOpened::NotUnderstood,
        "Orrery can't make sense of this function's code",
    ),
    (
        NotOpened::TooManySteps,
        "This function has more than 2,000 steps, which is too many to show",
    ),
    (
        NotOpened::TooDeep,
        "This function has steps more than 32 deep, which is too deep to show",
    ),
    (
        NotOpened::TooMuchUsed,
        "The steps of this function use more than Orrery can follow",
    ),
];

/// What the floor and a reader say with this for `changes`, and what stands below the map.
fn said(opened: &OpenedFunction, side: Side) -> [String; 2] {
    let shown = || {
        let mut zoom = awaiting("changes");
        zoom.show_side(side);
        zoom.show_inside(read(&function("changes"), opened));
        zoom
    };
    let drawn = words_on(shown());
    assert_eq!(texts(shown())[1..], drawn);
    let below = below(&mut shown(), SIZE);
    // The same code would give the same answer.
    assert_eq!(below.button, None);
    [drawn.join("|"), below.words]
}

#[test]
fn a_function_that_cannot_be_opened_says_why() {
    let of = "function changes, its code changed, in this step";
    for (at, (reason, words)) in REASONS.into_iter().enumerate() {
        let (other, others) = REASONS[(at + 1) % REASONS.len()];
        let both = OpenedFunction::Refused(Sides::Both {
            base: reason,
            head: other,
        });
        assert_eq!(said(&both, Side::Base), [words, of]);
        assert_eq!(said(&both, Side::Head), [others, of]);
        // A Commit that lacks the Function has no reason of its own.
        for one in [Sides::Base(reason), Sides::Head(reason)] {
            for side in [Side::Base, Side::Head] {
                assert_eq!(said(&OpenedFunction::Refused(one.clone()), side)[0], words);
            }
        }
        let inside = Inside::new(generated_lines(), made(1, &[], false)).unwrap();
        let in_part = OpenedFunction::InPart {
            inside: opened(Sides::Base(inside)),
            missing: Side::Head,
            reason,
        };
        let expected = format!("The steps in this version can't be shown. {words}.");
        assert_eq!(said(&in_part, Side::Head)[0], expected);
        assert_eq!(said(&in_part, Side::Base)[0], "");
        assert!(PAGE.contains(&format!("`{words}`")), "{words}");
    }
}

/// Each has room on the map of a window of the default size, and in one a third narrower.
#[test]
fn the_longest_reason_has_room_on_the_floor() {
    let inside = Inside::new(generated_lines(), made(1, &[], false)).unwrap();
    let in_part = OpenedFunction::InPart {
        inside: opened(Sides::Base(inside)),
        missing: Side::Head,
        reason: NotOpened::TooDeep,
    };
    for width in [580.0, 387.0] {
        let mut zoom = awaiting("changes");
        zoom.show_inside(read(&function("changes"), &in_part));
        let shapes = shapes(&mut zoom, vec2(width, 600.0));
        assert_eq!(empty::lines(&shapes).len(), 1, "{width}");
    }
}

#[test]
fn what_failed_can_be_tried_again_where_that_can_help() {
    let gone = RepoError::NotARepository("/tmp/x".into());
    let because = gone.to_string();
    for (error, words, can_help) in [
        (
            OpenFunctionError::NoThread,
            "your computer can't do one more thing at once right now",
            true,
        ),
        (OpenFunctionError::Repo(gone), &because, true),
        (
            OpenFunctionError::UnknownFunction(function("changes")),
            "neither version has this function",
            false,
        ),
        (OpenFunctionError::NotOpen, "no pull request is open", false),
    ] {
        let failed = || {
            let mut zoom = awaiting("changes");
            zoom.say_why_not(&function("changes"), error.clone());
            assert_eq!(zoom.wants_inside(), None);
            zoom
        };
        let words = format!("The steps can't be read: {words}");
        assert_eq!(words_on(failed()), [words.as_str()]);
        assert_eq!(texts(failed())[1..], [words]);
        let button = below(&mut failed(), SIZE).button;
        assert_eq!(button.as_deref(), can_help.then_some("Try again"));
    }
}

/// Presses the button of this name below the map, and gives what the window hears.
pub fn presses(zoom: &mut Zoom, name: &str) -> Vec<BlockId> {
    use egui_kittest::kittest::Queryable;
    let mut heard = vec![];
    let mut harness = Harness::builder()
        .with_size(SIZE)
        .with_context_setup(|context| context.set_fonts(look::fonts()))
        .build_ui(|ui| heard.extend(zoom.show_below(ui, &BTreeSet::new())));
    harness.run();
    harness.get_by_label(name).click();
    harness.run();
    drop(harness);
    heard
}

/// In place of the way to its Step, which isn't what you press then.
#[test]
fn trying_again_asks_again_and_goes_nowhere() {
    let mut zoom = awaiting("changes");
    let other = *EDITED.steps.last().unwrap();
    zoom.go_to(other);
    zoom.say_why_not(&function("changes"), OpenFunctionError::NoThread);
    assert_eq!(below(&mut zoom, SIZE).button.as_deref(), Some("Try again"));
    assert_eq!(presses(&mut zoom, "Try again"), []);
    assert_eq!(zoom.wants_inside(), Some(function("changes")));
    zoom.show_inside(read(&function("changes"), &with_a_step()));
    assert_eq!(zoom.wants_inside(), None);
}

/// The button is about the floor that you are in front of, whatever is selected, or a press would
/// ask nothing.
#[test]
fn outside_the_function_there_is_nothing_to_try_again() {
    let mut zoom = awaiting("changes");
    zoom.say_why_not(&function("changes"), OpenFunctionError::NoThread);
    let mut hand = Hand::on(zoom, PANE);
    hand.zoom.go_into(&id("file:app/src/both.rs"));
    hand.arrives();
    hand.zoom.select(Some(function("changes")));
    let button = |hand: &mut Hand| below(&mut hand.zoom, SIZE).button;
    assert_eq!(button(&mut hand), None);
    let its = EDITED.steps.first().unwrap();
    let other = *EDITED.steps.last().unwrap();
    assert_ne!(*its, other);
    hand.zoom.go_to(other);
    assert_eq!(button(&mut hand), Some(format!("Go to step {its}")));
    // Coming back to it is no question by itself, and there it can be tried again.
    hand.zoom.go_into(&function("changes"));
    assert_eq!(hand.zoom.wants_inside(), None);
    hand.arrives();
    assert_eq!(button(&mut hand).as_deref(), Some("Try again"));
    // Also while something else is selected, and it asks for the one whose floor you see.
    let file = id("file:app/src/both.rs");
    hand.zoom.select(Some(file.clone()));
    assert_eq!(presses(&mut hand.zoom, "Try again"), []);
    assert_eq!(hand.zoom.wants_inside(), Some(function("changes")));
    assert_eq!(hand.zoom.selected(), Some(&file));
}

/// Where the reason stands on the floor, there is the button: on the way there, and as soon as the
/// floor begins to open under a wheel.
#[test]
fn it_can_be_tried_again_from_when_the_floor_begins_to_open() {
    let mut zoom = awaiting("changes");
    zoom.say_why_not(&function("changes"), OpenFunctionError::NoThread);
    let mut hand = Hand::on(zoom, PANE);
    let file = id("file:app/src/both.rs");
    hand.zoom.go_into(&file);
    hand.arrives();
    hand.zoom.go_into(&function("changes"));
    hand.waits();
    assert!(hand.zoom.is_moving());
    let button = |zoom: &mut Zoom| below(zoom, SIZE).button;
    assert_eq!(button(&mut hand.zoom).as_deref(), Some("Try again"));
    for (size, can) in [(0.33, false), (0.35, true), (0.53, true), (1.0, true)] {
        hand.zoom.look_from(Camera {
            size,
            ..on("function:app/src/both.rs//changes")
        });
        let is_there = button(&mut hand.zoom).as_deref() == Some("Try again");
        assert_eq!(is_there, can, "{size}");
    }
}

// Acceptance 6.

pub const HIDDEN: &str = ", something that isn't drawn here changed";

/// `changes` with these before and after.
fn told_with(name: &str, inside: &OpenedFunction) -> [String; 2] {
    let shown = || {
        let mut zoom = awaiting(name);
        zoom.show_inside(read(&function(name), inside));
        zoom
    };
    let way = texts(shown()).remove(0);
    [way, below(&mut shown(), SIZE).words]
}

#[test]
fn a_change_that_nothing_drawn_shows_is_said() {
    let one = || made(1, &[(Symbol::Cube, "f")], true);
    let other = || made(1, &[(Symbol::Cube, "g")], true);
    let constant = InsideParts {
        text: insides::text("{ other }"),
        ..one()
    };
    let changes = EDITED.groups.iter().flat_map(|group| &group.files);
    let changes = changes.flat_map(|file| &file.functions);
    let changes = changes.filter(|it| it.thing.id == function("changes"));
    let its: Vec<_> = changes
        .map(|it| (it.thing.changed, it.thing.presence))
        .collect();
    assert_eq!(its, [(Changed::Code, Presence::InBoth)]);
    for (name, inside, is_said) in [
        ("changes", same(one()), true),
        ("changes", whole(one(), constant.clone()), true),
        ("changes", whole(one(), other()), false),
        ("stays", same(one()), false),
        ("comes", same(made(0, &[], false)), false),
    ] {
        for words in told_with(name, &inside) {
            assert_eq!(words.ends_with(HIDDEN), is_said, "{name}: {words}");
        }
    }
    // Nobody knows if only one Commit could be taken apart, and that is said.
    let inside = Inside::new(generated_lines(), made(0, &[], false)).unwrap();
    let in_part = OpenedFunction::InPart {
        inside: opened(Sides::Head(inside)),
        missing: Side::Base,
        reason: NotOpened::TooDeep,
    };
    for words in told_with("changes", &in_part) {
        assert!(words.ends_with(", only one version can be shown, so changes aren't marked"));
    }
    assert!(PAGE.contains("`something that isn't drawn here changed`"));
}
