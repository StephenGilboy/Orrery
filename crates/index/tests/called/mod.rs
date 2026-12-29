//! What the tests of both languages say of where the calls of a Function lead.

use core_rules::inside::{Called, Inside, NotOpened, Opener, Symbol};
use core_rules::model::{QualifiedName, RepoPath};

pub fn open(opener: &dyn Opener, path: &str, source: &str, name: &str) -> Inside {
    let opened = try_open(opener, path, source, name);
    opened.unwrap_or_else(|reason| panic!("{reason} in\n{source}"))
}

pub fn try_open(
    opener: &dyn Opener,
    path: &str,
    source: &str,
    name: &str,
) -> Result<Inside, NotOpened> {
    let path = RepoPath::new(path).unwrap();
    let name = QualifiedName::new(name).unwrap();
    opener.open(&path, source.as_bytes(), &name).unwrap()
}

/// One line for each step, with its name and the answer. A step without one has no answer behind
/// its name, and one that isn't a cube says what it is.
pub fn answers(inside: &Inside) -> Vec<String> {
    let steps = inside.in_order().map(|step| {
        let kind = match step.symbol {
            Symbol::Cube => String::new(),
            other => format!("{other:?} "),
        };
        let called = step.called.as_ref().map(|it| format!(": {}", said(it)));
        format!("{kind}{}{}", step.name, called.unwrap_or_default())
    });
    steps.collect()
}

pub fn said(called: &Called) -> String {
    match called {
        Called::InFunction => "in this Function".to_owned(),
        Called::InFile(name) => format!("in this File, {name}"),
        Called::Imported => "imported".to_owned(),
        Called::NotKnown => "not known".to_owned(),
    }
}
