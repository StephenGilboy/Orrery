//! The names of what stands on the floor in a Function (D-174).

use core_rules::inside::{InsideParts, Symbol};
use egui::Event;
use service::api::inside::OpenedFunction;
use service::world::Place;

use super::below::{SIZE, below};
use super::hand::Hand;
use super::in_and_out::claims;
use super::inside::{SLANTED, SYMBOLS, from, function, made, outline_of, same, whole};
use super::insides::{input, text};
use super::names::{Row, rows};
use super::selecting::selects;
use super::uses::{parts, whole_claims};
use super::*;

/// What is written on the floor of this Function.
fn written(camera: Camera, opened: &OpenedFunction, side: Side) -> Vec<Row> {
    rows(&shapes(&mut from(camera, opened, side), PANE))
}

/// The rows below each part from the top down, with how high their letters are. All rows have to be
/// below one.
fn below_each(rows: &[Row], camera: &Camera, parts: &[Place]) -> Vec<(Vec<String>, f32)> {
    let (function, screen) = function(camera);
    let front = |part: &Place| {
        let ground = Place {
            height: 0.0,
            ..*part
        };
        screen.top(&by_hand::on_floor_of(&function, ground, &[[0.5, 1.0]]))[0]
    };
    let fronts: Vec<_> = parts.iter().map(front).collect();
    let mut of_parts = vec![(vec![], 0.0); parts.len()];
    let mut before = vec![f32::MIN; parts.len()];
    for row in rows {
        let is_below = |at: Pos2| {
            let way = row.at.center_top() - at;
            way.x.abs() < 1.0 && (0.0..80.0).contains(&way.y)
        };
        let below = fronts.iter().enumerate().filter(|(_, at)| is_below(**at));
        let nearest = below.max_by(|(_, one), (_, other)| one.y.total_cmp(&other.y));
        let (number, _) = nearest.unwrap_or_else(|| panic!("{row:?} is below nothing"));
        assert!(row.at.min.y > before[number]);
        before[number] = row.at.min.y;
        of_parts[number].0.push(row.text.clone());
        of_parts[number].1 = row.size;
    }
    of_parts
}

/// Read off the source before and after #565. Below a name stands what its value is bound to or its
/// Type, and `now` has the pin of the Function where that would be.
#[test]
fn claims_for_routed_has_all_its_names_whole() {
    let camera = on(&claims());
    for side in [Side::Base, Side::Head] {
        let rows = written(camera.clone(), &whole_claims(), side);
        let names = below_each(&rows, &camera, &parts());
        let names: Vec<_> = names
            .iter()
            .map(|(rows, size)| (rows.join("|"), *size))
            .collect();
        let expected = [
            ("ctx|&CallContext", 11.0),
            ("spec|&ToolSpec", 11.0),
            ("now", 13.0),
            ("!ctx.token_|scopes.|allows(|required)", 10.0),
            ("filter|scopes", 13.0),
            ("checked_|add · and_|then|expires_at", 11.0),
            ("std::|iter::|once", 13.0),
            ("Scope|Claims::|new", 13.0),
            ("Result<Scope|Claims,|Counterpoint|Error>", 10.0),
        ];
        let expected = expected.map(|(name, size)| (name.to_owned(), size));
        assert_eq!(names, expected, "{side:?}");
    }
}

/// So many steps of all kinds with names of several words and values that are bound to something.
fn long_names(count: usize) -> InsideParts {
    let names = [
        "std::iter::once",
        "!ctx.token_scopes.allows(required)",
        "filter",
        "for scope in scopes",
        "fold",
        "checked_add · and_then",
    ];
    let steps = (0..count).map(|at| (SYMBOLS[at % 5], names[at % 6]));
    let mut parts = made(4, &steps.collect::<Vec<_>>(), true);
    for (at, step) in parts.steps.iter_mut().enumerate() {
        step.bound_to = (at % 3 > 0).then(|| text("expires_at"));
    }
    parts
}

