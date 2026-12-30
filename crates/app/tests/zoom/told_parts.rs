//! The words for a Function whose steps are known, and for what stands on its floor (D-175).

use core_rules::inside::{Each, InnerStep, Input, Inside, InsideParts, NotOpened, Sides, Symbol};
use egui::Event;
use egui::accesskit::{Action, NodeId};
use service::api::inside::OpenedFunction;
use service::world::Place;

use super::below::{SIZE, below};
use super::hand::Hand;
use super::in_and_out::claims;
use super::inside::{
    GIVES, HEXAGON, SLANTED, SYMBOLS, corners, in_row, made, of_kind, opened, outline_of, same,
    takes, whole, with,
};
use super::insides::{generated_lines, input, step, text};
use super::selecting::selects;
use super::told::{PAGE, items, texts};
use super::uses::{CHECKED, ONCE, middle, parts, whole_claims};
use super::way::{asks, told};
use super::*;

const WAY: &str = "You are in Polyphony › Counterpoint › calls.rs › claims_for_routed";

fn heard(opened: &OpenedFunction, side: Side) -> Vec<String> {
    let items = items(with(opened, side)).into_iter();
    items.map(|(words, ..)| words).collect()
}

/// Where you are, and nothing else.
fn way(opened: &OpenedFunction, side: Side) -> String {
    let mut texts = texts(with(opened, side));
    assert_eq!(texts.len(), 1, "{texts:?}");
    texts.remove(0)
}

fn in_part(inside: InsideParts, missing: Side) -> OpenedFunction {
    let inside = Inside::new(generated_lines(), inside).unwrap();
    OpenedFunction::InPart {
        inside: opened(match missing {
            Side::Base => Sides::Head(inside),
            Side::Head => Sides::Base(inside),
        }),
        missing,
        reason: NotOpened::NotUnderstood,
    }
}

/// In the order of the code, with the names that the shown Commit has.
#[test]
fn a_reader_hears_each_part_of_claims_for_routed() {
    let expected = |filter: &str, once: &str| {
        [
            "goes in ctx: &CallContext".to_owned(),
            "goes in spec: &ToolSpec".to_owned(),
            "goes in now: UnixSeconds".to_owned(),
            "decision !ctx.token_scopes.allows(required), can end here".to_owned(),
            format!("filter step scopes = filter, removed{filter}"),
            "step expires_at = checked_add · and_then, a call, can end here".to_owned(),
            format!("step std::iter::once, new{once}"),
            "step ScopeClaims::new, changed, imported".to_owned(),
            "comes out Result<ScopeClaims, CounterpointError>".to_owned(),
        ]
    };
    let lacking = ", not in this version";
    assert_eq!(heard(&whole_claims(), Side::Base), expected("", lacking));
    assert_eq!(
        heard(&whole_claims(), Side::Head),
        expected(lacking, ", a call")
    );
    for side in [Side::Base, Side::Head] {
        assert_eq!(way(&whole_claims(), side), WAY);
    }
}

#[test]
fn each_kind_says_what_happened_to_it() {
    let written = |number: u32, symbol, name: &str, code: &str| InnerStep {
        text: text(code),
        ..of_kind(number, symbol, name)
    };
    for (symbol, kind) in [
        (Symbol::Cube, "step"),
        (Symbol::Diamond, "decision"),
        (Symbol::Funnel, "filter step"),
        (Symbol::Hexagon(Each::ListCall), "map step"),
        (Symbol::Hexagon(Each::Loop), "loop"),
        (Symbol::Wedge, "reduce step"),
    ] {
        // What goes is before the two that both have, and what comes behind them.
        let of = |names: [&str; 3], code: &str| {
            let steps = names.iter().zip(1..).map(|(name, number)| {
                let code = if *name == "other" { code } else { *name };
                written(number, symbol, name, code)
            });
            InsideParts {
                steps: steps.collect(),
                ..made(0, &[], false)
            }
        };
        let opened = whole(
            of(["goes", "same", "other"], "f ( 1 )"),
            of(["same", "other", "comes"], "f ( 2 )"),
        );
        for (side, goes, comes) in [
            (Side::Base, "", ", not in this version"),
            (Side::Head, ", not in this version", ""),
        ] {
            let expected = [
                format!("{kind} goes, removed{goes}"),
                format!("{kind} same"),
                format!("{kind} other, changed"),
                format!("{kind} comes, new{comes}"),
            ];
            assert_eq!(heard(&opened, side), expected);
        }
    }
}

