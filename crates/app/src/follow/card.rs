//! What the card below the map says of the stop you are at: what the code says (D-184, D-190), and
//! what Claude said of it (D-217). Names stand apart from what Orrery says, and so does all that is
//! Claude's, so that none of it can pass for its words (D-95).

use std::borrow::Cow;
use std::collections::BTreeMap;

use service::api::inside::{
    Called, CanEnd, Change, CodeText, ComparedStep, ComparedWay, Each, Giver, Leaves, ListedStep,
    SaidOfFunction, StepInCommit, Symbol, ToldBy,
};
use service::api::queries::Side;
use service::api::{NarratorName, RepoPath, StepExplanation};

use super::walk::{NoStop, Walk};
use crate::look::words::can_end;
use crate::panels::letters::told;
use crate::panels::words::{generated, grouped};

/// How many of each the card names at most.
const GIVERS: usize = 20;
const WAYS: usize = 50;
const STEPS_OF_A_WAY: usize = 10;

/// For the version before, of a Function that the head has.
const ABOUT_THE_VERSION_AFTER: &str = "Claude's words are about the version after.";

/// A part of a row, in the font that belongs to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Piece {
    /// Of the Repository, cut if it is long.
    Code(String),
    /// Of Orrery.
    Text(Cow<'static, str>),
    /// Of Claude, as typed. It stands on a ground of its own.
    Claude(String),
    /// That what is Claude's was generated, on the same ground since it has the name of the writer.
    Generated(String),
}

/// One row of the card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// What the row is about, such as `Uses`. Empty for the same as above, and for a sentence.
    pub label: &'static str,
    /// What it says.
    pub pieces: Vec<Piece>,
}

/// What there is to say where you are.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Card {
    /// The kind of the step, its name and what became of it. Empty without a step.
    pub title: Vec<Piece>,
    /// Whether the call can end in it, which stands behind the title.
    pub end: Option<Piece>,
    /// What it uses, gives and does, or why there is no stop here.
    pub rows: Vec<Row>,
    /// What the button into the step says, if anything in it belongs to the value.
    pub into: Option<Vec<Piece>>,
    /// What a reader hears, one sentence after the other: the number of the stop, the title and the
    /// end, the facts, and then all that is Claude's.
    heard: Vec<Vec<Piece>>,
}

impl Card {
    /// The card of where you are, with what is said of the Function.
    pub fn of(walk: &Walk, said: Option<&SaidOfFunction>) -> Self {
        let name = walk.name();
        let side = walk.side();
        let step = walk.step().and_then(|id| walk.list().step_at(id));
        // Only what is said of the head can be about another version than one that is there.
        let is_of_the_other = side == Side::Base
            && said.is_some_and(|said| said.side() != side && said.has_an_explanation());
        let note = is_of_the_other.then(|| row("", vec![text(ABOUT_THE_VERSION_AFTER)]));
        let Some(step) = step else {
            let why = walk.no_stop().and_then(|why| no_stop(why, walk, name));
            let rows: Vec<_> = why.into_iter().chain(note).collect();
            return Self {
                heard: rows.iter().map(sentence).collect(),
                rows,
                ..Self::default()
            };
        };
        let says = Says {
            walk,
            side,
            name,
            steps: by_number(&walk.list().steps),
            said,
            has_claudes: true,
        };
        let title = says.title(step);
        let end = step.can_end(side);
        let end = end.map(|end| text(format!(", {}", can_end(end))));
        let mut first = vec![];
        if let Some((number, all)) = walk.number() {
            first.push(text(format!("{} of {}, ", grouped(number), grouped(all))));
        }
        first.extend(title.iter().cloned().chain(end.clone()));
        let mut rows = says.rows(step);
        rows.extend(note.clone());
        let claudes = says.heard_of_claude(step);
        let says = Says {
            has_claudes: false,
            ..says
        };
        let facts = says.rows(step).into_iter().chain(note);
        let mut heard = vec![first];
        heard.extend(facts.map(|row| sentence(&row)));
        heard.extend(claudes);
        Self {
            rows,
            into: says.way_in(),
            title,
            end,
            heard,
        }
    }