/// Only what goes in may have its name on it, and then none of the name is beside it.
#[test]
fn no_name_of_a_part_is_on_another_or_on_another_ones_solid() {
    let claims_twice = [Side::Base, Side::Head].map(|side| (whole_claims(), side));
    let rows_of = [3, 6, 7, 14, 40].map(|count| (same(long_names(count)), Side::Head));
    let (mut names, mut on_sheets) = (0, 0);
    for (opened, side) in claims_twice.iter().chain(&rows_of) {
        let places = match opened {
            OpenedFunction::Whole(inside) => {
                let takes = inside.list.takes.iter().map(|it| {
                    let its = it.sides().on(*side);
                    its.map(|it| it.name.as_str().to_owned())
                });
                let sheets = inside.placed.takes.iter().zip(takes);
                let sheets = sheets.chain(inside.placed.gives.iter().map(|it| (it, None)));
                let sheets =
                    sheets.map(|(sheet, name)| (sheet.place, SLANTED.to_vec(), sheet.change, name));
                let steps = inside.placed.steps.iter();
                let steps =
                    steps.map(|step| (step.place, outline_of(step.symbol), step.change, None));
                sheets.chain(steps).collect::<Vec<_>>()
            }
            _ => unreachable!(),
        };
        for (x, y, size) in [
            (50.0, 30.0, 1.0),
            (50.0, 30.0, 0.6),
            (50.0, 30.0, 0.8),
            (40.0, 25.0, 1.4),
            (30.0, 40.0, 2.0),
            (70.0, 20.0, 3.0),
            (20.0, 30.0, 4.5),
            (90.0, 30.0, 6.0),
        ] {
            let camera = Camera {
                x,
                y,
                size,
                ..on(&claims())
            };
            let rows = written(camera.clone(), opened, *side);
            names += rows.len();
            let (function, screen) = function(&camera);
            for (at, row) in rows.iter().enumerate() {
                assert!(Rect::from_min_size(Pos2::ZERO, PANE).contains_rect(row.at));
                for other in &rows[..at] {
                    let shared = other.at.intersect(row.at);
                    let is_apart = shared.width() < 0.5 || shared.height() < 0.5;
                    assert!(is_apart, "{row:?} and {other:?} at {camera:?}");
                }
                for (place, outline, change, name) in &places {
                    use service::api::inside::Change;
                    let is_lacking = match side {
                        Side::Base => *change == Change::OnlyHead,
                        Side::Head => *change == Change::OnlyBase,
                    };
                    if is_lacking {
                        // It is no solid, only a line.
                        continue;
                    }
                    let solid = by_hand::on_floor_of(&function, *place, outline);
                    let across = (0..=24).map(|i| i as f32 / 24.0);
                    let points = across.flat_map(|x| [0.1, 0.5, 0.9].map(|y| vec2(x, y)));
                    let points = points.map(|part| row.at.min + part * row.at.size());
                    let on = points.filter(|point| screen.meets(*point, &solid).is_some());
                    let on = on.count();
                    let its = row.text.trim_end_matches('…');
                    let is_its = name.as_ref().is_some_and(|name| name.starts_with(its));
                    on_sheets += usize::from(is_its && on == 75);
                    assert!(
                        on == 0 || is_its && on == 75,
                        "{row:?} on {place:?} at {camera:?}"
                    );
                }
            }
        }
    }
    assert!(names > 200 && on_sheets > 10, "{names} {on_sheets}");
}

