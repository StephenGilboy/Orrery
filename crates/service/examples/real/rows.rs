//! The inside of a Function as rows to hold against the code.

use core_rules::inside::{
    Call, Change, Compared, ComparedInside, ComparedStep, ComparedWay, Each, Input, Leaves, Sides,
    StepInCommit, Symbol,
};
use core_rules::model::{FunctionEdit, LineRange};
use core_rules::world::Presence;

/// One thing inside a Function.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// Its first and last line in the base and in the head, if it has any there.
    lines: [Option<(u32, u32)>; 2],
    /// What became of it and what it is, further in for each level.
    pub text: String,
    /// What it is before and after, where that isn't the same.
    sides: Option<[String; 2]>,
}

impl Row {
    fn new(lines: [Option<(u32, u32)>; 2], change: &str, depth: usize, words: &str) -> Self {
        Self {
            lines,
            text: format!("{change}: {:1$}{words}", "", 2 * depth),
            sides: None,
        }
    }

    /// The words are those of the head, if it has any. Those of both stand below if they differ.
    fn of(
        lines: [Option<(u32, u32)>; 2],
        change: Change,
        depth: usize,
        words: Sides<String>,
    ) -> Self {
        let row = |one: &str| Self::new(lines, name_of(change), depth, one);
        match words {
            Sides::Base(one) | Sides::Head(one) => row(&one),
            Sides::Both { base, head } => Self {
                sides: (base != head).then(|| [base.clone(), head.clone()]),
                ..row(&head)
            },
        }
    }

    /// As it is printed, under columns for the lines before and after.
    pub fn printed(&self) -> Vec<String> {
        let [base, head] = self.lines.map(|lines| match lines {
            None => String::new(),
            Some((first, last)) if first == last => first.to_string(),
            Some((first, last)) => format!("{first}-{last}"),
        });
        let mut printed = vec![format!("{base:>9} {head:>9}  {}", self.text)];
        if let Some([base, head]) = &self.sides {
            printed.push(format!("{:23}before: {base}", ""));
            printed.push(format!("{:23}after:  {head}", ""));
        }
        printed
    }
}

/// A row for each thing in it: what goes in, the steps with all that is in them, what comes out
/// and the calls that were left out.
///
/// If none of them differs though the code did, one more says so. That needs the edit, and it is
/// not to be asked of a Function that opened in part.
pub fn rows(list: &ComparedInside, edit: Option<FunctionEdit>) -> Vec<Row> {
    let mut rows: Vec<Row> = list.takes.iter().map(takes).collect();
    all(&list.steps, 0, &mut rows);
    rows.extend(list.gives.iter().map(|gives| {
        let words = gives
            .sides()
            .clone()
            .map(|gives| format!("gives {}", shown(gives.as_str())));
        Row::of([None; 2], gives.change(), 0, words)
    }));
    let left_out: Vec<Row> = list.left_out.iter().map(left_out).collect();
    let is_same = |row: &Row| row.text.starts_with("same: ");
    let nothing_differs = rows.iter().chain(&left_out).all(is_same);
    let of_code = matches!(edit, Some(FunctionEdit::Signature | FunctionEdit::Body));
    if of_code && nothing_differs {
        let uses = list.uses.iter().any(|it| it.presence != Presence::InBoth);
        let what = match uses {
            true => "what a step uses",
            false => "something that isn't drawn here",
        };
        rows.push(Row::new([None; 2], name_of(Change::Changed), 0, what));
    }
    rows.extend(left_out);
    rows
}

/// The rows of the steps on the Function's own floor, without what is in them.
pub fn floor(list: &ComparedInside) -> Vec<Row> {
    list.steps.iter().map(|one| step(one, 0)).collect()
}

/// These steps and all in them. It calls itself, and an `Inside` is never too deep for that.
fn all(steps: &[ComparedStep], depth: usize, rows: &mut Vec<Row>) {
    for one in steps {
        rows.push(step(one, depth));
        all(&one.inside, depth + 1, rows);
        for one in &one.ways {
            rows.push(way(one, depth + 1));
            all(&one.steps, depth + 2, rows);
        }
    }
}

