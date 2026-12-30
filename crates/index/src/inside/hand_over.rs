//! From what was found to an [`Inside`].

use std::collections::BTreeSet;
use std::mem::take;
use std::ops::Range;

use core_rules::inside::{
    Call, Called, CodeText, Column, InnerNumber, InnerStep, Input, Inside, InsideError,
    InsideParts, NotOpened, Place, Source, Symbol, Way,
};
use core_rules::model::{LineNumber, LineRange};
use tree_sitter::Node;

use super::called::By;
use super::chain::{CallName, ChainCall};
use super::flow::Finder;
use super::grammar::Grammar;
use super::steps::{Name, Rule, StepAt, steps};
use super::texts::Texts;
use super::tokens::Tokens;

/// Names of one value that are longer than this many bytes together aren't joined. That takes a text
/// of its own, and names can hold each other.
const LONGEST_NAMES: usize = 1_000;

/// The nodes of a Function.
pub(super) struct Signature<'t> {
    pub(super) function: Node<'t>,
    /// The name or pattern of each parameter, and its Type if it is written.
    pub(super) takes: Vec<(Node<'t>, Option<Node<'t>>)>,
    /// What a parameter is if it isn't given.
    pub(super) defaults: Vec<Node<'t>>,
    /// What doesn't run with the body. The calls in it are listed.
    pub(super) apart: Vec<Node<'t>>,
    /// The patterns with the names that are known ahead in the body.
    pub(super) names: Vec<Node<'t>>,
    pub(super) gives: Option<Node<'t>>,
    pub(super) body: Option<Node<'t>>,
}

/// Takes the Function apart. `called` says where the code of a call is.
pub(super) fn open<G: Grammar>(
    grammar: &G,
    called: &dyn Fn(&By) -> Called,
    of: &Signature,
    tokens: &Tokens,
) -> Result<Inside, NotOpened> {
    if of.function.has_error() {
        return Err(NotOpened::NotUnderstood);
    }
    let body = of.body.ok_or(NotOpened::NoBody)?;
    let rule = steps(grammar, body, of, tokens)?;
    let order = in_order(&rule);
    let uses = uses(&rule, &order)?;
    let texts = Texts::of(&rule.regions, tokens);
    let parts = Writer {
        tokens,
        texts: &texts,
    }
    .parts(of, body, rule, &order, uses, called)
    .ok_or(NotOpened::NotUnderstood)?;
    let (first, last) = tokens.rows();
    let lines = lines(first, last).ok_or(NotOpened::NotUnderstood)?;
    Inside::new(lines, parts).map_err(|error| {
        if !matches!(
            error,
            InsideError::TooManySteps | InsideError::TooDeep { .. } | InsideError::TooMuchUsed
        ) {
            // The error has no text from the File in it.
            log::warn!("a Function was taken apart wrongly: {error}");
        }
        error.into()
    })
}

/// What a step uses, and what of it only the closures given to it name.
#[derive(Default)]
struct Uses {
    all: BTreeSet<Source>,
    only_in_closures: BTreeSet<Source>,
}

/// Writes down what was found.
struct Writer<'a> {
    tokens: &'a Tokens<'a>,
    texts: &'a Texts,
}