/// Nearer by and by: nothing, the start of it, all of it, and what it is bound to as well, each as
/// large as there is room for.
#[test]
fn a_name_gives_way_in_this_order() {
    let mut parts = made(0, &[(Symbol::Cube, "alpha_beta_gamma"); 14], false);
    for step in &mut parts.steps {
        step.bound_to = Some(text("delta"));
    }
    let opened = same(parts);
    let OpenedFunction::Whole(inside) = &opened else {
        unreachable!()
    };
    let places: Vec<_> = inside.placed.steps.iter().map(|it| it.place).collect();
    let mut found: Vec<(Vec<String>, f32)> = vec![];
    for step in 0..=60 {
        let camera = Camera {
            size: 0.56 + f64::from(step) / 20.0,
            ..on(&claims())
        };
        let rows = written(camera.clone(), &opened, Side::Head);
        let its = below_each(&rows, &camera, &places).remove(2);
        if found.last() != Some(&its) {
            found.push(its);
        }
    }
    let found: Vec<_> = found
        .iter()
        .map(|(rows, size)| (rows.join("|"), *size))
        .collect();
    let expected = [
        ("alpha…", 10.0),
        ("alpha_…", 10.0),
        ("alpha_b…", 10.0),
        ("alpha_be…", 10.0),
        ("alpha_|beta_gamma", 10.0),
        ("alpha_|beta_gamma", 11.0),
        ("alpha_beta_|gamma|delta", 10.0),
        ("alpha_beta_|gamma|delta", 11.0),
        ("alpha_beta_|gamma|delta", 12.0),
        ("alpha_beta_|gamma|delta", 13.0),
        ("alpha_beta_gamma|delta", 13.0),
    ];
    let expected = expected.map(|(name, size)| (name.to_owned(), size));
    assert_eq!(found, expected);
}

/// Each with the row below as large as it has room, and only the row below is cut.
#[test]
fn what_stands_below_a_name_is_whole_if_a_smaller_size_does_that() {
    let written = |name: &str, bound_to: &str| {
        let opened = one_step(name, Some(bound_to));
        let rows = written(on(&claims()), &opened, Side::Head);
        let texts: Vec<_> = rows.iter().map(|row| row.text.as_str()).collect();
        (texts.join("|"), rows[0].size)
    };
    let long = "abcdefghijklmnopqrst";
    for (name, bound_to, expected, size) in [
        ("f", "delta", "f|delta", 13.0),
        ("f", &long[..16], "f|abcdefghijklmnop", 11.0),
        ("f", long, "f|abcdefghijklm…", 13.0),
        // The same below a name of one word that is too long for a row.
        (long, "delta", "abcdefghijklmn|opqrst|delta", 13.0),
        (
            long,
            &long[..16],
            "abcdefghijklmnopq|rst|abcdefghijklmnop",
            11.0,
        ),
        (long, long, "abcdefghijklmn|opqrst|abcdefghijklm…", 13.0),
    ] {
        assert_eq!(written(name, bound_to), (expected.to_owned(), size));
    }
}

/// By D-177 what is narrower than 26 has a name only if it changed, and then all of it.
#[test]
fn a_narrow_part_has_its_whole_name_if_it_changed_and_never_a_cut_one() {
    let named = |name: &str, changes: bool, size: f64| -> Vec<String> {
        let base = made(0, &[(Symbol::Cube, name); 6], false);
        let mut head = base.clone();
        if changes {
            for step in &mut head.steps {
                step.text = text("another");
            }
        }
        let camera = Camera {
            size,
            ..on(&claims())
        };
        let rows = written(camera, &whole(base, head), Side::Head);
        rows.into_iter().map(|row| row.text).collect()
    };
    // What it uses counts as well.
    let base = made(1, &[(Symbol::Cube, "f"); 6], false);
    let mut head = base.clone();
    head.steps[4].uses = [input(1)].into();
    let camera = Camera {
        size: 0.6,
        ..on(&claims())
    };
    let rows = written(camera, &whole(base, head), Side::Head);
    assert_eq!(rows.iter().filter(|row| row.text == "f").count(), 1);
    // Each is 8.4 of 100 wide: 24 points, and 27.
    let long = "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyz";
    assert_eq!(named("f", false, 0.6), [""; 0]);
    assert_eq!(named("f", true, 0.6), ["f"; 6]);
    assert_eq!(named(long, true, 0.6), [""; 0]);
    for changes in [false, true] {
        assert_eq!(named("f", changes, 0.68), ["f"; 6]);
        let cut = named(long, changes, 1.2);
        assert!(
            cut.len() == 6 && cut.iter().all(|it| it.ends_with('…')),
            "{cut:?}"
        );
    }
}

