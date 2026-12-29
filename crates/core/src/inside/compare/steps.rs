use std::mem;

use super::matching::{Pair, by_key, in_order, merge};
use super::uses::Listed;
use super::{Change, Compared, Giver, Sides};
use crate::inside::{
    Call, Called, CodeText, Each, InnerNumber, InnerStep, Leaves, ListedStep, Symbol, Way,
};
use crate::model::{LineRange, Side};

/// A step in the list of two Commits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComparedStep {
    /// Its number in the list: a step comes before those inside it, and those before the ones of
    /// its ways.
    pub number: ListedStep,
    /// What it does to the data, the same in both Commits.
    pub symbol: Symbol,
    /// The step in each of the two, and what became of it, whatever became of those inside it.
    pub step: Compared<StepInCommit>,
    /// Whether both Commits have it and a step inside it or in one of its ways, however deep, or
    /// one of those ways, came, went or changed.
    pub changed_inside: bool,
    /// The steps of the closures given to it, or of a diamond's condition or value.
    pub inside: Vec<ComparedStep>,
    /// The ways of a diamond. Any other step has none.
    pub ways: Vec<ComparedWay>,
}

/// What one Commit has of a step, without its symbol, the steps inside it and what it uses, which
/// are in the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepInCommit {
    /// Its number in that Commit's [`Inside`](crate::inside::Inside).
    pub number: InnerNumber,
    /// What it is called.
    pub name: CodeText,
    /// The name or pattern that its value is bound to, if any.
    pub bound_to: Option<CodeText>,
    /// Its own text.
    pub text: CodeText,
    /// The lines of its own text, in that Commit's File.
    pub lines: LineRange,
    /// What a `?` in it may leave.
    pub may_leave: Option<Leaves>,
    /// The calls that belong to it, in the order in which they run.
    pub calls: Vec<Call>,
    /// Where the code is that it calls, if it is a cube that calls something. The steps can be the
    /// same though this isn't.
    pub called: Option<Called>,
    /// What it uses that only the closures given to it name, sorted (D-180). Empty if there is no
    /// step in them. The steps can be the same though this isn't.
    pub only_in_closures: Vec<Giver>,
}

/// Where in a step the call of the Function can end (D-184).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CanEnd {
    /// It has a `?` that leaves the call, or one of its ways ends the call.
    Here,
    /// Only a step further in is such a one.
    Inside,
}

/// One way of a diamond in the list of two Commits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComparedWay {
    /// The answer that leads here, the same in both.
    pub answer: CodeText,
    /// What it leaves, if it ends by leaving, in each Commit that has it. It has changed if that
    /// isn't the same in both.
    pub leaves: Compared<Option<Leaves>>,
    /// Its steps.
    pub steps: Vec<ComparedStep>,
}

impl ComparedStep {
    /// Whether the call can end in it, in this Commit. It calls itself, and an
    /// [`Inside`](crate::inside::Inside) is never too deep for that.
    pub fn can_end(&self, side: Side) -> Option<CanEnd> {
        let own = self.step.sides().on(side)?;
        let is_end = |leaves: Option<Leaves>| leaves == Some(Leaves::Call);
        let mut of_ways = self
            .ways
            .iter()
            .filter_map(|way| way.leaves.sides().on(side));
        if is_end(own.may_leave) || of_ways.any(|leaves| is_end(*leaves)) {
            return Some(CanEnd::Here);
        }
        let of_ways = self.ways.iter().any(|way| way.can_end_inside(side));
        (of_ways || any_can_end(&self.inside, side)).then_some(CanEnd::Inside)
    }

    /// Whether it, or something inside it, came, went or changed.
    pub(super) fn differs(&self) -> bool {
        self.step.change() != Change::Same || self.changed_inside
    }
}

fn any_can_end(steps: &[ComparedStep], side: Side) -> bool {
    steps.iter().any(|step| step.can_end(side).is_some())
}

impl ComparedWay {
    /// Whether the call can end in one of its steps, in this Commit, and not only where the way
    /// itself ends.
    pub fn can_end_inside(&self, side: Side) -> bool {
        any_can_end(&self.steps, side)
    }

    /// Whether it, or a step in it, came, went or changed.
    pub(in crate::inside) fn differs(&self) -> bool {
        self.leaves.change() != Change::Same || self.steps.iter().any(ComparedStep::differs)
    }
}

/// The list of one level, with all that is inside. It calls itself, and an
/// [`Inside`](crate::inside::Inside) is never too deep for that. `listed` gives the numbers
/// and keeps what each step uses.
pub(super) fn compare(
    base: Vec<InnerStep>,
    head: Vec<InnerStep>,
    listed: &mut Listed,
) -> Vec<ComparedStep> {
    let pairs = matched(&base, &head);
    let steps = merge(base, head, &pairs).into_iter();
    steps.map(|sides| compare_step(sides, listed)).collect()
}