impl Writer<'_> {
    /// None if there are more lines than can be counted, which no File has that is read.
    fn parts<G>(
        &self,
        of: &Signature,
        body: Node,
        rule: Rule<G>,
        order: &[StepAt],
        uses: Vec<Uses>,
        called: &dyn Fn(&By) -> Called,
    ) -> Option<InsideParts> {
        let written = |node: Node| self.tokens.written(&node.byte_range());
        let left_out = rule.left_out.iter().map(|call| self.call(call, called));
        let left_out = left_out.collect::<Option<_>>()?;
        Some(InsideParts {
            takes: of
                .takes
                .iter()
                .map(|(name, written_type)| Input {
                    name: self.tokens.name(&name.byte_range()),
                    written_type: written_type.map(written),
                })
                .collect(),
            gives: of.gives.map(written),
            left_out,
            text: self.tokens.without_gaps(of.defaults.iter().chain([&body])),
            steps: self.steps(rule, order, uses, called)?,
        })
    }

    /// The steps as a tree. A step is written after all that come behind it, so those in it are
    /// there when it needs them, and nothing here calls itself. `uses` is in the order of their
    /// numbers.
    fn steps<G>(
        &self,
        mut rule: Rule<G>,
        order: &[StepAt],
        mut uses: Vec<Uses>,
        called: &dyn Fn(&By) -> Called,
    ) -> Option<Vec<InnerStep>> {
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
            let calls = found.calls.iter().map(|call| self.call(call, called));
            let calls: Vec<Call> = calls.collect::<Option<_>>()?;
            let Uses {
                all,
                only_in_closures,
            } = uses.pop().unwrap_or_default();
            done[at] = Some(InnerStep {
                number: InnerNumber::new(u32::try_from(place + 1).ok()?)?,
                symbol: found.symbol,
                name: self.name(&found.name),
                bound_to: self.bound_to(&found.bound_to),
                text: region.text.clone(),
                lines: lines(region.rows.0, region.rows.1)?,
                may_leave: region.may_leave,
                called: match (found.symbol, &found.name, &calls[..]) {
                    (Symbol::Cube, _, []) => None,
                    (Symbol::Cube, Name::Calls(_), [call]) => Some(call.called.clone()),
                    (Symbol::Cube, ..) => Some(Called::NotKnown),
                    _ => None,
                },
                calls,
                uses: all,
                only_in_closures,
                ways,
                inside: of(found.inside, &mut done),
            });
        }
        Some(of(0, &mut done))
    }

    /// The names that a value gets, as in `a = b = f()`: the last one that it gets comes first. If
    /// they are too long to be copied, it is that one alone.
    fn bound_to(&self, names: &[Range<usize>]) -> Option<CodeText> {
        let bytes: usize = names.iter().map(ExactSizeIterator::len).sum();
        match names {
            [] => None,
            [.., name] if names.len() == 1 || bytes > LONGEST_NAMES => {
                Some(self.tokens.written(name))
            }
            names => {
                let names = names.iter().rev().map(|name| self.tokens.written(name));
                let names: Vec<_> = names.collect();
                let names: Vec<_> = names.iter().map(CodeText::as_str).collect();
                Some(CodeText::new(&names.join(" = ")))
            }
        }
    }

    fn name(&self, name: &Name) -> CodeText {
        match name {
            Name::Written(bytes) => self.tokens.written(bytes),
            Name::Word(word) => CodeText::new(word),
            Name::Before(word, bytes) => {
                CodeText::new(&format!("{word} {}", self.tokens.written(bytes).as_str()))
            }
            Name::List(names) => {
                // These are words or parts of the File, never lists.
                let names: Vec<_> = names.iter().map(|name| self.name(name)).collect();
                let names: Vec<_> = names.iter().map(CodeText::as_str).collect();
                CodeText::new(&names.join(", "))
            }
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
            CallName::Unnamed(bytes) => self.tokens.name(bytes),
        }
    }

    fn call(&self, call: &ChainCall, called: &dyn Fn(&By) -> Called) -> Option<Call> {
        let (row, column) = call.place;
        Some(Call {
            place: Place {
                line: line(row)?,
                column: Column::new(u32::try_from(column).ok()?),
            },
            name: self.call_name(&call.name),
            text: self.texts.of_call(call.chain, call.end, self.tokens),
            called: called(&call.by),
        })
    }
}

/// The steps in the order of their numbers: a step, those inside it, those of its ways.
fn in_order<G>(rule: &Rule<G>) -> Vec<StepAt> {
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

/// What each step uses, in this order, which is that of their numbers.
fn uses<G>(rule: &Rule<G>, order: &[StepAt]) -> Result<Vec<Uses>, NotOpened> {
    let number = |place: usize| {
        let number = u32::try_from(place + 1).ok().and_then(InnerNumber::new);
        number.ok_or(NotOpened::TooManySteps)
    };
    // Each step with the last one in it. From the end, so that this is known of those in it.
    let mut last: Vec<usize> = vec![0; rule.steps.len()];
    for (place, &at) in order.iter().enumerate().rev() {
        let step = &rule.steps[at];
        let lists = step.ways.iter().map(|way| way.steps).chain([step.inside]);
        let ends = lists.filter_map(|list| rule.lists[list].last().map(|&step| last[step]));
        last[at] = ends.max().unwrap_or(place);
    }
    let first = number(0)?;
    let mut numbers = vec![first..=first; rule.steps.len()];
    for (place, &at) in order.iter().enumerate() {
        numbers[at] = number(place)?..=number(last[at])?;
    }
    let mut finder = Finder::new(&rule.flows, &numbers, rule.names.moves);
    let of = |&at: &StepAt| {
        let step = &rule.steps[at];
        let read_for = rule.flows.around(step.later);
        let all = finder.sources(at, step.uses, read_for)?;
        let only_in_closures = match rule.lists[step.inside].is_empty() {
            true => BTreeSet::new(),
            false => finder.only_in_closures(&all, at, step.uses, read_for)?,
        };
        Ok(Uses {
            all,
            only_in_closures,
        })
    };
    order.iter().map(of).collect()
}

fn line(row: usize) -> Option<LineNumber> {
    LineNumber::new(u32::try_from(row).ok()?.checked_add(1)?).ok()
}

fn lines(first: usize, last: usize) -> Option<LineRange> {
    LineRange::new(line(first)?.get(), line(last)?.get()).ok()
}
