use std::collections::{BTreeMap, BTreeSet};
use std::mem;

use super::matching::{by_key, merge};
use super::{Compared, ComparedStep, Sides};
use crate::inside::{InnerNumber, InnerStep, Input, InputNumber, ListedInput, ListedStep, Source};
use crate::world::Presence;

/// What gives a step a value, by its place in the list of two Commits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Giver {
    /// It goes into the Function.
    Input(ListedInput),
    /// A step gave it, or is the one that the user is inside of.
    Step(ListedStep),
}

/// One line of what is used: this gives that step a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Use {
    /// The step that uses it.
    pub user: ListedStep,
    /// Where it comes from.
    pub giver: Giver,
    /// Which Commit has this line.
    pub presence: Presence,
}

/// Gives the numbers in the list, and keeps which ones each Commit's own numbers became.
pub(super) struct Listed {
    /// Whether what goes in came in another order.
    pub(super) inputs_moved: bool,
    next: ListedStep,
    base: InCommit,
    head: InCommit,
}

#[derive(Default)]
struct InCommit {
    became: BTreeMap<Source, Giver>,
    uses: Vec<(ListedStep, BTreeSet<Source>)>,
    /// What only the closures of a step name, by its own number.
    only_in_closures: BTreeMap<InnerNumber, BTreeSet<Source>>,
}

impl Listed {
    pub(super) fn new() -> Self {
        Self {
            inputs_moved: false,
            next: ListedStep::FIRST,
            base: InCommit::default(),
            head: InCommit::default(),
        }
    }

    /// Merges what goes in and gives each its number.
    pub(super) fn inputs(&mut self, base: Vec<Input>, head: Vec<Input>) -> Vec<Compared<Input>> {
        let name = |input: &Input| input.name.clone();
        let pairs = by_key(base.iter().map(name), head.iter().map(name));
        self.inputs_moved = !pairs.is_sorted();
        let numbers = || (1..).filter_map(InputNumber::new);
        let base = numbers().zip(base).collect();
        let head = numbers().zip(head).collect();
        let numbers = (1..).filter_map(ListedInput::new);
        let takes = numbers
            .zip(merge(base, head, &pairs))
            .map(|(number, sides)| {
                let own = |(own, _): &(InputNumber, Input)| Source::Input(*own);
                self.became(
                    Giver::Input(number),
                    sides.base().map(own),
                    sides.head().map(own),
                );
                Compared::new(sides.map(|(_, input)| input), Input::eq)
            });
        takes.collect()
    }

    /// The next number, for this step. Takes from it what it uses.
    pub(super) fn step(&mut self, step: &mut Sides<InnerStep>) -> ListedStep {
        let number = self.next;
        self.next = number.next();
        let own = |step: &InnerStep| Source::Step(step.number);
        self.became(
            Giver::Step(number),
            step.base().map(own),
            step.head().map(own),
        );
        let (base, head) = step.take(|step| mem::take(&mut step.uses));
        self.base.uses.push((number, base));
        self.head.uses.push((number, head));
        let (base, head) = step.take(|step| {
            let only = mem::take(&mut step.only_in_closures);
            BTreeMap::from([(step.number, only)])
        });
        self.base.only_in_closures.extend(base);
        self.head.only_in_closures.extend(head);
        number
    }

    /// Says in each step what only its closures name. That needs the numbers of all steps, since a
    /// way can stand above one here that is above it in its Commit. It calls itself, as the list
    /// was made.
    pub(super) fn complete(&mut self, steps: &mut [ComparedStep]) {
        for step in steps {
            let [base, head] = step.step.sides_mut();
            for (own, commit) in [(base, &mut self.base), (head, &mut self.head)] {
                if let Some(own) = own {
                    own.only_in_closures = commit.only_in_closures(own.number);
                }
            }
            self.complete(&mut step.inside);
            for way in &mut step.ways {
                self.complete(&mut way.steps);
            }
        }
    }

    fn became(&mut self, giver: Giver, base: Option<Source>, head: Option<Source>) {
        self.base.became.extend(base.map(|own| (own, giver)));
        self.head.became.extend(head.map(|own| (own, giver)));
    }

    /// The lines of both, by the step that uses something, then by what gives it.
    pub(super) fn uses(&self) -> Vec<Use> {
        let mut lines = BTreeMap::new();
        for line in self.base.lines() {
            lines.insert(line, Presence::OnlyBase);
        }
        for line in self.head.lines() {
            let presence = lines.entry(line).or_insert(Presence::OnlyHead);
            if *presence == Presence::OnlyBase {
                *presence = Presence::InBoth;
            }
        }
        let lines = lines.into_iter();
        let lines = lines.map(|((user, giver), presence)| Use {
            user,
            giver,
            presence,
        });
        lines.collect()
    }
}

impl InCommit {
    fn only_in_closures(&mut self, step: InnerNumber) -> Vec<Giver> {
        let sources = self.only_in_closures.remove(&step).unwrap_or_default();
        let givers = sources
            .iter()
            .filter_map(|source| self.became.get(source).copied());
        let mut givers: Vec<_> = givers.collect();
        givers.sort_unstable();
        givers.shrink_to_fit();
        givers
    }

    fn lines(&self) -> impl Iterator<Item = (ListedStep, Giver)> {
        self.uses.iter().flat_map(|(user, sources)| {
            // Each source is above its user in an inside that was checked, so it has a number.
            let givers = sources.iter().filter_map(|source| self.became.get(source));
            givers.map(|giver| (*user, *giver))
        })
    }
}
