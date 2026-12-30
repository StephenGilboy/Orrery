//! What the colours and the signs of a Function's steps say, below the map (D-203).

use core_rules::inside::{Called, InnerStep, InsideParts, Leaves, Symbol};
use egui::accesskit::Role;
use egui::epaint::{CircleShape, RectShape};
use egui_kittest::kittest::NodeT;
use service::api::StepNumber;
use service::api::inside::OpenedFunction;

use super::below::SIZE;
use super::calls::{BAR, CUBE, ELSEWHERE, SIGN, alone, call, in_file, publishing};
use super::in_and_out::claims;
use super::inside::{made, whole, with};
use super::insides::{step, text};
use super::steps::{at, in_step, path};
use super::told::PAGE;
use super::ways;
use super::*;

const THIS_FILE: &str = "calls code in this file";
const ELSE: &str = "calls other code, or Orrery doesn't know where";
const HERE: &str = "the call can end here";
const INSIDE: &str = "it can end inside";
const ALL: [&str; 4] = [THIS_FILE, ELSE, HERE, INSIDE];

/// What is drawn below the map, and all that a reader hears there.
struct Below {
    shapes: Vec<Shape>,
    told: Vec<String>,
}

fn drawn(zoom: &mut Zoom, size: Vec2) -> Below {
    let mut harness = Harness::builder()
        .with_size(size)
        .with_context_setup(|context| context.set_fonts(look::fonts()))
        .build_ui(|ui| {
            let all = ui.ctx().content_rect();
            ui.scope_builder(egui::UiBuilder::new().max_rect(all), |ui| {
                zoom.show_below(ui, &BTreeSet::new());
            });
        });
    harness.run();
    let nodes = harness.root().children_recursive();
    let nodes = nodes.filter(|node| {
        let role = node.accesskit_node().role();
        role == Role::Label || role == Role::Button
    });
    let told = nodes.filter_map(|node| node.value().or_else(|| node.accesskit_node().label()));
    let told = told.collect();
    let shapes = harness.output().shapes.iter();
    let shapes = shapes.map(|clipped| clipped.shape.clone()).collect();
    Below { shapes, told }
}

impl Below {
    fn texts(&self) -> Vec<(String, Rect, f32)> {
        let texts = self.shapes.iter().filter_map(|shape| match shape {
            Shape::Text(it) => {
                let at = it.galley.rect.translate(it.pos.to_vec2());
                let size = it.galley.job.sections[0].format.font_id.size;
                Some((it.galley.text().to_owned(), at, size))
            }
            _ => None,
        });
        texts.collect()
    }

    /// The words of the key with the place of the sign before each, which is that of these words.
    fn key(&self) -> Vec<(String, Rect)> {
        let key = self.texts().into_iter();
        let key = key.filter(|(text, ..)| ALL.contains(&text.as_str()));
        let key = key.map(|(text, at, size)| {
            assert_eq!(size, 11.0);
            let sign = self.sign_before(at);
            let expected = ALL.iter().position(|words| *words == text);
            assert_eq!(Some(sign.0), expected, "{text}");
            (text, sign.1 | at)
        });
        key.collect()
    }

    /// Which of the four stands left of these words, and where.
    fn sign_before(&self, words: Rect) -> (usize, Rect) {
        let is_before = |at: Rect| {
            let gap = words.min.x - at.max.x;
            (2.0..9.0).contains(&gap) && (at.center().y - words.center().y).abs() < 1.0
        };
        let found = self.shapes.iter().filter_map(|shape| match shape {
            Shape::Rect(RectShape { rect, fill, .. }) if is_before(*rect) => {
                let which = [CUBE, ELSEWHERE].iter().position(|colour| colour == fill)?;
                Some((which, *rect))
            }
            Shape::Circle(CircleShape {
                center,
                radius,
                fill,
                stroke,
            }) => {
                let at = Rect::from_center_size(*center, Vec2::splat(2.0 * radius + stroke.width));
                let which = match (*fill, stroke.color) {
                    (SIGN, _) => 2,
                    (Color32::TRANSPARENT, SIGN) => 3,
                    (Color32::TRANSPARENT, BAR) => return None,
                    odd => panic!("{odd:?}"),
                };
                is_before(at).then_some((which, at))
            }
            _ => None,
        });
        let found: Vec<_> = found.collect();
        let [one] = found[..] else {
            panic!("{words}: {found:?}")
        };
        let has_bar = self.shapes.iter().any(|shape| {
            matches!(shape, Shape::Rect(it) if it.fill == BAR && one.1.contains_rect(it.rect)
                && it.rect.width() > 2.0 * it.rect.height())
        });
        assert_eq!(has_bar, one.0 == 2);
        // The ring lies on a wider dark one, as it does on a step.
        let first = self.shapes.iter().find_map(|shape| match shape {
            Shape::Circle(it) if it.center.distance(one.1.center()) < 0.1 => Some(it.stroke),
            _ => None,
        });
        let is_dark = first.is_some_and(|it| it.color == BAR && it.width == 4.0);
        assert_eq!(is_dark, one.0 == 3);
        one
    }

