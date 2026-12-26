use std::slice::Iter;

use super::InnerStep;

/// All steps of all levels, each with its level, counted from 1: a step, then those inside it,
/// then those of its ways, way by way.
pub(super) fn in_order(steps: &[InnerStep]) -> InOrder<'_> {
    InOrder {
        open: vec![(1, steps.iter())],
    }
}

/// Never calls itself, however deep the steps are.
pub(super) struct InOrder<'a> {
    /// The lists that are not at their end with their level, the next one to go on with last.
    open: Vec<(usize, Iter<'a, InnerStep>)>,
}

impl<'a> Iterator for InOrder<'a> {
    type Item = (usize, &'a InnerStep);

    fn next(&mut self) -> Option<Self::Item> {
        while let Some((level, steps)) = self.open.last_mut() {
            let level = *level;
            if let Some(step) = steps.next() {
                let ways = step.ways.iter().rev().map(|way| &way.steps);
                let below = ways.chain([&step.inside]);
                self.open
                    .extend(below.map(|steps| (level + 1, steps.iter())));
                return Some((level, step));
            }
            self.open.pop();
        }
        None
    }
}

/// Lets go of steps however deep they are. The usual way calls itself for each level, and that
/// ends the app when there are too many.
pub(super) fn take_apart(mut steps: Vec<InnerStep>) {
    while let Some(mut step) = steps.pop() {
        steps.append(&mut step.inside);
        for way in &mut step.ways {
            steps.append(&mut way.steps);
        }
    }
}