fn takes(input: &Compared<Input>) -> Row {
    let words = input.sides().clone().map(|input| {
        let name = shown(input.name.as_str());
        let written = input.written_type;
        let written = written.map(|it| format!(": {}", shown(it.as_str())));
        format!("takes {name}{}", written.unwrap_or_default())
    });
    Row::of([None; 2], input.change(), 0, words)
}

fn step(step: &ComparedStep, depth: usize) -> Row {
    let (change, sides) = (step.step.change(), step.step.sides());
    let lines = [sides.base(), sides.head()].map(|one| one.map(|one| ends(one.lines)));
    let words = sides.clone().map(|one| words_of(step.symbol, &one));
    let mut row = Row::of(lines, change, depth, words);
    if step.changed_inside && change == Change::Same {
        row.text.insert_str("same".len(), ", changed inside");
    }
    // What changed can be in the own text alone.
    if let Sides::Both { base, head } = sides
        && (row.sides.is_some() || change == Change::Changed)
    {
        row.sides = Some([base, head].map(|one| {
            let text = shown(one.text.as_str());
            format!("{} = {text}", words_of(step.symbol, one))
        }));
    }
    row
}

fn words_of(symbol: Symbol, step: &StepInCommit) -> String {
    let symbol = match symbol {
        Symbol::Diamond => "diamond",
        Symbol::Funnel => "funnel",
        Symbol::Hexagon(Each::ListCall) => "hexagon",
        Symbol::Hexagon(Each::Loop) => "loop",
        Symbol::Wedge => "wedge",
        Symbol::Cube => "cube",
    };
    let mut words = format!("{symbol} {}", shown(step.name.as_str()));
    if let Some(name) = &step.bound_to {
        words += &format!(", bound to {}", shown(name.as_str()));
    }
    if let Some(leaves) = step.may_leave {
        words += &format!(", or {}", where_to(leaves));
    }
    if !step.calls.is_empty() {
        let calls = step.calls.iter().map(|call| shown(call.name.as_str()));
        words += &format!(" [{}]", calls.collect::<Vec<_>>().join(", "));
    }
    words
}

fn way(way: &ComparedWay, depth: usize) -> Row {
    let answer = shown(way.answer.as_str());
    let words = way.leaves.sides().clone().map(|leaves| match leaves {
        None => format!("way {answer}"),
        Some(leaves) => format!("way {answer}, {}", where_to(leaves)),
    });
    Row::of([None; 2], way.leaves.change(), depth, words)
}

fn left_out(call: &Sides<Call>) -> Row {
    let line = |call: Option<&Call>| call.map(|it| (it.place.line.get(), it.place.line.get()));
    let lines = [line(call.base()), line(call.head())];
    let change = match call {
        Sides::Base(_) => Change::OnlyBase,
        Sides::Head(_) => Change::OnlyHead,
        Sides::Both { .. } => Change::Same,
    };
    let words = call
        .clone()
        .map(|call| format!("left out {}", shown(call.name.as_str())));
    Row::of(lines, change, 0, words)
}

fn ends(lines: LineRange) -> (u32, u32) {
    (lines.first().get(), lines.last().get())
}

fn name_of(change: Change) -> &'static str {
    match change {
        Change::Same => "same",
        Change::Changed => "changed",
        Change::OnlyBase => "gone",
        Change::OnlyHead => "new",
    }
}

/// The words of D-184.
fn where_to(leaves: Leaves) -> &'static str {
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

/// A text from the Repository with the marks escaped that move or turn text, or that can't be
/// seen. A backslash becomes two, and quotes stay as they are.
pub fn shown(text: &str) -> String {
    let mut shown = String::with_capacity(text.len());
    for letter in text.chars() {
        match letter {
            '"' | '\'' => shown.push(letter),
            _ => shown.extend(letter.escape_debug()),
        }
    }
    shown
}