#[test]
fn what_goes_in_and_out_says_what_happened_to_it() {
    let of = |takes: &[(&str, Option<&str>)], gives: Option<&str>| InsideParts {
        takes: takes
            .iter()
            .map(|(name, written)| Input {
                name: text(name),
                written_type: written.map(text),
            })
            .collect(),
        gives: gives.map(text),
        ..made(0, &[], false)
    };
    let base = of(&[("self", None), ("a", Some("T")), ("b", Some("T"))], None);
    let head = of(&[("self", None), ("a", Some("U"))], Some("R"));
    let opened = whole(base.clone(), head);
    let expected = [
        "goes in self",
        "goes in a: U, changed",
        "goes in b: T, removed, not in this version",
        "comes out R, new",
    ];
    assert_eq!(heard(&opened, Side::Head), expected);
    let expected = [
        "goes in self",
        "goes in a: T, changed",
        "goes in b: T, removed",
        "comes out R, new, not in this version",
    ];
    assert_eq!(heard(&opened, Side::Base), expected);
    let other = whole(
        InsideParts {
            gives: Some(text("Q")),
            ..base.clone()
        },
        InsideParts {
            gives: Some(text("R")),
            ..base
        },
    );
    assert_eq!(heard(&other, Side::Base)[3], "comes out Q, changed");
    assert_eq!(heard(&other, Side::Head)[3], "comes out R, changed");
}

/// What the pin stands for, in both Commits.
#[test]
fn a_step_says_what_changed_in_it_and_in_what_it_uses() {
    let of = |inner: &str, code: &str, uses: &[u32]| {
        let mut parts = made(2, &[(HEXAGON, "for")], false);
        let step_of = &mut parts.steps[0];
        step_of.inside = vec![step(2, Symbol::Cube, inner, 2)];
        step_of.text = text(code);
        step_of.uses = uses.iter().map(|number| input(*number)).collect();
        parts
    };
    let base = of("a", "x", &[1]);
    for (head, said) in [
        (of("a", "x", &[1]), ""),
        (of("b", "x", &[1]), ", something in it changed"),
        (of("a", "x", &[2]), ", what it uses changed"),
        (
            of("b", "x", &[2]),
            ", something in it changed, what it uses changed",
        ),
        // Its outline says it.
        (of("a", "y", &[2]), ", changed"),
        (of("b", "y", &[2]), ", changed, something in it changed"),
    ] {
        let opened = whole(base.clone(), head);
        for side in [Side::Base, Side::Head] {
            assert_eq!(heard(&opened, side)[2], format!("loop for{said}"));
        }
    }
}

#[test]
fn if_one_version_is_missing_it_says_so_and_nothing_is_said_to_have_changed() {
    let inside = made(1, &[(Symbol::Cube, "f")], true);
    for (missing, shown) in [(Side::Base, Side::Head), (Side::Head, Side::Base)] {
        let opened = in_part(inside.clone(), missing);
        assert_eq!(
            heard(&opened, shown),
            ["goes in a1: T", "step f", "comes out R"]
        );
        let said = ", only one version can be shown, so changes aren't marked";
        assert_eq!(way(&opened, shown), format!("{WAY}{said}"));
        let line = below(&mut with(&opened, shown), SIZE).words;
        assert!(line.ends_with(&format!("in this step{said}")), "{line}");
        // And in the other one there is only the line on the empty floor.
        assert_eq!(heard(&opened, missing), [""; 0]);
        let words = [
            "You are",
            "The steps in this version can't be shown. Orrery can't make sense of this function's code.",
        ];
        let texts = texts(with(&opened, missing));
        assert_eq!(texts, [WAY, words[1]]);
        let line = below(&mut with(&opened, missing), SIZE).words;
        assert!(line.ends_with("in this step"), "{line}");
    }
}

/// So many of them, and the one with this number has another Type.
fn inputs(count: usize, other: usize) -> InsideParts {
    let mut parts = made(count, &[(Symbol::Cube, "f")], false);
    if let Some(input) = other.checked_sub(1).and_then(|at| parts.takes.get_mut(at)) {
        input.written_type = Some(text("U"));
    }
    parts
}

