//! Which steps have to do with a value that goes in, one floor at a time (D-180, D-184).

use std::num::NonZeroU32;
use std::ops::Range;

use super::{
    ComparedInside, ComparedStep, Each, Giver, ListedInput, ListedStep, StepInCommit, Symbol, Use,
};
use crate::model::Side;
use crate::walk::InnerPath;
use crate::world::Presence;

/// A step that belongs to the value that is followed, or has one inside that does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Followed {
    /// The way to it.
    pub id: InnerPath,
    /// Its number in the list.
    pub step: ListedStep,
    /// What it uses of the value, by where each comes from. Empty if only steps inside it use some.
    pub uses: Vec<Giver>,
    /// How many of the steps inside it use the value, on all levels.
    pub further_in: usize,
}

impl ComparedInside {
    /// The steps of one floor that have to do with this value in this Commit, in the order of its
    /// code. The floor is that of the Function, or of all steps right inside this one. Without a
    /// value it is every step there, with all that it uses. None at all if this Commit lacks the
    /// value or the floor.
    pub fn follow(
        &self,
        value: Option<ListedInput>,
        side: Side,
        floor: Option<&InnerPath>,
    ) -> Vec<Followed> {
        let on_floor: Vec<&ComparedStep> = match floor {
            None => self.steps.iter().collect(),
            Some(id) => {
                let outer = self.step_at(id);
                let inside = outer.map(|outer| {
                    let of_ways = outer.ways.iter().flat_map(|way| &way.steps);
                    outer.inside.iter().chain(of_ways)
                });
                inside.into_iter().flatten().collect()
            }
        };
        let following = Following::new(self, value, side);
        let numbers = (1..).filter_map(NonZeroU32::new);
        let of_side = numbers.zip(on_floor).filter_map(|(number, step)| {
            let at = following.places.at(step.number)?;
            let is_followed = following.using(at.own..at.end) > 0;
            is_followed.then(|| {
                let followed = Followed {
                    id: InnerPath::below(floor, number),
                    step: step.number,
                    uses: following.uses(at).collect(),
                    further_in: following.using(at.own + 1..at.end),
                };
                (at.own, followed)
            })
        });
        let mut stops: Vec<_> = of_side.collect();
        stops.sort_unstable_by_key(|(own, _)| *own);
        stops.into_iter().map(|(_, followed)| followed).collect()
    }
}

/// Where a step stands in the order of one Commit, in which those inside a step come right behind
/// it: first those of its closures, then those of its ways.
struct At<'a> {
    step: &'a StepInCommit,
    /// Its number there.
    own: usize,
    /// That of the first step behind it that is in none of its closures. For a loop it is the next
    /// one, since those of its body aren't told apart from them (D-180).
    closures_end: usize,
    /// That of the first step behind it that isn't inside it.
    end: usize,
    /// Its lines, those that only the other Commit has among them.
    lines: &'a [Use],
}

/// All steps of one Commit.
struct Places<'a> {
    /// By their number in the list. None for one that this Commit lacks.
    listed: Vec<Option<At<'a>>>,
    /// The lines of the steps that aren't here yet.
    lines: &'a [Use],
}

impl<'a> Places<'a> {
    fn new(list: &'a ComparedInside, side: Side) -> Self {
        let mut places = Self {
            // The first step has the number 1.
            listed: vec![None],
            lines: &list.uses,
        };
        places.add(&list.steps, side);
        places
    }

    /// Adds these and all in them, and says how many of them the Commit has. The list numbers them
    /// in the same order. It calls itself, and an [`Inside`](super::Inside) is never too deep for
    /// that.
    fn add(&mut self, steps: &'a [ComparedStep], side: Side) -> usize {
        let mut all = 0;
        for step in steps {
            let at = self.listed.len();
            self.listed.push(None);
            let of_other = self.lines.iter().position(|line| line.user != step.number);
            let (lines, others) = self.lines.split_at(of_other.unwrap_or(self.lines.len()));
            self.lines = others;
            let in_closures = self.add(&step.inside, side);
            let ways = step.ways.iter();
            let on_ways: usize = ways.map(|way| self.add(&way.steps, side)).sum();
            let Some(of_side) = step.step.sides().on(side) else {
                continue;
            };
            let own = of_side.number.get() as usize;
            let end = own + 1 + in_closures + on_ways;
            self.listed[at] = Some(At {
                step: of_side,
                own,
                closures_end: match step.symbol {
                    Symbol::Hexagon(Each::Loop) => own + 1,
                    _ => own + 1 + in_closures,
                },
                end,
                lines,
            });
            all += end - own;
        }
        all
    }

    fn at(&self, step: ListedStep) -> Option<&At<'a>> {
        self.listed.get(step.get() as usize)?.as_ref()
    }
}

/// One pass through all steps of a Commit in its own order. A step uses only what stands above it
/// there, so all that is asked of the others is known by then.
struct Following<'a> {
    places: Places<'a>,
    value: Option<ListedInput>,
    of_other: Presence,
    /// By its own number: how many steps before it use the value.
    using_before: Vec<usize>,
    /// By its own number: whether it uses the value by something that not only its closures name.
    uses_itself: Vec<bool>,
}

impl<'a> Following<'a> {
    fn new(list: &'a ComparedInside, value: Option<ListedInput>, side: Side) -> Self {
        let mut following = Self {
            places: Places::new(list, side),
            value,
            of_other: match side {
                Side::Base => Presence::OnlyHead,
                Side::Head => Presence::OnlyBase,
            },
            // No step has the number 0.
            using_before: vec![0, 0],
            uses_itself: vec![false],
        };
        let listed = following.places.listed.iter().enumerate();
        let own = listed.filter_map(|(number, at)| Some((at.as_ref()?.own, number)));
        let mut in_order: Vec<_> = own.collect();
        in_order.sort_unstable();
        for (_, number) in in_order {
            if let Some(at) = &following.places.listed[number] {
                let (mut is_using, mut itself) = (false, false);
                for giver in following.uses(at) {
                    is_using = true;
                    itself |= at.step.only_in_closures.binary_search(&giver).is_err();
                }
                let before = following.using_before[at.own];
                following.using_before.push(before + usize::from(is_using));
                following.uses_itself.push(itself);
            }
        }
        following
    }

    /// What this step uses of the value, or all that it uses if none is followed.
    fn uses(&self, at: &At<'a>) -> impl Iterator<Item = Giver> {
        let lines = at.lines.iter();
        let lines = lines.filter(|line| line.presence != self.of_other);
        let givers = lines.map(|line| line.giver);
        givers.filter(|giver| self.is_handed_on(*giver, at.own))
    }

    /// Whether what this gives to the step with this number belongs to the value.
    fn is_handed_on(&self, giver: Giver, user: usize) -> bool {
        let Some(value) = self.value else {
            return true;
        };
        let step = match giver {
            Giver::Input(input) => return input == value,
            Giver::Step(step) => step,
        };
        self.places.at(step).is_some_and(|giver| match user {
            _ if user >= giver.end => self.using(giver.own..giver.end) > 0,
            _ if user < giver.closures_end => self.uses_itself[giver.own],
            _ => self.using(giver.own..giver.own + 1) > 0,
        })
    }

    /// How many of the steps with these numbers use the value. Without one, how many there are.
    fn using(&self, numbers: Range<usize>) -> usize {
        match self.value {
            None => numbers.len(),
            Some(_) => self.using_before[numbers.end] - self.using_before[numbers.start],
        }
    }
}
