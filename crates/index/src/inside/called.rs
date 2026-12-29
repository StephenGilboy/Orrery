//! Where the code of a call is, as far as the names in the File say it for certain (D-186, D-198).
//!
//! It doesn't ask which of several things a name means at a place. A name that anything in the
//! Function binds, or anything around it, is never one of the File's, wherever it is bound.

use std::collections::{HashMap, HashSet};
use std::ops::Range;

use core_rules::inside::Called;
use core_rules::model::QualifiedName;
use tree_sitter::Node;

use super::grammar::Grammar;

/// What the names around calls mean, for one language.
pub(super) trait Scopes {
    /// What this node binds in the scope that it stands in.
    fn binds<'t>(&self, node: Node<'t>) -> Vec<Binding<'t>>;

    /// What is bound in this node itself, such as what a Function takes.
    fn binds_inside<'t>(&self, node: Node<'t>) -> Vec<Binding<'t>>;

    /// Where in the source a name may get another value, in order. Nothing where a Function can't
    /// lose its name to one.
    fn may_assign_at(&self, _source: &[u8]) -> impl Iterator<Item = usize> {
        std::iter::empty()
    }

    /// The names that this node gives another value. One of those places is in such a node.
    fn assigns<'t>(&self, _node: Node<'t>) -> Vec<Node<'t>> {
        vec![]
    }

    /// How far a node goes for what is bound in it.
    fn is_scope(&self, node: Node) -> bool;

    /// Whether it is a Function or a closure: what is bound in it means nothing outside.
    fn is_function(&self, node: Node) -> bool;

    /// Whether what is declared directly in it can't be called by its bare name there, as in an
    /// `impl`.
    fn has_members(&self, node: Node) -> bool;

    /// Whether it is a File or a module.
    fn is_module(&self, node: Node) -> bool;

    /// The declaration in a statement of a module.
    fn declared<'t>(&self, statement: Node<'t>) -> Node<'t>;

    /// Whether what stands behind this node may not be there as it is, as behind a `#[cfg(…)]`.
    /// None if it says nothing about that.
    fn is_condition(&self, _node: Node, _source: &[u8]) -> Option<bool> {
        Some(false)
    }

    /// Whether two names in the code can be the same though their bytes differ.
    fn is_plain(&self, name: &[u8]) -> bool;

    /// The name without what is only a way to write it.
    fn bare<'n>(&self, name: &'n [u8]) -> &'n [u8] {
        name
    }
}

/// Something that gets a name.
pub(super) struct Binding<'t> {
    /// None if it isn't said which names these are, as in `use a::*`.
    pub(super) name: Option<Node<'t>>,
    pub(super) means: Means<'t>,
}

/// What it means from then on.
#[derive(Clone, Copy)]
pub(super) enum Means<'t> {
    /// Always this Function or closure, from this byte on to the end of its scope.
    Function(Node<'t>, usize),
    Imported,
    /// Anything else, or something that may change.
    Other,
}

impl<'t> Binding<'t> {
    /// The same if it may not be there. What is imported is that either way.
    fn if_there(self, may_not_be: bool) -> Self {
        let means = match self.means {
            Means::Function(..) if may_not_be => Means::Other,
            means => means,
        };
        Self { means, ..self }
    }

    pub(super) fn of(name: Node<'t>, means: Means<'t>) -> Self {
        Self {
            name: Some(name),
            means,
        }
    }
}

/// By what a call says what it calls.
#[derive(Clone)]
pub(super) enum By {
    /// A bare name, at these bytes.
    Name(Range<usize>),
    /// A path that starts with this name, or a `new` of it.
    Through(Range<usize>),
    /// A path that starts at the top of the package.
    Package,
    /// Anything else, such as a method.
    Other,
}

/// What the Function itself binds under one name.
enum Own {
    /// One closure or inner Function, there in these bytes.
    Function(Range<usize>),
    Other,
}

/// What the module binds under one name.
enum OfModule<'n> {
    Function(Option<&'n str>),
    Imported,
    Other,
}

/// All names that a call in a Function can mean.
pub(super) struct Around<'a> {
    own: HashMap<&'a [u8], Own>,
    /// Whether something in it or around it binds names that aren't known.
    has_unknown: bool,
    /// What is bound around the Function, but in its module.
    outer: HashSet<&'a [u8]>,
    module: HashMap<&'a [u8], OfModule<'a>>,
    /// What gets another value somewhere in the File.
    assigned: HashSet<&'a [u8]>,
    /// Whether the parser didn't understand a part of the File. Then something may stand there that
    /// nobody has read.
    has_error: bool,
}

