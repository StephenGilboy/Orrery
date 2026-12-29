//! What a Pull request was opened as, in the words of [`crate::written`], and what is not as
//! written.

use std::collections::BTreeMap;
use std::fmt;

use core_rules::model::PackageRoot;
use core_rules::world::{Changed, File, Function, Presence};
use service::open::{OpenedPullRequest, Summary, Totals};

/// What there are lines about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Name {
    /// How many Files each Kind has.
    Files,
    /// The lines added and removed in all.
    Lines,
    /// The lines added and removed in the Files of each Kind.
    LinesOfKinds,
    /// How many Steps there are.
    Steps,
    /// The Function changes of the Steps.
    FunctionChanges,
    /// The Functions that changed, as the map has them.
    FunctionsOnMap,
    /// The groups of Packages that the map has as changed.
    ChangedGroups,
    /// How many Packages of each sort the head has in each folder.
    Packages,
    /// What went wrong beside the answer.
    Warnings,
}

impl fmt::Display for Name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Files => "Files",
            Self::Lines => "lines",
            Self::LinesOfKinds => "lines of each Kind",
            Self::Steps => "Steps",
            Self::FunctionChanges => "Function changes",
            Self::FunctionsOnMap => "Functions on the map",
            Self::ChangedGroups => "changed groups",
            Self::Packages => "Packages",
            Self::Warnings => "warnings",
        })
    }
}

/// One line for each that is written and wasn't found, and for each that was found and isn't
/// written. No warning is ever written.
pub fn differences(written: &[(Name, &[&str])], opened: &OpenedPullRequest) -> Vec<String> {
    let mut found = Vec::new();
    for (name, wanted) in written.iter().chain(&[(Name::Warnings, &[] as &[&str])]) {
        found.extend(compare(name, wanted, lines(*name, opened)));
    }
    found
}

/// One line for each of these that is wanted and wasn't found, and for each that is left over.
pub fn compare(name: impl fmt::Display, wanted: &[&str], mut extra: Vec<String>) -> Vec<String> {
    let mut found = Vec::new();
    for line in wanted {
        match extra.iter().position(|other| other == line) {
            Some(at) => drop(extra.remove(at)),
            None => found.push(format!("{name}: {line:?} is written, and was not found")),
        }
    }
    let extra = extra.into_iter();
    found.extend(extra.map(|line| format!("{name}: {line:?} was found, and is not written")));
    found
}

/// What a second opening has other than the first, though nothing changed. What it took is not
/// compared, but for this: it parses nothing.
pub fn differences_of_second(first: &OpenedPullRequest, second: &OpenedPullRequest) -> Vec<String> {
    let mut found = Vec::new();
    let parsed = second.run.index.parsed().get();
    if parsed > 0 {
        found.push(format!("the second opening parsed {parsed} contents"));
    }
    let as_the_first = OpenedPullRequest {
        run: first.run,
        ..second.clone()
    };
    if as_the_first != *first {
        found.push("the second opening gave another answer than the first".to_owned());
    }
    found
}

fn lines(name: Name, opened: &OpenedPullRequest) -> Vec<String> {
    let summary = &opened.summary;
    match name {
        Name::Files => of_kinds(summary, |totals| totals.files.get().to_string()),
        Name::Lines => {
            let kinds = [summary.code, summary.tests, summary.paper_trail];
            let added: u64 = kinds.iter().map(|totals| totals.added.get()).sum();
            let removed: u64 = kinds.iter().map(|totals| totals.removed.get()).sum();
            vec![format!("+{added} -{removed}")]
        }
        Name::LinesOfKinds => of_kinds(summary, |totals| {
            format!("+{} -{}", totals.added.get(), totals.removed.get())
        }),
        Name::Steps => vec![opened.steps.as_slice().len().to_string()],
        Name::FunctionChanges => function_changes(opened),
        Name::FunctionsOnMap => functions_on_map(opened),
        Name::ChangedGroups => changed_groups(opened),
        Name::Packages => packages(opened),
        Name::Warnings => opened.warnings.iter().map(|w| format!("{w:?}")).collect(),
    }
}

fn of_kinds(summary: &Summary, line: impl Fn(&Totals) -> String) -> Vec<String> {
    let kinds = [
        ("code", &summary.code),
        ("tests", &summary.tests),
        ("paper trail", &summary.paper_trail),
    ];
    let lines = kinds.map(|(kind, totals)| format!("{kind} {}", line(totals)));
    lines.into()
}

fn function_changes(opened: &OpenedPullRequest) -> Vec<String> {
    let files = opened.steps.as_slice().iter().flat_map(|step| step.files());
    let changes = files.flat_map(|file| file.functions().changes());
    let lines = changes.map(|change| {
        let id = change.id();
        format!("{}//{} {:?}", id.path, id.name, change.edit())
    });
    lines.collect()
}

fn functions_on_map(opened: &OpenedPullRequest) -> Vec<String> {
    let files = opened.world.groups.iter().flat_map(|group| &group.files);
    let changed = files.flat_map(|file| {
        let functions = file.functions.iter();
        let changed = functions.filter(|function| !function.thing.steps.is_empty());
        changed.map(move |function| on_map(file, function))
    });
    changed.collect()
}

/// The map doesn't tell a new signature from new code, nor in a test the comment from the code. Both
/// are called Body here.
fn on_map(file: &File, function: &Function) -> String {
    let edit = match (function.thing.presence, function.thing.changed) {
        (Presence::OnlyBase, _) => "Removed",
        (Presence::OnlyHead, _) => "Added",
        (Presence::InBoth, Changed::NotCode) if !function.is_test => "DocOnly",
        (Presence::InBoth, _) => "Body",
    };
    format!("{}//{} {edit}", file.path, function.name)
}

fn changed_groups(opened: &OpenedPullRequest) -> Vec<String> {
    let groups = opened.world.groups.iter();
    let changed = groups.filter(|group| group.thing.changed != Changed::Nothing);
    changed.map(|group| group.name.clone()).collect()
}

fn packages(opened: &OpenedPullRequest) -> Vec<String> {
    let mut counts = BTreeMap::new();
    for package in opened.head.packages().iter() {
        let sort = match package.root() {
            PackageRoot::Repository => "the root".to_owned(),
            PackageRoot::Folder(path) => {
                let above = path
                    .as_str()
                    .rsplit_once('/')
                    .map_or("", |(above, _)| above);
                format!("{above}: {:?}", package.kind())
            }
        };
        *counts.entry(sort).or_insert(0) += 1;
    }
    let counts = counts.into_iter();
    counts
        .map(|(sort, count)| format!("{sort} {count}"))
        .collect()
}