/// Narrower than 16 not even one that changed has a name.
#[test]
fn a_tiny_part_has_no_name_though_it_changed() {
    let base = made(0, &[(Symbol::Cube, "f"); 200], false);
    let mut head = base.clone();
    for step in &mut head.steps {
        step.text = text("another");
    }
    let opened = whole(base, head);
    // Of 200 each is 15 points wide, and then 18.
    for (size, is_named) in [(0.9, false), (1.1, true)] {
        let camera = Camera {
            size,
            ..on(&claims())
        };
        let rows = written(camera, &opened, Side::Head);
        assert_eq!(rows.iter().any(|row| row.text == "f"), is_named, "{size}");
    }
}

/// A Function with one step of this name, which gives a value to this one.
fn one_step(name: &str, bound_to: Option<&str>) -> OpenedFunction {
    let mut parts = made(0, &[(Symbol::Cube, name)], false);
    parts.steps[0].bound_to = bound_to.map(text);
    same(parts)
}

fn letters(count: usize) -> String {
    ('a'..='z').cycle().take(count).collect()
}

fn joined(rows: &[Row]) -> String {
    rows.iter().map(|row| row.text.as_str()).collect()
}

/// The only step stands at 26 of 100, where the first of three would.
fn in_front_of_step(size: f64) -> Camera {
    Camera {
        x: 26.0,
        size,
        ..on(&claims())
    }
}

/// By D-120, in front of a step that is nearly as wide as the pane.
#[test]
fn a_name_has_200_characters_on_the_map() {
    let near = in_front_of_step(4.2);
    for (count, expected) in [
        (200, letters(200)),
        (201, format!("{}…", letters(199))),
        (5_000, format!("{}…", letters(199))),
    ] {
        let rows = written(near.clone(), &one_step(&letters(count), None), Side::Head);
        assert_eq!(joined(&rows), expected);
    }
}

/// What it says at the pointer, and on its ground when it is selected.
#[test]
fn the_whole_name_has_1000_characters() {
    let cut = |name: String| format!("{}…", name.chars().take(1_000).collect::<String>());
    for (name, bound_to, expected) in [
        (letters(1_000), None, letters(1_000)),
        (letters(1_001), None, cut(letters(1_001))),
        (letters(5_000), None, cut(letters(5_000))),
        // Of two bytes each, and one of those at the end.
        ("é".repeat(1_000), None, "é".repeat(1_000)),
        ("é".repeat(1_001), None, cut("é".repeat(1_001))),
        (letters(999) + "é", None, letters(999) + "é"),
        (letters(999) + "éa", None, cut(letters(999) + "éa")),
        (letters(996), Some("x"), format!("x = {}", letters(996))),
        (
            letters(997),
            Some("x"),
            cut(format!("x = {}", letters(997))),
        ),
        ("f".to_owned(), Some("abc"), "abc = f".to_owned()),
    ] {
        let opened = one_step(&name, bound_to);
        // Wide enough for all of it.
        let mut hand = Hand::on(
            from(in_front_of_step(1.0), &opened, Side::Head),
            vec2(2_000.0, 600.0),
        );
        let middle = pos2(1_000.0, 290.0);
        hand.frame(vec![Event::PointerMoved(middle)]);
        hand.time += 1.0;
        (0..3).for_each(|_| hand.waits());
        let all = |hand: &Hand| -> Vec<String> {
            let texts = hand.shapes().iter().filter_map(|shape| match shape {
                Shape::Text(text) => Some(text.galley.text().to_owned()),
                _ => None,
            });
            texts.collect()
        };
        assert!(all(&hand).contains(&expected), "{expected}");
        hand.clicks(middle);
        hand.frame(vec![Event::PointerMoved(pos2(1.0, 1.0))]);
        hand.waits();
        // The blank at which a row is broken isn't written.
        let without = |text: &str| text.replace(' ', "");
        assert_eq!(without(&joined(&rows(hand.shapes()))), without(&expected));
        let ground = hand.shapes().iter().find_map(|shape| match shape {
            Shape::Rect(ground) if ground.stroke.color == look::SHEET_EDGE => Some(ground.rect),
            _ => None,
        });
        let rows = rows(hand.shapes());
        assert!(rows.iter().all(|row| ground.unwrap().contains_rect(row.at)));
    }
}

