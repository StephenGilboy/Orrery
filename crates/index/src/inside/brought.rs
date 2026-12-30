//! What a module has, and what it brings in without naming it, as with `use super::*` (D-213).

use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};

use tree_sitter::Node;

use super::called::{Binding, Glob, Look, Made, Means, Scopes, Seen};

/// What a module has under one name.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum OfModule<'a> {
    /// One Function, with the name that it has in the File.
    Function(Option<&'a str>),
    Imported,
    Other,
}

impl OfModule<'_> {
    /// What a name means if a glob brings in this one too. What a module declares goes before that,
    /// but a `use` may only bring in a module or a Type, or not be there. Then a call goes on.
    fn over(self, found: Self) -> Self {
        match self {
            Self::Imported => self.and(found),
            _ => self,
        }
    }

    /// What a name means that has one more thing under it. Two that are imported are both that.
    fn and(self, other: Self) -> Self {
        match (self, other) {
            (Self::Imported, Self::Imported) => Self::Imported,
            _ => Self::Other,
        }
    }
}

/// A module around the Function.
pub(super) struct Module<'a, 't> {
    pub(super) names: HashMap<&'a [u8], OfModule<'a>>,
    /// The bodies of the modules that are written in it, by their names. A name that it has twice
    /// isn't among them.
    modules: HashMap<&'a [u8], Node<'t>>,
    globs: Vec<Glob<'t>>,
    /// Whether it may have names that aren't written in it.
    may_have_more: bool,
}

impl<'a, 't> Module<'a, 't> {
    pub(super) fn of<G: Scopes>(look: &Look<'_, 'a, G>, body: Node<'t>) -> Self {
        let mut module = Self {
            names: HashMap::new(),
            modules: HashMap::new(),
            globs: vec![],
            may_have_more: false,
        };
        look.each_statement(body, |statement, may_not_be| {
            let globs = look.grammar.globs(statement).into_iter();
            // If it may not be there, whatever has a name is imported by it or by another one.
            module.globs.extend(globs.map(|glob| match may_not_be {
                true => Glob::Elsewhere,
                false => glob,
            }));
            match look.made(statement) {
                Made::Names(names) => {
                    let names = names.into_iter().map(|it| Binding::of(it, Means::Other));
                    names.for_each(|it| module.add(look, it));
                }
                Made::Anything => module.may_have_more = true,
            }
            module.add_all(look, statement, may_not_be);
        });
        module
    }

    /// Adds the names of what is declared in this statement.
    fn add_all<G: Scopes>(
        &mut self,
        look: &Look<'_, 'a, G>,
        statement: Node<'t>,
        may_not_be: bool,
    ) {
        for binding in look.grammar.binds(look.grammar.declared(statement)) {
            self.add(look, binding.if_there(may_not_be));
        }
    }

    fn add<G: Scopes>(&mut self, look: &Look<'_, 'a, G>, binding: Binding<'t>) {
        let Some(name) = binding.name.and_then(|it| look.text(it.byte_range())) else {
            return;
        };
        let means = match binding.means {
            Means::Function(node, _) => OfModule::Function(look.name(node)),
            Means::Imported => OfModule::Imported,
            Means::Module(_) | Means::Other => OfModule::Other,
        };
        match self.names.entry(name) {
            Entry::Vacant(place) => {
                place.insert(means);
                if let Means::Module(body) = binding.means {
                    self.modules.insert(name, body);
                }
            }
            Entry::Occupied(mut place) => {
                let both = place.get().and(means);
                place.insert(both);
                self.modules.remove(name);
            }
        }
    }
}

/// What a module brings in without naming it.
///
/// Rust refuses a call of a name that two of them bring in. So what is found in the File is what is
/// called, whatever comes from elsewhere.
#[derive(Default)]
pub(super) struct Brought<'a> {
    names: HashMap<&'a [u8], Found<'a>>,
    /// Whether names come from elsewhere too.
    has_more: bool,
    /// Whether a macro may declare any name in the module of the Function. That goes before all
    /// that is brought in.
    is_hidden: bool,
}