fn compare_step(mut sides: Sides<InnerStep>, listed: &mut Listed) -> ComparedStep {
    let symbol = sides.either().symbol;
    let number = listed.step(&mut sides);
    let (base, head) = sides.take(|step| mem::take(&mut step.inside));
    let inside = compare(base, head, listed);
    let (base, head) = sides.take(|step| mem::take(&mut step.ways));
    let ways = compare_ways(base, head, listed);

    let in_both = matches!(sides, Sides::Both { .. });
    let any_inside =
        inside.iter().any(ComparedStep::differs) || ways.iter().any(ComparedWay::differs);
    let step = Compared::new(sides, |base, head| key(base) == key(head));
    ComparedStep {
        number,
        symbol,
        step: step.map(StepInCommit::of),
        changed_inside: in_both && any_inside,
        inside,
        ways,
    }
}

/// Matches the ways by their answers, wherever they stand (D-160).
fn compare_ways(base: Vec<Way>, head: Vec<Way>, listed: &mut Listed) -> Vec<ComparedWay> {
    let answer = |way: &Way| way.answer.clone();
    let pairs = by_key(base.iter().map(answer), head.iter().map(answer));
    let ways = merge(base, head, &pairs).into_iter();
    let ways = ways.map(|mut sides| {
        let (base, head) = sides.take(|way| mem::take(&mut way.steps));
        ComparedWay {
            answer: sides.either().answer.clone(),
            steps: compare(base, head, listed),
            leaves: Compared::new(sides.map(|way| way.leaves), Option::eq),
        }
    });
    ways.collect()
}

impl StepInCommit {
    fn of(step: InnerStep) -> Self {
        Self {
            number: step.number,
            name: step.name,
            bound_to: step.bound_to,
            text: step.text,
            lines: step.lines,
            may_leave: step.may_leave,
            calls: step.calls,
            called: step.called,
            only_in_closures: vec![],
        }
    }
}

/// The steps of one level that are matched (D-121): first those that are the same, then between
/// two of these those with one symbol and name, and then a diamond or a loop that is the only one
/// left between two that are matched, on both sides.
fn matched(base: &[InnerStep], head: &[InnerStep]) -> Vec<Pair> {
    let rules: [Rule; 3] = [
        |base, head| in_order(&keys(base, key), &keys(head, key)),
        |base, head| in_order(&keys(base, name), &keys(head, name)),
        |base, head| in_order(&alone(base), &alone(head)),
    ];
    rules.into_iter().fold(vec![], |pairs, rule| {
        let ends = pairs.into_iter().map(Some).chain([None]);
        let mut from = (0, 0);
        let filled = ends.flat_map(|pair| {
            let to = pair.unwrap_or((base.len(), head.len()));
            let between = rule(
                base.get(from.0..to.0).unwrap_or_default(),
                head.get(from.1..to.1).unwrap_or_default(),
            );
            let (first, second) = from;
            from = (to.0 + 1, to.1 + 1);
            let between = between
                .into_iter()
                .map(move |(a, b)| (first + a, second + b));
            between.chain(pair)
        });
        filled.collect()
    })
}

/// Matches steps that stand between two that are matched already.
type Rule = fn(&[InnerStep], &[InnerStep]) -> Vec<Pair>;

fn keys<'a, K>(steps: &'a [InnerStep], key: impl Fn(&'a InnerStep) -> K) -> Vec<Option<K>> {
    steps.iter().map(key).map(Some).collect()
}

/// What two steps have in common that are the same.
fn key(step: &InnerStep) -> impl Ord {
    (
        step.symbol,
        loop_word(step),
        step.text.as_str(),
        step.bound_to.as_ref().map(CodeText::as_str),
        step.may_leave,
    )
}

/// The word that a loop starts with. Its own text is only its header, and `do` and `while` can
/// have the same one (D-160).
fn loop_word(step: &InnerStep) -> Option<&str> {
    let is_loop = step.symbol == Symbol::Hexagon(Each::Loop);
    let name = step.name.as_str();
    is_loop.then(|| {
        name.split(|letter: char| !letter.is_ascii_alphabetic())
            .next()
    })?
}

fn name(step: &InnerStep) -> impl Ord {
    (step.symbol, step.name.as_str())
}

/// The symbol of each diamond and each loop that is the only one here.
fn alone(steps: &[InnerStep]) -> Vec<Option<Symbol>> {
    let is_only = |symbol| steps.iter().filter(|step| step.symbol == symbol).count() == 1;
    let only =
        [Symbol::Diamond, Symbol::Hexagon(Each::Loop)].map(|symbol| (symbol, is_only(symbol)));
    let symbols = steps.iter().map(|step| step.symbol);
    symbols
        .map(|symbol| only.contains(&(symbol, true)).then_some(symbol))
        .collect()
}