impl<'a> Around<'a> {
    /// `file` is the root of the File that `function` is in, and `read` is the same Function in the
    /// tree that its steps are read from. `named` has the Functions of the File with their names.
    pub(super) fn of<'t, G: Grammar + Scopes>(
        grammar: &G,
        source: &'a [u8],
        file: Node<'t>,
        function: Node<'t>,
        read: Node,
        named: &'a [(Node<'t>, Option<String>)],
    ) -> Self {
        let mut around = Self {
            own: HashMap::new(),
            has_unknown: false,
            outer: HashSet::new(),
            module: HashMap::new(),
            assigned: HashSet::new(),
            has_error: file.has_error(),
        };
        around.look_inside(grammar, source, read);
        around.look_for_assignments(grammar, source, file);
        if around.has_error {
            // The other tree can have more of it.
            around.look_for_assignments(grammar, source, read);
        }
        let path = path_to(file, function);
        let module = path.iter().rposition(|node| grammar.is_module(*node));
        let Some(module) = module else {
            return around;
        };
        if around.has_error {
            return around;
        }
        let body = module + usize::from(path[module] != file);
        around.look_around(grammar, source, &path[body + 1..]);
        around.look_at_module(grammar, source, path[body], named);
        around
    }

    fn look_inside<G: Grammar + Scopes>(&mut self, grammar: &G, source: &'a [u8], top: Node) {
        let mut found = vec![];
        let is_own = |node: Node| {
            node == top
                || !grammar.is_function(node)
                || matches!(grammar.form(node), super::grammar::Form::Closure(_))
        };
        walk(grammar, source, top, is_own, |binding, scope| {
            let within = match binding.means {
                Means::Function(_, from) => Some(from.max(scope.start_byte())..scope.end_byte()),
                _ => None,
            };
            found.push((binding.name.map(|it| it.byte_range()), within));
        });
        for (name, within) in found {
            match name.and_then(|name| text(grammar, source, name)) {
                Some(name) => {
                    let own = match within {
                        Some(within) if !self.own.contains_key(name) => Own::Function(within),
                        _ => Own::Other,
                    };
                    self.own.insert(name, own);
                }
                None => self.has_unknown = true,
            }
        }
    }

    fn look_for_assignments<G: Scopes>(&mut self, grammar: &G, source: &'a [u8], top: Node) {
        // Most of a File is passed over by where these are, since going through all of it
        // would make opening a Function up to a tenth slower.
        let mut signs = grammar.may_assign_at(source).peekable();
        let mut cursor = top.walk();
        loop {
            let node = cursor.node();
            while signs.next_if(|sign| *sign < node.start_byte()).is_some() {}
            if signs.peek().is_some_and(|sign| *sign < node.end_byte()) {
                for name in grammar.assigns(node) {
                    match text(grammar, source, name.byte_range()) {
                        Some(name) => {
                            self.assigned.insert(name);
                        }
                        None => self.has_unknown = true,
                    }
                }
                if cursor.goto_first_child() {
                    continue;
                }
            }
            while !cursor.goto_next_sibling() {
                if !cursor.goto_parent() {
                    return;
                }
            }
        }
    }

    /// `path` is from the statement of the module to the Function.
    fn look_around<G: Grammar + Scopes>(&mut self, grammar: &G, source: &'a [u8], path: &[Node]) {
        let (Some(top), Some(function)) = (path.first(), path.last()) else {
            return;
        };
        let ids: HashSet<usize> = path.iter().map(Node::id).collect();
        let is_around = |node: Node| {
            !grammar.is_function(node) || (ids.contains(&node.id()) && node != *function)
        };
        let mut own = vec![];
        walk(
            grammar,
            source,
            grammar.declared(*top),
            is_around,
            |binding, _| {
                own.push(binding.name.map(|it| it.byte_range()));
            },
        );
        for name in own {
            match name.and_then(|name| text(grammar, source, name)) {
                Some(name) => {
                    self.outer.insert(name);
                }
                None => self.has_unknown = true,
            }
        }
    }

    fn look_at_module<'t, G: Grammar + Scopes>(
        &mut self,
        grammar: &G,
        source: &'a [u8],
        module: Node<'t>,
        named: &'a [(Node<'t>, Option<String>)],
    ) {
        let names: HashMap<usize, Option<&str>> = named
            .iter()
            .map(|(node, name)| (node.id(), name.as_deref()))
            .collect();
        let mut may_not_be = false;
        for statement in super::grammar::parts(module) {
            let bound = grammar.binds(grammar.declared(statement)).into_iter();
            for binding in bound.map(|it| it.if_there(may_not_be)) {
                let Some(name) = binding
                    .name
                    .and_then(|it| text(grammar, source, it.byte_range()))
                else {
                    continue;
                };
                let means = match (binding.means, self.module.get(name)) {
                    (Means::Function(node, _), None) => {
                        OfModule::Function(names.get(&node.id()).copied().flatten())
                    }
                    (Means::Imported, None | Some(OfModule::Imported)) => OfModule::Imported,
                    _ => OfModule::Other,
                };
                self.module.insert(name, means);
            }
            may_not_be = after(grammar, source, statement, may_not_be);
        }
    }

    /// Where the code of a call is.
    pub(super) fn called<G: Scopes>(&self, grammar: &G, source: &[u8], by: &By) -> Called {
        let (By::Name(bytes) | By::Through(bytes)) = by else {
            return match by {
                By::Package if !self.has_error => Called::Imported,
                _ => Called::NotKnown,
            };
        };
        let Some(name) = text(grammar, source, bytes.clone()).filter(|_| !self.has_unknown) else {
            return Called::NotKnown;
        };
        if self.assigned.contains(name) {
            return Called::NotKnown;
        }
        let is_bare = matches!(by, By::Name(_));
        match self.own.get(name) {
            Some(Own::Function(within)) if is_bare && within.contains(&bytes.start) => {
                return Called::InFunction;
            }
            Some(_) => return Called::NotKnown,
            None if self.outer.contains(name) => return Called::NotKnown,
            None => {}
        }
        match self.module.get(name) {
            Some(OfModule::Imported) => Called::Imported,
            Some(OfModule::Function(Some(name))) if is_bare => {
                QualifiedName::new(name).map_or(Called::NotKnown, Called::InFile)
            }
            _ => Called::NotKnown,
        }
    }
}