    fn says(&self) -> Vec<String> {
        self.key().into_iter().map(|(words, _)| words).collect()
    }
}

fn says(opened: &OpenedFunction, side: Side) -> Vec<String> {
    drawn(&mut with(opened, side), SIZE).says()
}

/// A Function with one step that calls this and ends there or not.
fn one(called: Option<Called>, ends: bool) -> InnerStep {
    InnerStep {
        calls: called.iter().map(|_| call(1, "get")).collect(),
        called,
        may_leave: ends.then_some(Leaves::Call),
        ..step(1, Symbol::Cube, "get", 1)
    }
}

/// The same with this step in it, so many floors down, once in a closure and once on a way.
fn deep(within: InnerStep, floors: u32) -> InsideParts {
    let mut it = within;
    for floor in 0..floors {
        it = if floor % 2 == 0 {
            InnerStep {
                inside: vec![it],
                ..step(1, Symbol::Funnel, "each", 1)
            }
        } else {
            let ways = vec![
                ways::way("yes", None, vec![it]),
                ways::way("no", None, vec![]),
            ];
            InnerStep {
                ways,
                ..step(1, Symbol::Diamond, "is it", 1)
            }
        };
    }
    let mut parts = alone(it);
    number(&mut parts.steps, &mut 0);
    parts
}

fn number(steps: &mut [InnerStep], last: &mut u32) {
    for it in steps {
        *last += 1;
        it.number = step(*last, Symbol::Cube, "", *last).number;
        number(&mut it.inside, last);
        for way in &mut it.ways {
            number(&mut way.steps, last);
        }
    }
}

#[test]
fn it_has_what_the_shown_version_has_and_nothing_else() {
    let answers = [
        (None, None),
        (Some(Called::InFunction), Some(THIS_FILE)),
        (Some(in_file("get")), Some(THIS_FILE)),
        (Some(Called::Imported), Some(ELSE)),
        (Some(Called::NotKnown), Some(ELSE)),
    ];
    for (called, words) in &answers {
        for ends in [false, true] {
            let expected: Vec<_> = words.iter().copied().chain(ends.then_some(HERE)).collect();
            for floors in [0, 1, 2, 3] {
                let parts = deep(one(called.clone(), ends), floors);
                let mut expected = expected.clone();
                expected.extend((ends && floors > 0).then_some(INSIDE));
                let nothing = made(0, &[(Symbol::Funnel, "each")], false);
                let new = whole(nothing.clone(), parts.clone());
                assert_eq!(says(&new, Side::Head), expected, "{called:?} {floors}");
                assert_eq!(says(&new, Side::Base), [""; 0], "{called:?} {floors}");
                let gone = whole(parts, nothing);
                assert_eq!(says(&gone, Side::Base), expected, "{called:?} {floors}");
                assert_eq!(says(&gone, Side::Head), [""; 0], "{called:?} {floors}");
            }
        }
    }
    // The end of a callback isn't one.
    let callback = InnerStep {
        may_leave: Some(Leaves::Callback),
        ..one(None, false)
    };
    let nothing = whole(alone(callback.clone()), alone(callback));
    assert_eq!(says(&nothing, Side::Head), [""; 0]);
}

/// In the Function and in a step of it. Outside there is no step to see.
#[test]
fn it_is_there_as_long_as_you_are_in_the_function() {
    let opened = publishing();
    for (camera, expected) in [
        (on(&claims()), &ALL[..3]),
        (in_step(&[8]), &ALL[..3]),
        (on("system:"), &[]),
    ] {
        let mut zoom = at(camera, &opened, Side::Head);
        assert_eq!(drawn(&mut zoom, SIZE).says(), expected);
    }
    // Selecting it isn't going into it.
    let mut outside = at(on("system:"), &opened, Side::Head);
    outside.select(Some(id(&claims())));
    assert_eq!(drawn(&mut outside, SIZE).says(), [""; 0]);
    // Also while its steps aren't known.
    let mut zoom = zoom(&OF_565, on(&claims()), Side::Head);
    assert_eq!(drawn(&mut zoom, SIZE).says(), [""; 0]);
}