/// What has no place never looks as if nothing changed: number 501 is the first of those.
#[test]
fn it_says_how_many_inputs_are_shown_and_if_another_one_changed() {
    let another = ", and another one changed";
    // If nothing in there differs, something else must, since the map says that its code changed.
    let hidden = ", something that isn't drawn here changed";
    for (count, other, said) in [
        (500, 500, String::new()),
        (501, 0, format!("{hidden}, 500 of 501 inputs shown")),
        (501, 500, ", 500 of 501 inputs shown".to_owned()),
        (501, 501, format!(", 500 of 501 inputs shown{another}")),
        (65_600, 0, format!("{hidden}, 500 of 65,600 inputs shown")),
        (
            65_600,
            65_600,
            format!(", 500 of 65,600 inputs shown{another}"),
        ),
    ] {
        let opened = whole(inputs(count, 0), inputs(count, other));
        for side in [Side::Base, Side::Head] {
            assert_eq!(way(&opened, side), format!("{WAY}{said}"), "{count}");
            let line = below(&mut with(&opened, side), SIZE).words;
            assert!(line.ends_with(&format!("in this step{said}")), "{line}");
        }
    }
    // One that only one version has.
    let opened = whole(inputs(500, 0), inputs(501, 0));
    let said = format!("{WAY}, 500 of 501 inputs shown{another}");
    assert_eq!(way(&opened, Side::Base), said);
    // Nobody knows what changed if there is nothing to compare it with.
    let said = "only one version can be shown, so changes aren't marked, 500 of 501 inputs shown";
    let opened = in_part(inputs(501, 0), Side::Base);
    assert_eq!(way(&opened, Side::Head), format!("{WAY}, {said}"));
}

#[test]
fn a_part_says_how_many_of_its_lines_are_shown() {
    // The first uses so many inputs, and the second so many in the head alone.
    let of = |count: u32, more: u32| {
        let mut parts = made(count.max(more) as usize, &[], false);
        let using = |number, name, count| InnerStep {
            uses: (1..=count).map(input).collect(),
            ..step(number, Symbol::Cube, name, number)
        };
        parts.steps = vec![using(1, "f", count), using(2, "g", more)];
        parts
    };
    let last = |opened: &OpenedFunction, side| {
        let words = heard(opened, side);
        words[words.len() - 2..].to_vec()
    };
    for (count, said) in [
        (499, ""),
        (500, ""),
        (501, ", 500 of 501 lines shown"),
        (1_000, ", 500 of 1,000 lines shown"),
        (100_000, ", 500 of 100,000 lines shown"),
    ] {
        let words = last(&same(of(count, 0)), Side::Head);
        assert_eq!(words, [format!("step f{said}"), "step g".to_owned()]);
    }
    // Those of the shown Commit count.
    let opened = whole(of(1, 0), of(1, 700));
    let used = "step g, what it uses changed";
    assert_eq!(last(&opened, Side::Base)[1], used);
    assert_eq!(
        last(&opened, Side::Head)[1],
        format!("{used}, 500 of 700 lines shown")
    );
    let opened = in_part(of(600, 0), Side::Base);
    assert_eq!(
        last(&opened, Side::Head)[0],
        "step f, 500 of 600 lines shown"
    );
    // 501 lines on the floor alone, of one that goes in.
    let mut parts = made(1, &[], false);
    parts.steps = (1..=501)
        .map(|number| InnerStep {
            uses: [input(1)].into(),
            ..step(number, Symbol::Cube, "f", number)
        })
        .collect();
    let words = &heard(&same(parts), Side::Head)[0];
    assert_eq!(words, "goes in a1: T, 500 of 501 lines shown");
}

/// What a reader can press that has these words.
fn item(hand: &Hand, words: &str) -> NodeId {
    let (_, items) = told(hand);
    let mut items = items.iter().filter(|(_, its)| its == words);
    items.next().unwrap().0
}

/// Below the map stands what a reader hears of the selected part, and the reader is on it.
#[test]
fn the_selected_part_has_its_words_below_the_map() {
    for side in [Side::Base, Side::Head] {
        for (number, part) in parts().into_iter().enumerate() {
            let mut hand = Hand::on(with(&whole_claims(), side), PANE);
            selects(&mut hand, part);
            hand.waits();
            let tree = hand.tree();
            let list = tree
                .nodes
                .iter()
                .find(|(_, node)| node.label() == Some("Map"));
            let on = list.unwrap().1.active_descendant().unwrap();
            let words = &heard(&whole_claims(), side)[number];
            assert_eq!(item(&hand, words), on);
            let selected = tree
                .nodes
                .iter()
                .filter(|(_, it)| it.is_selected() == Some(true));
            assert_eq!(selected.map(|(id, _)| *id).collect::<Vec<_>>(), [on]);
            let below = below(&mut hand.zoom, SIZE);
            assert_eq!(below.words, *words);
            assert_eq!(below.button, None);
        }
    }
}

