//! What the floors inside a Function say of the changes that are further in, and of what is used
//! there (D-174, D-177). All of it is worked out when it is asked for.

use std::collections::{BTreeMap, BTreeSet};

use super::lines::{Hidden, merged};
use super::{BandKind, End, Line, PlacedInside, PlacedStep, StepFloor};
use crate::inside::{Change, ComparedInside, Giver, ListedStep, Use};
use crate::world::Presence;

/// `list` is always the one that these places were made from.
impl PlacedInside {
    /// The steps with a place that both Commits have and in which something came, went or changed: a
    /// step or a way, what the last band of a diamond stands for, or a line to a step in there.
    pub fn changed_within(&self, list: &ComparedInside) -> BTreeSet<ListedStep> {
        let mut changed = BTreeSet::new();
        let hidden = Hidden::of(list);
        // The last band of a diamond says itself that a line to what it stands for changed.
        let has_place = |used: &&Use| matches!(hidden.line(used).to, End::Step(_));
        let users = changed_uses(list).filter(has_place).flat_map(|used| {
            let around = self.holding(used.user).into_iter();
            around.filter(|on| on.number != used.user)
        });
        changed.extend(users.filter(|on| is_in_both(on.change)).map(|on| on.number));
        for step in &self.steps {
            add_changed(step, &mut changed);
        }
        changed
    }

    /// The steps with a place that are the same in both Commits and use something that only one
    /// Commit has them use.
    pub fn changed_in_use(&self, list: &ComparedInside) -> BTreeSet<ListedStep> {
        let users = changed_uses(list).filter_map(|used| {
            let user = self.holding(used.user).pop()?;
            (user.number == used.user && user.change == Change::Same).then_some(used.user)
        });
        users.collect()
    }

    /// The lines between what stands on one floor, for the Function's own and for each step in which
    /// there are some, by their end and then by their start. An end is what holds the step that the
    /// value comes from or goes to, or the last band of a diamond on the floor of that. A line stands
    /// on the innermost floor that both its ends are on. One that leads from a step to one inside it
    /// isn't there. Several between the same two are one, in both Commits if they were in different
    /// ones.
    pub fn lines_by_floor(&self) -> BTreeMap<Option<ListedStep>, Vec<Line>> {
        let mut floors: BTreeMap<_, Vec<_>> = BTreeMap::new();
        for line in &self.lines {
            let [from, to] = [line.from, line.to].map(|end| self.way_to(end));
            let mut both = from.iter().zip(&to);
            let Some(at) = both.position(|(from, to)| from != to) else {
                continue;
            };
            let floor = at
                .checked_sub(1)
                .and_then(|around| match from.get(around)? {
                    End::Step(step) => Some(*step),
                    End::Input(_) | End::More(_) => None,
                });
            if let (Some(from), Some(to)) = (from.get(at), to.get(at)) {
                floors.entry(floor).or_default().push(Line {
                    from: *from,
                    to: *to,
                    presence: line.presence,
                });
            }
        }
        let merge = |(floor, lines): (_, Vec<Line>)| (floor, merged(lines.into_iter()));
        floors.into_iter().map(merge).collect()
    }

    /// The lines from what goes in and has no place, since too much does, to the steps on the
    /// Function's own floor that use it or hold what does. They are put together as those of
    /// [`Self::lines_by_floor`] are.
    pub fn lines_from_hidden_inputs(&self, list: &ComparedInside) -> Vec<Line> {
        let lines = list.uses.iter().filter_map(|used| {
            let Giver::Input(input) = used.giver else {
                return None;
            };
            let is_hidden = input.get() as usize > self.takes.len();
            Some(Line {
                from: is_hidden.then_some(End::Input(input))?,
                to: End::Step(self.holding(used.user).first()?.number),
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

    /// What an end of a line is on each floor, from the Function's own to the one it stands on.
    fn way_to(&self, end: End) -> Vec<End> {
        let steps = |step| {
            let holding = self.holding(step).into_iter();
            holding.map(|on| End::Step(on.number))
        };
        match end {
            End::Input(_) => vec![end],
            End::Step(step) => steps(step).collect(),
            End::More(diamond) => steps(diamond).chain([end]).collect(),
        }
    }

    /// This step, which has a place, and those that hold it, from the Function's own floor on. All
    /// that is in a step is numbered behind it and before the next.
    fn holding(&self, step: ListedStep) -> Vec<&PlacedStep> {
        let mut holding = vec![];
        let mut on = self.steps.as_slice();
        while let Some(it) = last_until(on, step) {
            holding.push(it);
            on = match &it.floor {
                _ if it.number == step => break,
                None => break,
                Some(StepFloor::Steps(steps)) => steps,
                Some(StepFloor::Bands(bands)) => {
                    let begins =
                        |steps: &[PlacedStep]| steps.first().is_some_and(|it| it.number <= step);
                    let band = bands.iter().rfind(|band| begins(&band.steps));
                    band.map(|band| band.steps.as_slice()).unwrap_or_default()
                }
            };
        }
        holding
    }
}

/// The last of these that isn't behind this one in the list.
fn last_until(steps: &[PlacedStep], step: ListedStep) -> Option<&PlacedStep> {
    let behind = steps.partition_point(|it| it.number <= step);
    steps.get(behind.checked_sub(1)?)
}

/// The lines that only one Commit has.
fn changed_uses(list: &ComparedInside) -> impl Iterator<Item = &Use> {
    let uses = list.uses.iter();
    uses.filter(|used| used.presence != Presence::InBoth)
}

fn is_in_both(change: Change) -> bool {
    matches!(change, Change::Same | Change::Changed)
}

/// Adds this step and those inside it if something further in changed, also where only the last band
/// of a diamond says so. Gives whether such a band is in it. It calls itself, and an
/// [`Inside`](crate::inside::Inside) is never too deep for that.
fn add_changed(step: &PlacedStep, changed: &mut BTreeSet<ListedStep>) -> bool {
    let mut has_band = false;
    match &step.floor {
        None => {}
        Some(StepFloor::Steps(steps)) => {
            for step in steps {
                has_band |= add_changed(step, changed);
            }
        }
        Some(StepFloor::Bands(bands)) => {
            for band in bands {
                has_band |= matches!(band.kind, BandKind::More { changed: true, .. });
                for step in &band.steps {
                    has_band |= add_changed(step, changed);
                }
            }
        }
    }
    if (step.changed_inside || has_band) && is_in_both(step.change) {
        changed.insert(step.number);
    }
    has_band
}