fn text<'a, G: Scopes>(grammar: &G, source: &'a [u8], bytes: Range<usize>) -> Option<&'a [u8]> {
    let name = grammar.bare(source.get(bytes)?);
    grammar.is_plain(name).then_some(name)
}

/// The nodes from the top of the File to this one, both included.
fn path_to<'t>(file: Node<'t>, to: Node<'t>) -> Vec<Node<'t>> {
    let mut path = vec![];
    let mut cursor = file.walk();
    loop {
        let node = cursor.node();
        if node.end_byte() < to.end_byte() || node.start_byte() > to.start_byte() {
            if !cursor.goto_next_sibling() {
                return vec![];
            }
            continue;
        }
        path.push(node);
        if node == to || !cursor.goto_first_child() {
            return path;
        }
    }
}

/// Whether what comes behind this node may not be there.
fn after<G: Scopes>(grammar: &G, source: &[u8], node: Node, may_not_be: bool) -> bool {
    match grammar.is_condition(node, source) {
        Some(true) => true,
        Some(false) => false,
        None => may_not_be,
    }
}

/// Tells of all that is bound in this node and of the scope that it is bound in. A Function is only
/// entered if that is one to enter, but its own name is always told.
fn walk<'t, G: Scopes>(
    grammar: &G,
    source: &[u8],
    top: Node<'t>,
    is_entered: impl Fn(Node) -> bool,
    mut tell: impl FnMut(Binding<'t>, Node<'t>),
) {
    struct Level<'t> {
        scope: Node<'t>,
        has_members: bool,
        may_not_be: bool,
    }
    let mut cursor = top.walk();
    let mut levels: Vec<Level> = vec![];
    loop {
        let node = cursor.node();
        let level = levels.last_mut();
        let scope = level.as_ref().map_or(top, |level| level.scope);
        // What the top binds is for whoever is around it.
        if let Some(level) = level {
            if !level.has_members {
                let bound = grammar.binds(node).into_iter();
                bound.for_each(|it| tell(it.if_there(level.may_not_be), scope));
            }
            level.may_not_be = after(grammar, source, node, level.may_not_be);
        }
        if is_entered(node) {
            let scope = match grammar.is_scope(node) {
                true => node,
                false => scope,
            };
            grammar
                .binds_inside(node)
                .into_iter()
                .for_each(|it| tell(it, scope));
            if cursor.goto_first_child() {
                levels.push(Level {
                    scope,
                    has_members: grammar.has_members(node),
                    may_not_be: false,
                });
                continue;
            }
        }
        if levels.is_empty() {
            return;
        }
        while !cursor.goto_next_sibling() {
            levels.pop();
            if levels.is_empty() || !cursor.goto_parent() {
                return;
            }
        }
    }
}