struct Found<'a> {
    means: OfModule<'a>,
    /// Whether a module that was passed on the way up declares it. Then nothing that comes from
    /// further up is meant by it.
    is_last: bool,
    /// Whether a macro on the way there may have made another one, which goes before it.
    may_be_made: bool,
}

impl<'a> Brought<'a> {
    /// `modules` are those around the Function, from the inside out, and what the first one brings
    /// in is asked for.
    pub(super) fn to<G: Scopes>(look: &Look<'_, 'a, G>, modules: &[Module<'a, '_>]) -> Self {
        let mut brought = Self {
            is_hidden: modules.first().is_some_and(|it| it.may_have_more),
            ..Self::default()
        };
        // What a macro makes goes before all that a glob brings.
        let mut may_be_made = false;
        for (at, module) in modules.iter().enumerate() {
            if at > 0 {
                for (name, means) in &module.names {
                    let is_last = *means != OfModule::Imported;
                    brought.add(name, *means, is_last, may_be_made);
                }
                may_be_made |= module.may_have_more;
                brought.has_more |= module.may_have_more;
            }
            let mut goes_up = false;
            let mut seen = HashSet::new();
            for glob in &module.globs {
                let (holder, name) = match glob {
                    Glob::Around => {
                        goes_up = true;
                        continue;
                    }
                    Glob::Within(name) => (Some(module), Some(name)),
                    Glob::Beside(name) => (modules.get(at + 1), Some(name)),
                    Glob::Elsewhere => (None, None),
                };
                let name = name.and_then(|name| look.text(name.byte_range()));
                let inner = holder.zip(name);
                let inner = inner.and_then(|(holder, name)| holder.modules.get(name));
                match inner {
                    Some(inner) if seen.insert(inner.id()) => {
                        brought.look_into(look, *inner, may_be_made);
                    }
                    Some(_) => {}
                    None => brought.has_more = true,
                }
            }
            if !goes_up {
                return brought;
            }
        }
        // It leads out of the File.
        brought.has_more = true;
        brought
    }

    /// Adds what can be seen of a module from the ones around it.
    fn look_into<G: Scopes>(&mut self, look: &Look<'_, 'a, G>, body: Node, may_be_made: bool) {
        let mut module = Module {
            names: HashMap::new(),
            modules: HashMap::new(),
            globs: vec![],
            may_have_more: false,
        };
        look.each_statement(body, |statement, may_not_be| {
            let seen = look.is_seen_outside(statement);
            if seen != Seen::No {
                self.has_more |= !look.grammar.globs(statement).is_empty();
                module.add_all(look, statement, may_not_be || seen == Seen::NotKnown);
            }
        });
        for (name, means) in module.names {
            self.add(name, means, false, may_be_made);
        }
    }

    fn add(&mut self, name: &'a [u8], means: OfModule<'a>, is_last: bool, may_be_made: bool) {
        match self.names.entry(name) {
            Entry::Vacant(place) => {
                place.insert(Found {
                    means,
                    is_last,
                    may_be_made,
                });
            }
            Entry::Occupied(mut place) => {
                let found = place.get_mut();
                if !found.is_last && found.means != means {
                    // Whatever else comes, it stays that.
                    found.means = OfModule::Other;
                }
            }
        }
    }

    /// What a name means for which the module of the Function has this, or nothing. None if nobody
    /// can say so. A bare name that nothing in the File has can only come from elsewhere.
    pub(super) fn means(
        &self,
        name: &[u8],
        own: Option<OfModule<'a>>,
        is_bare: bool,
    ) -> Option<OfModule<'a>> {
        let found = self.names.get(name);
        let alone = |found: &Found<'a>| match found.means {
            // Whichever it is, the `use` on the way there brings it.
            OfModule::Function(_) if found.may_be_made => OfModule::Imported,
            means => means,
        };
        match own {
            Some(own) => Some(found.map_or(own, |found| own.over(found.means))),
            None if self.is_hidden => None,
            None => found
                .map(alone)
                .or((is_bare && self.has_more).then_some(OfModule::Imported)),
        }
    }
}
