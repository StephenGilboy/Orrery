use std::collections::{BTreeMap, BTreeSet};

use super::PlateName;
use crate::model::{Package, PackageKind};

/// Where a name may be broken (D-70). Each is one byte long.
const JOINTS: [char; 4] = ['-', '_', '.', '/'];

/// What a Block is called, on one line or two that fit on it, and the whole of it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Label {
    first: String,
    second: Option<String>,
    full: String,
}

impl Label {
    /// The label of a Block on this Plate. A name too long for one line takes two, broken after
    /// the last joint that fits (D-70).
    pub fn new(on: PlateName, name: &str, full: &str) -> Self {
        let longest = longest_line(on);
        let (first, rest) = name.split_at(end_of_first_line(name, longest));
        Self {
            first: first.to_owned(),
            second: (!rest.is_empty()).then(|| second_line(rest, longest)),
            full: full.to_owned(),
        }
    }

    /// The label of a Package that keeps its scope, such as `@polyphony/`, on a line of its own
    /// above the rest of its name.
    pub fn under_scope(scope: &str, name: &str, full: &str) -> Self {
        let longest = longest_line(PlateName::Packages);
        let first = if scope.chars().count() > longest {
            scope.chars().take(longest - 1).chain(['…']).collect()
        } else {
            scope.to_owned()
        };
        Self {
            first,
            second: Some(second_line(name, longest)),
            full: full.to_owned(),
        }
    }

    /// The text on the Block, line by line: one or two, of at most 14 characters on a Package
    /// and 20 on a File or a Function.
    pub fn lines(&self) -> impl Iterator<Item = &str> {
        [Some(&self.first), self.second.as_ref()]
            .into_iter()
            .flatten()
            .map(String::as_str)
    }

    /// Its full name or path.
    pub fn full(&self) -> &str {
        &self.full
    }
}

/// How many characters of a name fit on one line (D-70).
fn longest_line(on: PlateName) -> usize {
    match on {
        PlateName::Packages => 14,
        PlateName::Files | PlateName::Functions => 20,
    }
}

/// Where the first line of a name ends, in bytes.
fn end_of_first_line(name: &str, longest: usize) -> usize {
    match name.char_indices().nth(longest) {
        None => name.len(),
        Some((full, _)) => name[..full].rfind(JOINTS).map_or(full, |joint| joint + 1),
    }
}

/// What the first line left, or if that is too long an ellipsis and its end, from after the
/// first joint in it. A joint with nothing but joints behind it doesn't count (D-76).
fn second_line(rest: &str, longest: usize) -> String {
    let count = rest.chars().count();
    if count <= longest {
        return rest.to_owned();
    }
    let end: String = rest.chars().skip(count + 1 - longest).collect();
    let is_more = |text: &str| !text.trim_matches(JOINTS).is_empty();
    let kept = match end.split_once(JOINTS) {
        Some((_, after)) if is_more(after) => after,
        _ => &end,
    };
    format!("…{kept}")
}

/// The labels of the Packages that are drawn, in the order they come in (D-70).
///
/// A scope that two or more of them share is left off, but for a name that would then be that of
/// a Package with another full name.
pub(super) fn of_packages<'a>(drawn: impl Iterator<Item = &'a Package> + Clone) -> Vec<Label> {
    let mut with_scope: BTreeMap<&str, usize> = BTreeMap::new();
    for (scope, _) in drawn.clone().filter_map(scope_and_name) {
        *with_scope.entry(scope).or_default() += 1;
    }
    let is_shared = |scope: &str| with_scope.get(scope).is_some_and(|count| *count > 1);
    let shared_scope = |package| scope_and_name(package).filter(|(scope, _)| is_shared(scope));
    let short = |package: &'a Package| {
        shared_scope(package).map_or_else(|| package.name(), |(_, name)| name)
    };

    let mut full_names: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for package in drawn.clone() {
        let alike = full_names.entry(short(package)).or_default();
        alike.insert(package.name());
    }
    let is_ambiguous = |name: &str| full_names.get(name).is_some_and(|full| full.len() > 1);

    let label = |package: &'a Package| match shared_scope(package) {
        Some((scope, name)) if is_ambiguous(name) => {
            Label::under_scope(scope, name, package.name())
        }
        _ => Label::new(PlateName::Packages, short(package), package.name()),
    };
    drawn.map(label).collect()
}

/// The scope of an npm Package, from its `@` through the first `/`, and what comes after it.
fn scope_and_name(package: &Package) -> Option<(&str, &str)> {
    let name = package.name();
    if package.kind() != PackageKind::Npm || !name.starts_with('@') {
        return None;
    }
    let (scope, rest) = name.split_at(name.find('/')? + 1);
    (!rest.is_empty()).then_some((scope, rest))
}