    /// What a reader hears of it: its number, the step, whether the call can end there, the facts,
    /// and then what is Claude's.
    pub fn told(&self) -> String {
        let sentences = self.heard.iter().map(|pieces| {
            let mut words = told_pieces(pieces);
            // Claude's words have an end of their own.
            let ends: &[_] = match pieces.last() {
                Some(Piece::Claude(_)) => &[".", "?", "!", ".”", "?”", "!”"],
                _ => &["."],
            };
            if !ends.iter().any(|end| words.ends_with(end)) {
                words.push('.');
            }
            words
        });
        sentences.collect::<Vec<_>>().join(" ")
    }
}

/// What a step is, said of one version.
struct Says<'a> {
    walk: &'a Walk,
    side: Side,
    /// That of the value. None for every step.
    name: Option<&'a CodeText>,
    steps: BTreeMap<ListedStep, &'a ComparedStep>,
    said: Option<&'a SaidOfFunction>,
    /// Whether what Claude said stands among the facts. A Function that it names for a call does
    /// in any case.
    has_claudes: bool,
}

impl Says<'_> {
    fn title(&self, step: &ComparedStep) -> Vec<Piece> {
        let mut title = vec![text(format!("{} ", kind(step.symbol).unwrap_or("step")))];
        title.extend(self.step_name(step));
        // Nobody knows what changed if only one version could be read.
        let became = match step.step.change() {
            _ if self.walk.is_read_in_part() => None,
            Change::Same => None,
            Change::Changed => Some(", changed"),
            Change::OnlyHead => Some(", new"),
            Change::OnlyBase => Some(", removed"),
        };
        title.extend(became.map(text));
        title
    }

    fn rows(&self, step: &ComparedStep) -> Vec<Row> {
        let said = self.said_of(step);
        let line = said.map(|said| {
            let line = Piece::Claude(said.line().to_owned());
            row("", vec![line, text(" "), self.generated()])
        });
        let mut rows: Vec<_> = line.into_iter().collect();
        rows.extend(self.uses(step));
        let of_side = step.step.sides().on(self.side);
        rows.extend(of_side.and_then(|own| self.calls(step, own)));
        if let Some(gives) = of_side.and_then(|step| step.bound_to.as_ref()) {
            let mut pieces = vec![code(gives)];
            pieces.extend(behind(said.and_then(StepExplanation::holds)));
            rows.push(row("Gives", pieces));
        }
        rows.extend(match of_side.and_then(|step| step.may_leave) {
            // The title says the first.
            Some(Leaves::Call) | None => None,
            Some(_) => Some(row("", vec![text("can end this callback")])),
        });
        let ways = step.ways.iter();
        let ways = ways.filter_map(|way| Some((way, *way.leaves.sides().on(self.side)?)));
        let ways: Vec<_> = ways.collect();
        let ends = said.and_then(StepExplanation::ends);
        // Nobody knows which one Claude means if there are more, or if it isn't shown.
        let mut ending = (0..)
            .zip(&ways)
            .filter(|(_, (_, it))| *it == Some(Leaves::Call));
        let first = ending.next().map(|(at, _)| at);
        let its_way = first.filter(|at| *at < WAYS && ending.next().is_none());
        for (at, (way, leaves)) in (0..).zip(ways.iter().take(WAYS)) {
            let mut row = self.way(way, *leaves);
            row.pieces
                .extend(behind(ends.filter(|_| its_way == Some(at))));
            rows.push(row);
        }
        rows.extend(more(ways.len(), WAYS).map(|more| row("", vec![more])));
        if let Some(ends) = ends.filter(|_| its_way.is_none()) {
            rows.push(row("", where_it_ends(ends)));
        }
        if let Some(name) = self.name.filter(|_| self.walk.is_at_the_end()) {
            let words = [
                text("No step after this uses "),
                code(name),
                text(" by name."),
            ];
            rows.push(row("", words.into()));
        }
        // With a line that has said so.
        let mut pieces = rows.iter().flat_map(|row| &row.pieces);
        if said.is_none() && pieces.any(|piece| matches!(piece, Piece::Claude(_))) {
            rows.push(row("", vec![self.generated()]));
        }
        rows
    }

    /// What is said of this step, if that stands among the facts.
    fn said_of(&self, step: &ComparedStep) -> Option<&StepExplanation> {
        self.said
            .filter(|_| self.has_claudes)?
            .of_step(step, self.side)
    }

    /// The names here that Claude says something of, each with that: what the stop uses, and what
    /// the step gives. What a step hands in has no name in the card.
    fn held<'s>(&'s self, step: &'s ComparedStep) -> Vec<(&'s CodeText, &'s str)> {
        let stop = self.walk.stop().filter(|_| !self.walk.is_beside());
        let givers = stop.map_or(&[][..], |stop| &stop.uses);
        let givers = givers.iter().take(GIVERS);
        let used = givers.filter_map(|giver| match giver {
            Giver::Input(input) => Some((self.walk.name_of(*input)?, self.of_input(*giver)?)),
            Giver::Step(_) if self.is_handed_in(*giver) => None,
            Giver::Step(giver) => self.given(self.steps.get(giver)?),
        });
        used.chain(self.given(step)).collect()
    }

    /// What Claude says of an input. None for a step.
    fn of_input(&self, giver: Giver) -> Option<&str> {
        let Giver::Input(input) = giver else {
            return None;
        };
        let said = self.said.filter(|_| self.has_claudes)?;
        Some(said.of_input(input, self.side)?.holds())
    }

    /// The name of what a step gives, and what Claude says of that.
    fn given<'s>(&'s self, step: &'s ComparedStep) -> Option<(&'s CodeText, &'s str)> {
        let name = step.step.sides().on(self.side)?.bound_to.as_ref()?;
        Some((name, self.said_of(step)?.holds()?))
    }

    /// All that a reader hears of Claude's after the facts, with who wrote it first.
    fn heard_of_claude(&self, step: &ComparedStep) -> Vec<Vec<Piece>> {
        let said = self.said_of(step);
        let mut heard = vec![];
        heard.extend(said.map(|said| vec![Piece::Claude(said.line().to_owned())]));
        heard.extend(self.held(step).into_iter().map(|(name, holds)| {
            let mut pieces = vec![code(name)];
            pieces.extend(behind(Some(holds)));
            pieces
        }));
        let ends = said.and_then(StepExplanation::ends);
        heard.extend(ends.map(where_it_ends));
        if !heard.is_empty() {
            heard.insert(0, vec![self.generated()]);
        }
        heard
    }

    fn generated(&self) -> Piece {
        let by = self.said.and_then(SaidOfFunction::by);
        Piece::Generated(generated(by.map(NarratorName::as_str)))
    }

    /// Where the code is that a step calls (D-203, D-217). None if it calls nothing, and if nothing
    /// is known.
    fn calls(&self, step: &ComparedStep, own: &StepInCommit) -> Option<Row> {
        let called = self.said.and_then(|said| said.called(step, self.side));
        let Some(called) = called.filter(|called| called.by == ToldBy::Narrator) else {
            return calls(own);
        };
        let pieces = vec![
            code(&CodeText::new(called.name.as_str())),
            text(", in "),
            code(&CodeText::new(file_name(called.path))),
            text(", "),
            self.generated(),
        ];
        Some(row("Calls", pieces))
    }

    /// A step that only has others inside it which use the value says nothing here.
    fn uses(&self, step: &ComparedStep) -> Vec<Row> {
        if self.walk.is_beside() {
            // What is in it can still leave with the value, which is no step (D-194, D-195).
            let mut ways = step.ways.iter();
            let has_ways = ways.any(|way| way.leaves.sides().on(self.side).is_some());
            let words = if has_ways || step.symbol == Symbol::Hexagon(Each::Loop) {
                "no step in it uses "
            } else {
                "doesn't use "
            };
            let name = self.name.map(|name| row("", vec![text(words), code(name)]));
            return name.into_iter().collect();
        }
        let givers = self.walk.stop().map_or(&[][..], |stop| &stop.uses);
        let named = givers.iter().take(GIVERS).map(|giver| self.giver(*giver));
        let mut rows: Vec<_> = named.map(|pieces| row("", pieces)).collect();
        rows.extend(more(givers.len(), GIVERS).map(|more| row("", vec![more])));
        if let Some(first) = rows.first_mut() {
            first.label = "Uses";
        }
        rows
    }

    /// Whether the stop has this from a step around it, which isn't done yet.
    fn is_handed_in(&self, giver: Giver) -> bool {
        let stop = self.walk.stop();
        stop.is_some_and(|stop| self.walk.list().is_handed_in(stop, giver))
    }

    /// Where something that the stop uses comes from.
    fn giver(&self, giver: Giver) -> Vec<Piece> {
        let step = match giver {
            Giver::Input(input) => {
                let name = self.walk.name_of(input).map(code);
                let mut pieces: Vec<_> = name.into_iter().collect();
                pieces.extend(behind(self.of_input(giver)));
                pieces.push(text(", goes in"));
                return pieces;
            }
            Giver::Step(step) => self.steps.get(&step),
        };
        let Some(step) = step else {
            return vec![];
        };
        let kind = kind(step.symbol);
        let is_handed_in = self.is_handed_in(giver);
        let of_side = step.step.sides().on(self.side);
        let given = of_side.and_then(|step| step.bound_to.as_ref());
        let mut pieces = match given {
            _ if is_handed_in => vec![text(format!(
                "handed in by the {} ",
                kind.unwrap_or("call")
            ))],
            Some(given) => {
                let mut pieces = vec![code(given)];
                pieces.extend(behind(self.given(step).map(|(_, holds)| holds)));
                pieces.push(text(", made by "));
                pieces
            }
            None => vec![text("the result of ")],
        };
        if let Some(kind) = kind.filter(|_| !is_handed_in) {
            pieces.push(text(format!("the {kind} ")));
        }
        pieces.extend(self.step_name(step));
        if let Some(name) = self.name {
            pieces.extend([text(", from "), code(name)]);
        }
        pieces
    }

    /// What a decision does if this is the answer. It never says that a way goes on.
    fn way(&self, way: &ComparedWay, leaves: Option<Leaves>) -> Row {
        let mut pieces = vec![code(&way.answer), text(": ")];
        let does = match leaves {
            Some(leaves) => Some(leaving(leaves)),
            None => way
                .can_end_inside(self.side)
                .then(|| can_end(CanEnd::Inside)),
        };
        let names = way.steps.iter().filter_map(|step| self.step_name(step));
        let names: Vec<_> = names.collect();
        pieces.extend(match (does, names.is_empty()) {
            (Some(does), true) => vec![text(does)],
            (Some(does), false) => vec![text(does), text(", with ")],
            (None, true) => vec![text("no steps")],
            (None, false) => vec![],
        });
        let all = names.len();
        for (at, name) in names.into_iter().take(STEPS_OF_A_WAY).enumerate() {
            pieces.extend((at > 0).then(|| text(", ")));
            pieces.push(name);
        }
        if let Some(more) = more(all, STEPS_OF_A_WAY) {
            pieces.extend([text(" "), more]);
        }
        row("", pieces)
    }

    fn way_in(&self) -> Option<Vec<Piece>> {
        let stop = self.walk.stop().filter(|_| !self.walk.is_beside())?;
        if stop.further_in == 0 || !self.walk.has_floor(&stop.id) {
            return None;
        }
        let steps = if stop.further_in == 1 {
            "step"
        } else {
            "steps"
        };
        let mut pieces = vec![text(format!(
            "Go into it: {} {steps}",
            grouped(stop.further_in)
        ))];
        if let Some(name) = self.name {
            pieces.extend([text(" with "), code(name)]);
        }
        Some(pieces)
    }

    /// None if this version lacks the step.
    fn step_name(&self, step: &ComparedStep) -> Option<Piece> {
        Some(code(&step.step.sides().on(self.side)?.name))
    }
}

