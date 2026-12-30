//! Following a value, with no window: APP-0034, D-184, D-190.
#![cfg(test)]

#[path = "panels/answers.rs"]
mod answers;
#[path = "follow/cards.rs"]
mod cards;
#[path = "follow/drawn.rs"]
mod drawn;
#[path = "follow/edges.rs"]
mod edges;
#[path = "../../core/tests/insides/mod.rs"]
mod insides;
#[path = "follow/plain.rs"]
mod plain;
#[path = "follow/said.rs"]
mod said;
#[path = "../../core/tests/insides/tree.rs"]
mod tree;
#[path = "follow/writer.rs"]
mod writer;

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;

use app::follow::{Card, Main, NoStop, Piece, Walk};
use core_rules::inside::{
    Called, CanEnd, Change, ComparedInside, ComparedStep, Each, Followed, Giver, InnerNumber,
    InnerStep, Inside, InsideParts, Leaves, ListedInput, ListedStep, NotOpened, Sides,
    StepInCommit, Symbol, compare, place_inside,
};
use core_rules::model::Side;
use core_rules::walk::InnerPath;
use core_rules::world::Presence;
use insides::{any_inside, generated_lines, text};
use proptest::prelude::*;
use proptest::sample::Index;
use service::api::inside::{InsideInPlace, OpenedFunction};
use tree::{PUBLISHING, READ_R2, function};

const SIDES: [Side; 2] = [Side::Base, Side::Head];

fn in_place(sides: Sides<InsideParts>) -> InsideInPlace {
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

/// A Function as the window has it.
#[derive(Debug, Clone)]
struct Opened {
    function: OpenedFunction,
    presence: Presence,
}

impl Opened {
    fn both(base: InsideParts, head: InsideParts) -> Self {
        Self {
            function: OpenedFunction::Whole(in_place(Sides::Both { base, head })),
            presence: Presence::InBoth,
        }
    }

    fn new(head: InsideParts) -> Self {
        Self {
            function: OpenedFunction::Whole(in_place(Sides::Head(head))),
            presence: Presence::OnlyHead,
        }
    }

    fn removed(base: InsideParts) -> Self {
        Self {
            function: OpenedFunction::Whole(in_place(Sides::Base(base))),
            presence: Presence::OnlyBase,
        }
    }

    /// The base couldn't be taken apart.
    fn in_part(head: InsideParts) -> Self {
        Self {
            function: OpenedFunction::InPart {
                inside: in_place(Sides::Head(head)),
                missing: Side::Base,
                reason: NotOpened::NotUnderstood,
            },
            presence: Presence::InBoth,
        }
    }

    fn inside(&self) -> &InsideInPlace {
        match &self.function {
            OpenedFunction::Whole(inside) | OpenedFunction::InPart { inside, .. } => inside,
            OpenedFunction::Refused(_) => panic!("refused"),
        }
    }

    fn list(&self) -> &ComparedInside {
        &self.inside().list
    }

    /// The input with this name in either version, or every step for `*`.
    fn value(&self, name: &str) -> Option<ListedInput> {
        if name == "*" {
            return None;
        }
        let takes = &self.list().takes;
        let has_name = |side| {
            takes.iter().position(|input| {
                let input = of(side, input.sides());
                input.is_some_and(|input| input.name.as_str() == name)
            })
        };
        let at = has_name(Side::Head).or_else(|| has_name(Side::Base));
        ListedInput::new(at.unwrap() as u32 + 1)
    }

    fn walk(&self, name: &str, side: Side) -> Walk {
        Walk::new(&self.function, self.presence, self.value(name), side).unwrap()
    }
}

fn of<T>(side: Side, sides: &Sides<T>) -> Option<&T> {
    match side {
        Side::Base => sides.base(),
        Side::Head => sides.head(),
    }
}

fn on(side: Side, step: &ComparedStep) -> Option<&StepInCommit> {
    of(side, step.step.sides())
}

fn other(side: Side) -> Side {
    match side {
        Side::Base => Side::Head,
        Side::Head => Side::Base,
    }
}

/// The way to a step, or to the floor in it. None for that of the Function.
fn path(numbers: &[u32]) -> Option<InnerPath> {
    let numbers = numbers.iter().map(|it| NonZeroU32::new(*it).unwrap());
    InnerPath::new(numbers.collect()).ok()
}

fn at(numbers: &[u32]) -> InnerPath {
    path(numbers).unwrap()
}

fn numbers(path: Option<&InnerPath>) -> Vec<u32> {
    let numbers = path.map_or(&[][..], InnerPath::numbers);
    numbers.iter().map(|it| it.get()).collect()
}

/// The way to each step of the list.
fn all_steps(list: &ComparedInside) -> Vec<Vec<u32>> {
    let mut found: Vec<Vec<u32>> = vec![];
    let mut floors = vec![vec![]];
    while let Some(outer) = floors.pop() {
        let inner = (1..).map(|number| [&outer[..], &[number]].concat());
        let inner: Vec<_> = inner
            .take_while(|it| list.step_at(&at(it)).is_some())
            .collect();
        floors.extend(inner.iter().cloned());
        found.extend(inner);
    }
    found.sort();
    found
}

/// Names that tell the inputs apart, so that a value of one Commit can be found in the list.
fn with_names(mut parts: InsideParts, names: [&str; 4]) -> InsideParts {
    for (input, name) in parts.takes.iter_mut().zip(names) {
        input.name = text(name);
    }
    parts
}

/// Any Function in both Commits or in one, or with one that couldn't be taken apart, and what its
/// trees were.
fn any_opened() -> impl Strategy<Value = (Opened, [Option<InsideParts>; 2])> {
    (any_inside(), any_inside(), 0..6).prop_map(|(base, head, which)| {
        let base = with_names(base, ["p", "q", "r", "s"]);
        let head = with_names(head, ["r", "t", "p", "q"]);
        let [old, new] = [base.clone(), head.clone()];
        match which {
            0 => (Opened::new(head), [None, Some(new)]),
            1 => (Opened::removed(base), [Some(old), None]),
            2 => (Opened::in_part(head), [None, Some(new)]),
            _ => (Opened::both(base, head), [Some(old), Some(new)]),
        }
    })
}

/// The card as rows, with what is of the code between `\u{60}` and what is Claude's in `<>`.
fn written(card: &Card) -> Vec<String> {
    let words = |pieces: &[Piece]| {
        let words = pieces.iter().map(|piece| match piece {
            Piece::Code(name) => format!("`{name}`"),
            Piece::Text(words) => words.clone().into_owned(),
            Piece::Claude(words) => format!("<{words}>"),
            Piece::Generated(words) => format!("<<{words}>>"),
        });
        words.collect::<String>()
    };
    let mut rows = vec![];
    if !card.title.is_empty() {
        let end = card.end.as_ref().map(std::slice::from_ref);
        rows.push(words(&card.title) + &end.map(words).unwrap_or_default());
    }
    rows.extend(card.rows.iter().map(|row| match row.label {
        "" => words(&row.pieces),
        label => format!("{label} {}", words(&row.pieces)),
    }));
    rows.extend(card.into.iter().map(|into| format!("[{}]", words(into))));
    rows
}
