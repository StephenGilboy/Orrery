use std::collections::{BTreeMap, BTreeSet};

use super::shared_out;
use crate::inside::{ComparedInside, ComparedStep, Giver, ListedInput, ListedStep, Use};
use crate::world::Presence;

/// A line from what gives a value to what uses it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Line {
    /// What gives the value.
    pub from: End,
    /// What uses it.
    pub to: End,
    /// Which Commit has this line.
    pub presence: Presence,
}

/// Where a line starts or ends. Everything named here has a place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum End {
    /// What goes in, by its number in the list.
    Input(ListedInput),
    /// A step.
    Step(ListedStep),
    /// The band on this diamond's floor that says how many more ways there are. It stands for
    /// every step in them.
    More(ListedStep),
}

/// The steps without a place, and what is known of the bands that stand for them.
#[derive(Default)]
pub(super) struct Hidden {
    /// Each of these steps with the diamond whose last band stands for it.
    behind: BTreeMap<ListedStep, ListedStep>,
    /// The diamonds with a line to or from such a step that only one Commit has.
    changed: BTreeSet<ListedStep>,
}

impl Hidden {
    /// Finds them in this list.
    pub(super) fn of(list: &ComparedInside) -> Self {
        let mut hidden = Self::default();
        hidden.look_in(&list.steps);
        let changed = list.uses.iter();
        let changed = changed.filter(|used| used.presence != Presence::InBoth);
        let ends = changed.flat_map(|used| {
            let line = hidden.line(used);
            [line.from, line.to]
        });
        let diamonds = ends.filter_map(|end| match end {
            End::More(diamond) => Some(diamond),
            End::Input(_) | End::Step(_) => None,
        });
        hidden.changed = diamonds.collect();
        hidden
    }

    /// It calls itself, as [`hide`](Self::hide) does, and an [`Inside`](crate::inside::Inside) is
    /// never too deep for that.
    fn look_in(&mut self, steps: &[ComparedStep]) {
        for step in steps {
            self.look_in(&step.inside);
            let (shown, others) = shared_out(step);
            for way in shown {
                self.look_in(&way.steps);
            }
            for way in others {
                self.hide(&way.steps, step.number);
            }
        }
    }

    fn hide(&mut self, steps: &[ComparedStep], diamond: ListedStep) {
        for step in steps {
            self.behind.insert(step.number, diamond);
            self.hide(&step.inside, diamond);
            for way in &step.ways {
                self.hide(&way.steps, diamond);
            }
        }
    }

    /// Whether a line to, from or between the steps that this diamond's last band stands for is
    /// in only one Commit.
    pub(super) fn has_changed_line(&self, diamond: ListedStep) -> bool {
        self.changed.contains(&diamond)
    }

    /// The lines between things that have a place, if so many of what goes in have one. Several
    /// that lead from and to the same are one, and one within a band that stands for more isn't
    /// there.
    pub(super) fn lines(&self, uses: &[Use], inputs: usize) -> Vec<Line> {
        let has_place = |used: &&Use| match used.giver {
            Giver::Input(input) => input.get() as usize <= inputs,
            Giver::Step(_) => true,
        };
        merged(uses.iter().filter(has_place).map(|used| self.line(used)))
    }

    /// Where a line starts and ends, whether or not that is in the same band.
    pub(super) fn line(&self, used: &Use) -> Line {
        let step = |step| match self.behind.get(&step) {
            Some(diamond) => End::More(*diamond),
            None => End::Step(step),
        };
        Line {
            from: match used.giver {
                Giver::Input(input) => End::Input(input),
                Giver::Step(giver) => step(giver),
            },
            to: step(used.user),
            presence: used.presence,
        }
    }
}

/// These lines without those that end where they start, by their end and then by their start.
/// Several between the same two are one, in both Commits if they were in different ones.
pub(super) fn merged(lines: impl Iterator<Item = Line>) -> Vec<Line> {
    let mut lines: Vec<_> = lines.filter(|line| line.from != line.to).collect();
    lines.sort_by_key(|line| (line.to, line.from));
    lines.dedup_by(|line, kept| {
        let is_one = (line.from, line.to) == (kept.from, kept.to);
        if is_one && line.presence != kept.presence {
            kept.presence = Presence::InBoth;
        }
        is_one
    });
    lines
}