/// A press on a part without a floor selects it.
#[test]
fn a_reader_selects_a_part_by_a_press() {
    let mut hand = Hand::on(with(&whole_claims(), Side::Head), PANE);
    let before = hand.zoom.camera().clone();
    let heard = heard(&whole_claims(), Side::Head);
    for number in [CHECKED, ONCE, 0] {
        let words = &heard[number];
        let press = asks(item(&hand, words), Action::Click);
        assert_eq!(hand.frame(vec![press]), Pressed::default());
        assert_eq!(*hand.zoom.camera(), before);
        assert_eq!(below(&mut hand.zoom, SIZE).words, *words);
    }
    // The keys go on from there.
    hand.waits();
    hand.types(egui::Key::ArrowDown);
    assert_eq!(below(&mut hand.zoom, SIZE).words, heard[1]);
}

/// It was told of the old answer, and the map isn't drawn again before the press comes.
#[test]
fn a_press_of_a_reader_while_an_answer_comes_selects_nothing_of_the_old_one() {
    let step = |name| same(made(0, &[(Symbol::Cube, name)], false));
    let mut hand = Hand::on(with(&step("one"), Side::Head), PANE);
    let press = asks(item(&hand, "step one"), Action::Click);
    hand.zoom.show_inside(read(&id(&claims()), &step("other")));
    hand.frame(vec![press]);
    let words = below(&mut hand.zoom, SIZE).words;
    assert!(words.starts_with("function claims_for_routed"), "{words}");
}

/// Around its solid.
#[test]
fn each_part_has_its_place_for_a_reader() {
    let steps = SYMBOLS.map(|symbol| (symbol, "f"));
    let opened = same(made(2, &steps, true));
    let sheets = [takes(0, 2), takes(1, 2)].map(|place| (place, SLANTED.to_vec()));
    let steps = SYMBOLS.into_iter().enumerate();
    let steps = steps.map(|(at, symbol)| {
        let place = in_row(at, 5, symbol == Symbol::Diamond);
        (place, outline_of(symbol))
    });
    let all: Vec<(Place, _)> = sheets
        .into_iter()
        .chain(steps)
        .chain([(GIVES, SLANTED.to_vec())])
        .collect();
    let items = items(with(&opened, Side::Head));
    assert_eq!(items.len(), all.len());
    for ((words, at, _), (place, outline)) in items.iter().zip(all) {
        let ends = [0.0, place.height].map(|up| corners(place, &outline, up));
        let around = Rect::from_points(&ends.concat());
        let is_there = around.min.distance(at.min) < 0.1 && around.max.distance(at.max) < 0.1;
        assert!(is_there, "{words}: {at} and not {around}");
    }
}

/// Marks that turn text around and names without end, as on the rest of the map.
#[test]
fn odd_names_of_parts_are_told_by_their_numbers() {
    let long = "x".repeat(2_000);
    let name = format!("a\u{202E}b{long}");
    let opened = same(made(0, &[(Symbol::Cube, &name)], false));
    let words = format!("step a[U+202E]b{}…", "x".repeat(997));
    assert_eq!(heard(&opened, Side::Head), [words]);
}

#[test]
fn the_design_page_has_the_words_of_parts() {
    for words in [
        "goes in ctx: &CallContext",
        "comes out",
        "step",
        "decision",
        "filter step",
        "map step",
        "loop",
        "reduce step",
        "filter step scopes = filter, removed, not in this version",
        "something in it changed",
        "what it uses changed",
        "500 of 100,000 lines shown",
        "500 of 65,600 inputs shown",
        ", and another one changed",
        "only one version can be shown, so changes aren't marked",
    ] {
        assert!(PAGE.contains(&format!("`{words}`")), "the page has {words}");
    }
}

/// With the pointer on it.
#[test]
fn the_lines_of_a_hovered_part_say_nothing_below_the_map() {
    let mut hand = Hand::on(with(&whole_claims(), Side::Head), PANE);
    let before = below(&mut hand.zoom, SIZE).words;
    hand.frame(vec![Event::PointerMoved(middle(parts()[CHECKED]))]);
    hand.waits();
    assert_eq!(below(&mut hand.zoom, SIZE).words, before);
    assert!(before.starts_with("function claims_for_routed"), "{before}");
    assert!(id(&claims()).to_string().ends_with("claims_for_routed"));
}