/// In any room it is whole and apart from all else, or not there at all.
#[test]
fn it_gives_way_to_the_words_for_the_thing_and_never_stands_on_them() {
    let calls = [Called::NotKnown, Called::InFunction];
    let mut steps: Vec<_> = calls.map(|it| one(Some(it), true)).into();
    steps[1].calls = vec![call(2, "get")];
    steps.extend(deep(one(None, true), 1).steps);
    let mut parts = InsideParts {
        steps,
        ..made(0, &[], false)
    };
    number(&mut parts.steps, &mut 0);
    let four = whole(parts.clone(), parts);
    // A single one has no other row to go to.
    let single = one(Some(Called::NotKnown), false);
    let single = whole(alone(single.clone()), alone(single));
    let mut seen = BTreeSet::new();
    for (has_button, opened, count) in [
        (false, &four, 4),
        (true, &four, 4),
        (false, &single, 1),
        (true, &single, 1),
    ] {
        for width in (60..=900).step_by(20) {
            for height in [20.0, 60.0, 97.0, 120.0, 200.0] {
                let mut zoom = with(opened, Side::Head);
                if has_button {
                    // So that another Step is the one with this Function.
                    zoom.go_to(StepNumber::new(3).unwrap());
                }
                let size = vec2(width as f32, height);
                let below = drawn(&mut zoom, size);
                let key = below.key();
                assert!([0, count].contains(&key.len()), "{size} {key:?}");
                let own: Vec<_> = key.iter().map(|(words, _)| words.clone()).collect();
                let others = below.texts().into_iter();
                let others = others.filter(|(text, ..)| !own.contains(text));
                let places: Vec<_> = key
                    .iter()
                    .map(|it| it.1)
                    .chain(others.map(|it| it.1).filter(|at| at.is_positive()))
                    .collect();
                if !key.is_empty() {
                    let all = Rect::from_min_size(Pos2::ZERO, size);
                    for (at, one) in places.iter().enumerate() {
                        assert!(all.contains_rect(*one), "{size} {one}");
                        let mut others = places[at + 1..].iter();
                        let is_on = others.any(|other| other.shrink(0.6).intersects(*one));
                        assert!(!is_on, "{size} {places:?}");
                    }
                    let rows: BTreeSet<_> = key.iter().map(|it| it.1.min.y as i32).collect();
                    assert!(rows.len() <= 2, "{size} {rows:?}");
                    for ((_, one), (_, next)) in key.iter().zip(&key[1..]) {
                        let gap = next.min.x - one.max.x;
                        assert!(gap < 0.0 || gap > 12.0, "{size} {gap}");
                    }
                    seen.insert((height as u32, rows.len()));
                }
            }
        }
    }
    // As high as the window has it there is room in one row and in two.
    assert!(
        seen.contains(&(97, 1)) && seen.contains(&(97, 2)),
        "{seen:?}"
    );
    assert!(!seen.iter().any(|(height, _)| *height < 97), "{seen:?}");
}

/// The key is for the eye. A reader hears it at each step.
#[test]
fn a_reader_hears_nothing_of_it() {
    let mut zoom = with(&publishing(), Side::Head);
    zoom.select_step(&id(&claims()), Some(&path(&[7])));
    let below = drawn(&mut zoom, SIZE);
    assert_eq!(below.says().len(), 3);
    let words = "step next = publishPageIndex, imported";
    assert_eq!(below.told, [words]);
}

/// The whole name of a step has two rows at least, whatever else is there.
#[test]
fn a_long_name_keeps_two_rows() {
    let mut long = one(Some(Called::NotKnown), true);
    long.name = text(&"abcdefghi ".repeat(30));
    let opened = whole(alone(long.clone()), alone(long));
    for width in [360.0, 580.0, 900.0] {
        let mut zoom = with(&opened, Side::Head);
        zoom.select_step(&id(&claims()), Some(&path(&[1])));
        let below = drawn(&mut zoom, vec2(width, SIZE.y));
        assert_eq!(below.says(), [ELSE, HERE], "{width}");
        let rows = below.shapes.iter().find_map(|shape| match shape {
            Shape::Text(it) if it.galley.text().starts_with("step") => Some(it.galley.rows.len()),
            _ => None,
        });
        assert!(rows.is_some_and(|rows| rows >= 2), "{width}: {rows:?}");
    }
}

/// So it is too with the button for another Step, also where that goes below the words.
#[test]
fn a_long_name_keeps_two_rows_beside_the_button() {
    let mut long = one(None, true);
    long.name = text(&"abcdefghi ".repeat(30));
    let opened = whole(alone(long.clone()), alone(long));
    let mut with_key = 0;
    for width in (160..=400).step_by(20) {
        for height in (60..180).step_by(4) {
            let mut zoom = with(&opened, Side::Head);
            zoom.go_to(StepNumber::new(3).unwrap());
            zoom.select_step(&id(&claims()), Some(&path(&[1])));
            let size = vec2(width as f32, height as f32);
            let below = drawn(&mut zoom, size);
            if below.says().is_empty() {
                continue;
            }
            let rows = below.shapes.iter().find_map(|shape| match shape {
                Shape::Text(it)
                    if !it.galley.text().is_empty() && it.galley.text().contains("abcdefghi") =>
                {
                    Some(it.galley.rows.len())
                }
                _ => None,
            });
            assert!(rows.is_some_and(|rows| rows >= 2), "{size}: {rows:?}");
            with_key += 1;
        }
    }
    assert!(with_key > 0);
}

#[test]
fn the_design_page_has_its_words() {
    for words in ALL {
        assert!(PAGE.contains(&format!("`{words}`")), "{words}");
    }
}
