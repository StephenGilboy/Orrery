use std::slice::Iter;

use super::InnerStep;

/// All steps of all levels: a step, then those inside it, then those of its ways, way by way.
pub(super) fn in_order(steps: &[InnerStep]) -> InOrder<'_> {
    InOrder {
        open: vec![steps.iter()],
    }
}

/// Never calls itself, however deep the steps are.
pub(super) struct InOrder<'a> {
    /// The lists that are not at their end, the next one to go on with last.
    open: Vec<Iter<'a, InnerStep>>,
}

impl<'a> Iterator for InOrder<'a> {
    type Item = &'a InnerStep;

    fn next(&mut self) -> Option<&'a InnerStep> {
        while let Some(steps) = self.open.last_mut() {
            if let Some(step) = steps.next() {
                let ways = step.ways.iter().rev().map(|way| way.steps.iter());
                self.open.extend(ways);
                self.open.push(step.inside.iter());
                return Some(step);
            }
            self.open.pop();
        }
        None
    }
}