fn file_name(path: &RepoPath) -> &str {
    let path = path.as_str();
    path.rsplit('/').next().unwrap_or(path)
}

/// What Orrery itself says of that.
fn calls(step: &StepInCommit) -> Option<Row> {
    let pieces = match step.called.as_ref()? {
        Called::InFile(function) => vec![
            code(&CodeText::new(function.as_str())),
            text(", in this file"),
        ],
        Called::InFunction => vec![text("in this function")],
        Called::Imported => vec![text("imported. Orrery doesn't know where it leads.")],
        Called::NotKnown => vec![match step.calls.len() {
            0 | 1 => text("Orrery doesn't know where its code is."),
            calls => text(format!(
                "{} calls. Orrery doesn't know where their code is.",
                grouped(calls)
            )),
        }],
    };
    Some(row("Calls", pieces))
}

/// Why there is no stop. None where the floor says it.
fn no_stop(why: NoStop, walk: &Walk, name: Option<&CodeText>) -> Option<Row> {
    let version = match walk.side() {
        Side::Base => "in the version before.",
        Side::Head => "in the version after.",
    };
    let pieces = match (why, name) {
        (NoStop::NotOpened, _) => return None,
        (NoStop::NoFunction, _) => vec![text(format!("This function isn't {version}"))],
        (NoStop::NoStep, _) => vec![text(format!("This step isn't {version}"))],
        (NoStop::NoValue, Some(name)) => {
            vec![code(name), text(format!(" doesn't go in here {version}"))]
        }
        (NoStop::NotUsed, Some(name)) => {
            vec![text("No step in this version uses "), code(name), text(".")]
        }
        (NoStop::NotUsedInHere { is_used_in_other }, Some(name)) => {
            let end = if is_used_in_other {
                text(format!(" {version}"))
            } else {
                text(".")
            };
            vec![text("No step in here uses "), code(name), end]
        }
        (_, None) => vec![text("No steps to show here.")],
    };
    Some(row("", pieces))
}

