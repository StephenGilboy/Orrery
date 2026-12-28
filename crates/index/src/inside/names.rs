//! What a name means where it stands, by the scopes of the language (D-172).

use std::collections::HashMap;

use super::flow::FlowAt;

/// The names that are bound at one place in a Function.
pub(super) struct Names<'t> {
    /// What each leads to, the nearest one last.
    bound: HashMap<&'t [u8], Vec<FlowAt>>,
    /// The names that each scope around that place has bound so far, the innermost one last.
    scopes: Vec<Vec<&'t [u8]>>,
}

impl<'t> Names<'t> {
    /// With the one scope that the whole Function is in.
    pub(super) fn new() -> Self {
        Self {
            bound: HashMap::new(),
            scopes: vec![vec![]],
        }
    }

    pub(super) fn open_scope(&mut self) {
        self.scopes.push(vec![]);
    }

    /// What was bound in the innermost scope means nothing from here on.
    pub(super) fn close_scope(&mut self) {
        for name in self.scopes.pop().unwrap_or_default() {
            if let Some(bound) = self.bound.get_mut(name) {
                bound.pop();
            }
        }
    }

    /// From here on the name leads to this, until the innermost scope ends.
    pub(super) fn bind(&mut self, name: &'t [u8], to: FlowAt) {
        self.bound.entry(name).or_default().push(to);
        if let Some(scope) = self.scopes.last_mut() {
            scope.push(name);
        }
    }

    /// What the name leads to. None if nothing in the Function binds it here.
    pub(super) fn get(&self, name: &[u8]) -> Option<FlowAt> {
        self.bound.get(name)?.last().copied()
    }
}
