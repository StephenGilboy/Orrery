//! What the list says in words.

use std::borrow::Cow;

use service::api::{FileStatus, StepNumber};
use service::touched::{ChangedLines, FunctionEdit, Kind, Presence, StepFiles, TouchedPackage};

use super::rows::Thing;
use crate::panels::letters::{TOLD, told_start};
use crate::panels::words::{count, grouped, lines};

/// What the list is called for a reader.
pub(super) const TITLE: &str = "What this pull request touched";

/// What the keys do.
pub(super) const KEYS: &str = "↑ ↓ select   → open   ← close   Return see its lines";

/// Of a File in a row that is too narrow for its old path.
pub(super) const MOVED: &str = "moved";

/// Of `(root)` if nothing in it changed.
pub(super) const NOT_TOUCHED: &str = "not touched";

/// What happened to something, and the path that it had before if it was moved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Happened {
    /// Our words.
    pub words: String,
    /// What stands after them, which is the Repository's.
    pub from: Option<String>,
}

impl From<&str> for Happened {
    fn from(words: &str) -> Self {
        Self {
            words: words.to_owned(),
            from: None,
        }
    }
}

/// What happened to a Package. Files that left it aren't in it any more, so that they did is said
/// (FU-0175).
pub(super) fn package(package: &TouchedPackage) -> Happened {
    let moved_out = package.moved_out.len() as u64;
    let what = match package.presence {
        Presence::OnlyHead => "new",
        Presence::OnlyBase => "removed",
        Presence::InBoth if package.steps.is_empty() && moved_out == 0 => NOT_TOUCHED,
        Presence::InBoth => "changed",
    };
    let mut happened = Happened::from(what);
    if moved_out > 0 {
        happened.words = format!("{what}, {} moved out", count(moved_out, "file"));
    }
    happened
}

/// What happened to a File.
pub(super) fn file(status: &FileStatus) -> Happened {
    match status {
        FileStatus::Added => "new".into(),
        FileStatus::Deleted => "removed".into(),
        FileStatus::Modified => "changed".into(),
        FileStatus::Renamed { from } => Happened {
            words: "moved from ".to_owned(),
            from: Some(from.as_str().to_owned()),
        },
    }
}

/// What happened to a Function.
pub(super) fn function(edit: FunctionEdit) -> Happened {
    let words = match edit {
        FunctionEdit::Added => "new",
        FunctionEdit::Removed => "removed",
        FunctionEdit::Signature | FunctionEdit::Body => "changed",
        FunctionEdit::DocOnly => "only the comment",
    };
    words.into()
}

/// The names in a row and what happened, whole, for when they don't fit in it.
pub(super) fn whole(thing: &Thing) -> String {
    let manifest = thing.manifest.as_deref().map(told_start);
    let happened = thing.happened.as_ref().map(|happened| {
        let from = happened.from.as_deref().map(told_start);
        format!("{}{}", happened.words, from.unwrap_or_default())
    });
    let happened = [happened, thing.files.clone()].into_iter().flatten();
    let happened = Some(happened.collect::<Vec<_>>().join(", ")).filter(|its| !its.is_empty());
    let all = [Some(told_start(&thing.name)), manifest, happened];
    all.into_iter().flatten().collect::<Vec<_>>().join("\n")
}

/// The row for what another Step has of a Package.
pub(super) fn step(files: &StepFiles) -> String {
    let kind = match files.kind {
        Kind::Code => "Code",
        Kind::Tests => "Tests",
        Kind::PaperTrail => "Documents",
    };
    let count = count(files.files.len() as u64, "file");
    format!("{kind}, in step {}: {count}", files.step)
}

/// The same for a reader, with its lines.
pub(super) fn with_lines(name: &str, of: ChangedLines) -> String {
    format!("{name}, {}", lines(of.added, of.removed))
}

/// How many Files of a Package changed.
pub(super) fn files(files: usize) -> String {
    count(files as u64, "file")
}

/// In place of the Functions of a File that are too many.
pub(super) fn more_functions(more: usize) -> String {
    let functions = if more == 1 { "function" } else { "functions" };
    format!("{} more {functions}", grouped(more))
}

/// At the end of a list that is too long.
pub(super) fn not_shown(more: usize) -> String {
    let are = if more == 1 { "is" } else { "are" };
    format!("{} more {are} not shown", grouped(more))
}

/// Before the names of the Packages that weren't touched.
pub(super) const OTHERS: &str = "Not touched: ";

/// After the names, for those that there is no room for.
pub(super) fn more_others(more: usize) -> String {
    format!("and {} more", grouped(more))
}

/// All of that for a reader. It is cut as one text (D-95).
pub(super) fn others(names: &[String], more: Option<&str>) -> String {
    let mut told = OTHERS.to_owned();
    for (at, name) in names.iter().enumerate() {
        if told.len() > TOLD {
            told.push('…');
            return told;
        }
        let before = if at == 0 { "" } else { ", " };
        told += &format!("{before}{}", one_name(name));
    }
    let more = more.map(|more| format!(" {more}"));
    told + &more.unwrap_or_default()
}

/// What a reader hears of a row.
pub(super) struct Told<'a> {
    /// Such as `file`.
    pub(super) kind: &'a str,
    /// Its names, which are the Repository's.
    pub(super) names: Vec<&'a str>,
    pub(super) happened: &'a Happened,
    pub(super) files: Option<&'a str>,
    pub(super) lines: Option<ChangedLines>,
    pub(super) place: Option<String>,
}

impl Told<'_> {
    pub(super) fn in_words(&self) -> String {
        let names: Vec<_> = self.names.iter().map(|name| one_name(name)).collect();
        let from = self.happened.from.as_deref().map(one_name);
        let mut parts = vec![
            format!("{} {}", self.kind, names.join(", ")),
            format!("{}{}", self.happened.words, from.unwrap_or_default()),
        ];
        parts.extend(self.files.map(str::to_owned));
        parts.extend(self.lines.map(|its| lines(its.added, its.removed)));
        parts.extend(self.place.clone());
        parts.join(", ")
    }
}

/// Where a File or a Function is, or a Package that has something of these Steps.
pub(super) fn place(steps: &[StepNumber], current: StepNumber) -> Option<String> {
    if steps.contains(&current) {
        return Some("in this step".to_owned());
    }
    let (last, others) = steps.split_last()?;
    let others: Vec<_> = others.iter().map(ToString::to_string).collect();
    Some(if others.is_empty() {
        format!("in step {last}")
    } else {
        format!("in steps {} and {last}", others.join(", "))
    })
}

/// A name among others for a reader, or among our words, where a comma in it would make two of it.
pub(super) fn one_name(name: &str) -> String {
    without_comma(&told_start(name)).into_owned()
}

/// A name for among others, where a comma stands between two (D-188).
pub(super) fn without_comma(name: &str) -> Cow<'_, str> {
    if name.contains(',') {
        name.replace(',', "[U+002C]").into()
    } else {
        name.into()
    }
}