/// Its Type stands behind the name of what goes in, as in the code.
#[test]
fn what_goes_in_has_its_type_at_the_pointer() {
    let mut hand = Hand::on(from(on(&claims()), &whole_claims(), Side::Head), PANE);
    for (part, expected) in [
        (0, "ctx: &CallContext"),
        (4, "scopes = filter"),
        (8, "Result<ScopeClaims, CounterpointError>"),
    ] {
        selects(&mut hand, parts()[part]);
        hand.frame(vec![Event::PointerMoved(pos2(1.0, 1.0))]);
        hand.waits();
        let on_ground = rows(hand.shapes()).into_iter().rev().take(1);
        let found: Vec<_> = on_ground.map(|row| row.text).collect();
        assert_eq!(found, [expected]);
    }
}

/// Rows end behind these, and before a capital, where nothing else would do.
#[test]
fn a_name_is_broken_where_code_is() {
    let camera = on(&claims());
    for (name, expected) in [
        ("ScopeClaimsMade", ["Scope", "Claims", "Made"]),
        ("Result<ScopeOnly", ["Result<", "Scope", "Only"]),
        ("gather(required&&", ["gather(", "required&", "&"]),
        // Smaller rather than with `:` at the start of a row.
        ("seventy::one::two", ["seventy::", "one::two", "seventy::"]),
    ] {
        let steps = [(Symbol::Cube, name); 5];
        let rows = written(camera.clone(), &same(made(0, &steps, false)), Side::Head);
        let texts: Vec<_> = rows.iter().take(3).map(|row| row.text.as_str()).collect();
        assert_eq!(texts, expected);
    }
}

/// A name is a part of what it names, for a click too.
#[test]
fn a_click_on_a_name_selects_the_part() {
    let mut hand = Hand::on(from(on(&claims()), &whole_claims(), Side::Head), PANE);
    let all = rows(hand.shapes());
    let filter = all.iter().find(|row| row.text == "filter").unwrap();
    hand.clicks(filter.at.center());
    hand.waits();
    let words = below(&mut hand.zoom, SIZE).words;
    assert!(words.starts_with("filter step scopes = filter"), "{words}");
}

/// What a value is bound to is cut to 200 characters as well, in a pane where so many fit in a row.
#[test]
fn what_stands_below_a_name_has_200_characters_too() {
    for (count, expected) in [(200, letters(200)), (201, format!("{}…", letters(199)))] {
        let opened = one_step("f", Some(&letters(count)));
        let mut zoom = from(in_front_of_step(3.0), &opened, Side::Head);
        let rows = rows(&shapes(&mut zoom, vec2(4_000.0, 2_400.0)));
        let texts: Vec<_> = rows.iter().map(|row| row.text.as_str()).collect();
        assert_eq!(texts, ["f", &expected]);
    }
}

/// As those of the things on every other floor: half there at 0.67365 of the way from 34% to 74%.
#[test]
fn the_names_come_with_the_parts() {
    let there = |way: f64| -> BTreeSet<u8> {
        let camera = Camera {
            size: 0.34 + 0.4 * way,
            ..on(&claims())
        };
        let rows = written(camera, &one_step("f", Some("abc")), Side::Head);
        let its = rows
            .iter()
            .filter(|row| ["f", "abc"].contains(&row.text.as_str()));
        its.map(|row| row.alpha).collect()
    };
    assert_eq!(there(1.0), [255].into());
    let half = there(0.67365);
    assert!(
        !half.is_empty() && half.iter().all(|it| (126..=130).contains(it)),
        "{half:?}"
    );
}
