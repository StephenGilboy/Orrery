//! What a Function's own floor says of the changes that are further in, and of what is used there
//! (D-174). All of it is worked out when it is asked for.

use std::collections::BTreeSet;

use super::lines::merged;
use super::{BandKind, End, Line, PlacedInside, PlacedStep, StepFloor};
use crate::inside::{Change, ComparedInside, Giver, ListedStep, Use};
use crate::world::Presence;

/// `list` is always the one that these places were made from.
impl PlacedInside {
    /// The steps on the Function's own floor that both Commits have and in which something came,
    /// went or changed: a step or a way, what the last band of a diamond stands for, or a line to
    /// a step in there.
    pub fn changed_within(&self, list: &ComparedInside) -> BTreeSet<ListedStep> {
        let users = self.users_of_changed(list);
        let users: BTreeSet<_> = users
            .filter(|(used, on)| used.user != on.number)
            .map(|(_, on)| on.number)
            .collect();
        let steps = self.steps.iter().filter(|step| is_in_both(step.change));
        let changed = steps.filter(|step| {
            step.changed_inside || has_changed_band(step) || users.contains(&step.number)
        });
        changed.map(|step| step.number).collect()
    }

    /// The steps on the Function's own floor that are the same in both Commits and use something
    /// that only one Commit has them use.
    pub fn changed_in_use(&self, list: &ComparedInside) -> BTreeSet<ListedStep> {
        let users = self.users_of_changed(list);
        let same = users.filter(|(used, on)| used.user == on.number && on.change == Change::Same);
        same.map(|(_, on)| on.number).collect()
    }

    /// The lines between what stands on the Function's own floor, by their end and then by their
    /// start. An end is what holds the step that the value comes from or goes to. One that stays
    /// in the same step isn't there. Several between the same two are one, in both Commits if they
    /// were in different ones.
    pub fn lines_on_floor(&self) -> Vec<Line> {
        let on_floor = |end| {
            Some(match end {
                End::Input(_) => end,
                End::Step(step) | End::More(step) => End::Step(self.holding(step)?.number),
            })
        };
        let lines = self.lines.iter().filter_map(|line| {
            Some(Line {
                from: on_floor(line.from)?,
                to: on_floor(line.to)?,
                presence: line.presence,
            })
        });
        merged(lines)
    }

    /// The lines from what goes in and has no place, since too much does, to the steps on the
    /// Function's own floor that use it or hold what does. They are put together as those of
    /// [`Self::lines_on_floor`] are.
    pub fn lines_from_hidden_inputs(&self, list: &ComparedInside) -> Vec<Line> {
        let lines = list.uses.iter().filter_map(|used| {
            let Giver::Input(input) = used.giver else {
                return None;
            };
            let is_hidden = input.get() as usize > self.takes.len();
            Some(Line {
                from: is_hidden.then_some(End::Input(input))?,
                to: End::Step(self.holding(used.user)?.number),
                presence: used.presence,
            })
        });
        merged(lines)
    }

    /// Whether something that goes in came, went or changed and has no place, since too much goes
    /// in.
    pub fn hides_a_changed_input(&self, list: &ComparedInside) -> bool {
        let hidden = list.takes.iter().skip(self.takes.len());
        hidden.into_iter().any(|it| it.change() != Change::Same)
    }

    /// Each line that only one Commit has, with the step on the Function's own floor that is or
    /// holds what uses something there.
    fn users_of_changed<'a>(
        &'a self,
        list: &'a ComparedInside,
    ) -> impl Iterator<Item = (&'a Use, &'a PlacedStep)> {
        let changed = list.uses.iter();
        let changed = changed.filter(|used| used.presence != Presence::InBoth);
        changed.filter_map(|used| Some((used, self.holding(used.user)?)))
    }

    /// The step on the Function's own floor that is this one or holds it. All that is in a step is
    /// numbered behind it and before the next.
    fn holding(&self, step: ListedStep) -> Option<&PlacedStep> {
        let behind = self.steps.partition_point(|it| it.number <= step);
        self.steps.get(behind.checked_sub(1)?)
    }
}

fn is_in_both(change: Change) -> bool {
    matches!(change, Change::Same | Change::Changed)
}

/// Whether the last band of this diamond, or of one in this step, says that something changed. It
/// calls itself, and an [`Inside`](crate::inside::Inside) is never too deep for that.
fn has_changed_band(step: &PlacedStep) -> bool {
    match &step.floor {
        None => false,
        Some(StepFloor::Steps(steps)) => steps.iter().any(has_changed_band),
        Some(StepFloor::Bands(bands)) => bands.iter().any(|band| {
            matches!(band.kind, BandKind::More { changed: true, .. })
                || band.steps.iter().any(has_changed_band)
        }),
    }
}