/// The kind of a step. None for a plain one.
fn kind(symbol: Symbol) -> Option<&'static str> {
    match symbol {
        Symbol::Diamond => Some("decision"),
        Symbol::Funnel => Some("filter step"),
        Symbol::Hexagon(Each::ListCall) => Some("map step"),
        Symbol::Hexagon(Each::Loop) => Some("loop"),
        Symbol::Wedge => Some("reduce step"),
        Symbol::Cube => None,
    }
}

/// The words for a way that leaves (D-184), the same as on the map.
fn leaving(leaves: Leaves) -> &'static str {
    match leaves {
        Leaves::Call => "ends the call",
        Leaves::Callback => "ends this callback",
        Leaves::Round => "goes on with the next round",
        Leaves::Loop => "leaves the loop",
        Leaves::Switch => "leaves the switch",
        Leaves::Block => "leaves this block",
        Leaves::Catch => "goes to the catch",
    }
}

fn by_number(steps: &[ComparedStep]) -> BTreeMap<ListedStep, &ComparedStep> {
    let mut all = BTreeMap::new();
    let mut left: Vec<_> = steps.iter().collect();
    while let Some(step) = left.pop() {
        all.insert(step.number, step);
        left.extend(&step.inside);
        left.extend(step.ways.iter().flat_map(|way| &way.steps));
    }
    all
}

