//! From what was found to an [`Inside`].

use std::collections::BTreeSet;
use std::mem::take;

use core_rules::inside::{
    Call, CodeText, Column, InnerNumber, InnerStep, Input, Inside, InsideError, InsideParts,
    NotOpened, Place, Way,
};
use core_rules::model::{LineNumber, LineRange};
use tree_sitter::Node;

use super::chain::{CallName, ChainCall};
use super::grammar::Grammar;
use super::steps::{Name, Rule, StepAt, steps};
use super::texts::Texts;
use super::tokens::Tokens;

/// The nodes of a Function.
pub(super) struct Signature<'t> {
    pub(super) function: Node<'t>,
    /// The name or pattern of each parameter, and its Type if it is written.
    pub(super) takes: Vec<(Node<'t>, Option<Node<'t>>)>,
    pub(super) gives: Option<Node<'t>>,
    pub(super) body: Option<Node<'t>>,
}

/// Takes the Function apart.
pub(super) fn open<G: Grammar>(of: &Signature, source: &[u8]) -> Result<Inside, NotOpened> {
    if of.function.has_error() {
        return Err(NotOpened::NotUnderstood);
    }
    let body = of.body.ok_or(NotOpened::NoBody)?;
    let tokens = Tokens::of::<G>(of.function, source);
    let rule = steps::<G>(body, &tokens)?;
    let texts = Texts::of(&rule.regions, &tokens);
    let parts = Writer {
        tokens: &tokens,
        texts: &texts,
    }
    .parts(of, body, rule)
    .ok_or(NotOpened::NotUnderstood)?;
    let rows = of.function.start_position().row..=of.function.end_position().row;
    let lines = lines(*rows.start(), *rows.end()).ok_or(NotOpened::NotUnderstood)?;
    Inside::new(lines, parts).map_err(|error| {
        if !matches!(
            error,
            InsideError::TooManySteps | InsideError::TooDeep { .. }
        ) {
            // The error has no text from the File in it.
            log::warn!("a Function was taken apart wrongly: {error}");
        }
        error.into()
    })
}

/// Writes down what was found.
struct Writer<'a> {
    tokens: &'a Tokens<'a>,
    texts: &'a Texts,
}

impl Writer<'_> {
    /// None if there are more lines than can be counted, which no File has that is read.
    fn parts(&self, of: &Signature, body: Node, rule: Rule) -> Option<InsideParts> {
        let written = |node: Node| self.tokens.written(&node.byte_range());
        let left_out = rule.left_out.iter().map(|call| self.call(call));
        let left_out = left_out.collect::<Option<_>>()?;
        Some(InsideParts {
            takes: of
                .takes
                .iter()
                .map(|(name, written_type)| Input {
                    name: written(*name),
                    written_type: written_type.map(written),
                })
                .collect(),
            gives: of.gives.map(written),
            left_out,
            text: self.tokens.without_gaps(&body.byte_range()),
            steps: self.steps(rule)?,
        })
    }

    /// The steps as a tree. A step is written after all that come behind it, so those in it are
    /// there when it needs them, and nothing here calls itself.
    fn steps(&self, mut rule: Rule) -> Option<Vec<InnerStep>> {
        let order = in_order(&rule);
        let mut done: Vec<Option<InnerStep>> = rule.steps.iter().map(|_| None).collect();
        let lists = take(&mut rule.lists);
        let of = |list: usize, done: &mut Vec<Option<InnerStep>>| -> Vec<InnerStep> {
            let steps = lists[list].iter();
            steps.filter_map(|&step| done[step].take()).collect()
        };
        for (place, &at) in order.iter().enumerate().rev() {
            let found = &rule.steps[at];
            let region = self.texts.region(found.region);
            let ways = found.ways.iter().map(|way| Way {
                answer: self.name(&way.answer),
                leaves: way.leaves,
                steps: of(way.steps, &mut done),
            });
            let ways = ways.collect();
            let bound_to = found.bound_to.as_ref();
            let calls = found.calls.iter().map(|call| self.call(call));
            done[at] = Some(InnerStep {
                number: InnerNumber::new(u32::try_from(place + 1).ok()?)?,
                symbol: found.symbol,
                name: self.name(&found.name),
                bound_to: bound_to.map(|name| self.tokens.written(name)),
                text: region.text.clone(),
                lines: lines(region.rows.0, region.rows.1)?,
                may_leave: region.may_leave,
                calls: calls.collect::<Option<_>>()?,
                uses: BTreeSet::new(),
                ways,
                inside: of(found.inside, &mut done),
            });
        }
        Some(of(0, &mut done))
    }

    fn name(&self, name: &Name) -> CodeText {
        match name {
            Name::Written(bytes) => self.tokens.written(bytes),
            Name::Word(word) => CodeText::new(word),
            Name::Calls(calls) => match &calls[..] {
                [call] => self.call_name(&call.name),
                calls => {
                    let names = calls.iter().map(|call| self.call_name(&call.name));
                    let names: Vec<_> = names.collect();
                    let names: Vec<_> = names.iter().map(CodeText::as_str).collect();
                    CodeText::new(&names.join(" · "))
                }
            },
        }
    }

    fn call_name(&self, name: &CallName) -> CodeText {
        match name {
            CallName::Path(bytes) => self.tokens.path(bytes),
            CallName::Unnamed(bytes) if self.tokens.has_call_or_closure(bytes) => {
                CodeText::new("()")
            }
            CallName::Unnamed(bytes) => self.tokens.written(bytes),
        }
    }

    fn call(&self, call: &ChainCall) -> Option<Call> {
        let (row, column) = call.place;
        Some(Call {
            place: Place {
                line: line(row)?,
                column: Column::new(u32::try_from(column).ok()?),
            },
            name: self.call_name(&call.name),
            text: self.texts.of_call(call.chain, call.end, self.tokens),
        })
    }
}

/// The steps in the order of their numbers: a step, those inside it, those of its ways.
fn in_order(rule: &Rule) -> Vec<StepAt> {
    let mut order = vec![];
    let mut next: Vec<StepAt> = rule.lists[0].iter().rev().copied().collect();
    while let Some(at) = next.pop() {
        order.push(at);
        let step = &rule.steps[at];
        let lists = [step.inside].into_iter();
        let lists = lists.chain(step.ways.iter().map(|way| way.steps));
        let start = next.len();
        next.extend(lists.flat_map(|list| rule.lists[list].iter().copied()));
        next[start..].reverse();
    }
    order
}

fn line(row: usize) -> Option<LineNumber> {
    LineNumber::new(u32::try_from(row).ok()?.checked_add(1)?).ok()
}

fn lines(first: usize, last: usize) -> Option<LineRange> {
    LineRange::new(line(first)?.get(), line(last)?.get()).ok()
}
