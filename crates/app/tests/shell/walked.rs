//! Whole walks in the window, into each step and out of it again, held against the stops that the
//! core gives: two real Functions, and any other.

use core_rules::inside::{CodeText, InsideParts, ListedInput, Sides};
use core_rules::model::PullRequestId;
use core_rules::walk::InnerPath;
use egui::accesskit::Role;
use proptest::prelude::*;
use service::api::inside::{InsideInPlace, OpenedFunction};
use service::api::queries::Side;

use super::followed::{CODE, in_place, source_from, there_beside};
use super::insides::{CLAIMS_FOR_ROUTED, FIRST, any_inside, claims_for_routed};
use super::open::state_565;
use super::tree::{READ_R2, function};
use super::window::Window;

/// The value that the main button follows, or None for every step.
type Value = Option<ListedInput>;

impl Window {
    /// All that stands under the map.
    fn card(&self) -> String {
        let map = self.part(Role::ListBox, "Map");
        let is_under = |at: egui::Rect| at.min.y >= map.max.y && map.x_range().contains(at.min.x);
        let mut words = String::new();
        for (text, ..) in self.drawn().iter().filter(|(_, at, _)| is_under(*at)) {
            words.push_str(text);
            words.push(' ');
        }
        words
    }

    /// Presses this button of the walk, and doesn't wait as long as a hand would.
    fn hurries(&mut self, name: &str) {
        let place = *self.part_named(name).last().unwrap();
        self.click_at(place.center());
        self.settle();
    }

    /// The whole name of the button into the step.
    fn way_in(&self) -> Option<String> {
        let mut names = self.names(Role::Button).into_iter();
        names.find(|name| name.starts_with("Go into it: "))
    }
}

/// Goes to each stop of this floor and into each that has a way in, and back out of the floor.
/// Gives the card of each on the way.
fn go_through(
    window: &mut Window,
    all: &InsideInPlace,
    value: Value,
    floor: Option<&InnerPath>,
) -> Vec<String> {
    let stops = all.list.follow(value, Side::Head, floor);
    let mut cards = vec![];
    for (at, stop) in stops.iter().enumerate() {
        let step = all.list.step_at(&stop.id).unwrap();
        let name = &step.step.sides().on(Side::Head).unwrap().name;
        let here = window.at();
        assert!(here.contains(name.as_str()), "{here} isn't {name:?}");
        assert!(window.draws(&format!("{} of {}", at + 1, stops.len())));
        if window.has(Role::Group, CODE) {
            let first = step.step.sides().on(Side::Head).unwrap().lines.first();
            let lit = window.lit_texts();
            assert!(lit.contains(&first.get().to_string()), "{name:?} {lit:?}");
            // On the Function's own floor each names something of the value.
            let names = window.lit_names().len();
            assert!(floor.is_some() || names > 0, "{name:?}");
        }
        let card = window.card();
        cards.push(card.clone());
        let way_in = window.way_in();
        assert_eq!(way_in.is_some(), stop.further_in > 0, "{card}");
        if let Some(way_in) = way_in {
            window.hurries(&way_in);
            cards.extend(go_through(window, all, value, Some(&stop.id)));
            assert_eq!((window.at(), window.card()), (here, card));
        }
        if at + 1 < stops.len() {
            window.hurries("Next");
        } else if floor.is_some() {
            window.hurries("Back out");
        } else {
            assert!(!window.part_named("From the start").is_empty());
        }
    }
    cards
}

/// All the cards of the walk that the main button begins, with this text beside it, from this line.
fn walk(parts: InsideParts, code: Option<(u32, &str)>) -> Vec<String> {
    let all = in_place(Sides::Head(parts));
    let value = all.list.first_value(Side::Head);
    let beside = |of: &PullRequestId| {
        let (first, text) = code?;
        Some(Sides::Head(source_from(
            of,
            Side::Head,
            first,
            text.to_owned(),
        )))
    };
    let (state, opened) = (state_565(), OpenedFunction::Whole(all.clone()));
    let (mut window, _) = there_beside(&state, "claims_for_routed", opened, beside);
    let name = |value: ListedInput| -> CodeText {
        let input = &all.list.takes[value.get() as usize - 1];
        input.sides().on(Side::Head).unwrap().name.clone()
    };
    let main = match value {
        Some(value) => format!("Follow {}", name(value).as_str()),
        None => "Go through every step".to_owned(),
    };
    if all.list.steps.is_empty() {
        assert!(window.part_named(&main).is_empty());
        return vec![];
    }
    window.hurries(&main);
    assert_eq!(window.has(Role::Group, CODE), code.is_some());
    go_through(&mut window, &all, value, None)
}

/// `continue` goes on with the next round, and only the check of what can't be copied ends the
/// call.
#[test]
fn read_r2_says_what_ends_the_call_and_what_only_the_round() {
    let mut cards = walk(function(READ_R2.0, READ_R2.1), None);
    // Its name on the map is that of the step around.
    let of = |cards: &[String], name: &str| -> Vec<String> {
        let begins = |card: &&String| card.starts_with(name);
        cards.iter().filter(begins).cloned().collect()
    };
    let null = of(&cards, "decision r === null");
    assert_eq!(null.len(), 1);
    assert!(null[0].contains("goes on with the next round"), "{null:?}");
    cards.retain(|card| card.contains("ends the call"));
    assert_eq!(cards.len(), 1, "{cards:?}");
    assert_eq!(of(&cards, "decision http.some").len(), 1);
}

#[test]
fn claims_for_routed_is_walked_to_its_end() {
    let cards = walk(claims_for_routed(), Some((FIRST, CLAIMS_FOR_ROUTED)));
    assert!(cards.len() > 3);
    let first = "decision !ctx.token_scopes.allows(required)";
    assert!(cards[0].starts_with(first), "{}", cards[0]);
    assert!(cards[0].contains("ends the call"), "{}", cards[0]);
}

proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: None,
        ..ProptestConfig::with_cases(24)
    })]

    #[test]
    fn any_function_is_walked_to_its_end(parts in any_inside()) {
        walk(parts, None);
    }
}