/// What stands behind the first `most` of so many.
fn more(all: usize, most: usize) -> Option<Piece> {
    (all > most).then(|| text(format!("and {} more", grouped(all - most))))
}

/// What Claude says of what stands before it, if anything. The marks around it are there so that it
/// isn't told apart by its ground alone.
fn behind(words: Option<&str>) -> Vec<Piece> {
    words.map_or(vec![], |words| {
        vec![text(": "), Piece::Claude(format!("“{words}”"))]
    })
}

fn where_it_ends(words: &str) -> Vec<Piece> {
    let mut pieces = vec![text("Where the call ends")];
    pieces.extend(behind(Some(words)));
    pieces
}

/// A row as a reader hears it.
fn sentence(row: &Row) -> Vec<Piece> {
    let label = (!row.label.is_empty()).then(|| text(format!("{}: ", row.label)));
    label
        .into_iter()
        .chain(row.pieces.iter().cloned())
        .collect()
}

fn row(label: &'static str, pieces: Vec<Piece>) -> Row {
    Row { label, pieces }
}

fn code(name: &CodeText) -> Piece {
    Piece::Code(name.shown().into_owned())
}

fn text(words: impl Into<Cow<'static, str>>) -> Piece {
    Piece::Text(words.into())
}

fn told_pieces(pieces: &[Piece]) -> String {
    let words = pieces.iter().map(|piece| match piece {
        Piece::Code(words) | Piece::Claude(words) | Piece::Generated(words) => told(words),
        Piece::Text(words) => words.clone().into_owned(),
    });
    words.collect()
}
