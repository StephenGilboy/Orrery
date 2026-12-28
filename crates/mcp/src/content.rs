//! The text from the Repository in an answer, and the parts it is given in (D-99).

use std::fmt::Write;

use service::api::{
    FileStatus, FunctionChange, LineCount, LineNumber, NoHunks, Package, PackageKind, PackageRoot,
    RepoPath,
};
use service::map::FunctionEdit;
use service::socket::{
    Change, ChangedAnswer, FileLines, FileOfStep, FunctionSourceAnswer, Line, Mark,
    PullRequestAnswer, StepAnswer, StepsAnswer,
};

/// The most bytes of content in one part, counted as JSON writes them. Claude Code was seen to put
/// 50,000 characters into the chat and to save one more to a file.
pub const PART_LIMIT: usize = 40_000;

/// Text from the Repository, with one record a line.
///
/// A record starts with words or numbers of ours. No text from the Repository can start one: it
/// stands in a JSON string, or after a bar, and only a newline ends a record.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Content(String);

impl Content {
    /// The title, the number, the sections without empty lines at their end, and the problems.
    /// These are last, because they can differ if the same Pull request is opened again, and then
    /// no part before them moves.
    pub fn of_pull_request(answer: &PullRequestAnswer) -> Self {
        let mut content = Self::default();
        content.record(&format!("Title: {}", quoted(&answer.title)));
        if let Some(number) = answer.number {
            content.record(&format!("Number: {number}"));
        }
        for section in &answer.sections {
            match &section.heading {
                Some(heading) => content.record(&format!("Section {}:", quoted(heading))),
                None => content.record("Section without a heading:"),
            }
            for line in section.text.trim_end_matches('\n').split('\n') {
                content.record(&format!("| {line}"));
            }
        }
        for problem in &answer.problems {
            let (what, place) = (quoted(&problem.what), quoted(&problem.place));
            content.record(&format!(
                "Problem: {what} at {place}, {} times",
                problem.count
            ));
        }
        content
    }

    /// Each Step with its Package and its Files. Nothing in it can be changed by you or by Claude,
    /// so it is the same as long as this Pull request is open.
    pub fn of_steps(answer: &StepsAnswer) -> Self {
        let mut content = Self::default();
        for step in &answer.steps {
            let (number, title) = (step.step.number, quoted(&step.step.title));
            content.record(&format!("Step {number}: {title}"));
            content.package(step.step.package.as_ref());
            for file in &step.files {
                let what = happened(&file.path, &file.status);
                let counts = counts(file.added, file.removed);
                content.record(&format!("{what}, {counts}"));
            }
        }
        content
    }

    /// The Package, and each File with what changed in it and its lines.
    pub fn of_step(answer: &StepAnswer) -> Self {
        let mut content = Self::default();
        content.package(answer.step.package.as_ref());
        for file in &answer.files {
            content.file(file);
        }
        content
    }

    /// Each line of the Function after its number in the File. The last one need not end, and a
    /// line of a File keeps its own end, so nothing is added there.
    pub fn of_function(answer: &FunctionSourceAnswer) -> Self {
        let mut content = Self::default();
        let first = u64::from(answer.function.lines.first().get());
        for (number, line) in (first..).zip(answer.text.split_inclusive('\n')) {
            content.0.push_str(&format!("{number} | {line}"));
        }
        content
    }

    /// The Package of the Step that a command was about.
    pub fn of_changed(answer: &ChangedAnswer) -> Self {
        let mut content = Self::default();
        content.package(answer.step.package.as_ref());
        content
    }

    fn package(&mut self, package: Option<&Package>) {
        let Some(package) = package else {
            return;
        };
        let name = quoted(package.name());
        let kind = match package.kind() {
            PackageKind::Crate => "crate",
            PackageKind::Npm => "npm package",
            PackageKind::Root => "root",
        };
        let place = match package.root() {
            PackageRoot::Repository => "the root of the repository".to_owned(),
            PackageRoot::Folder(folder) => quoted(folder.as_str()),
        };
        self.record(&format!("Package {name}: {kind} in {place}"));
    }

    fn file(&mut self, file: &FileOfStep) {
        self.record(&happened(&file.path, &file.status));
        for (at, change) in file.changes.iter().enumerate() {
            let what = match change {
                Change::Function(change) => function(change, &file.path),
                Change::OutsideFunctions { added, removed } => {
                    format!("outside functions, {}", counts(*added, *removed))
                }
            };
            self.record(&format!("Change {at}: {what}"));
        }
        match &file.lines {
            FileLines::Runs(runs) => {
                for run in runs {
                    self.record("@@");
                    for line in run {
                        self.line(line);
                    }
                }
            }
            FileLines::NoHunks(why) => self.record(no_lines(*why)),
            FileLines::TooMuch => self.record(
                "Its lines are not here: with them the step would be more than Orrery gives in one \
                 answer.",
            ),
        }
    }

    fn line(&mut self, line: &Line) {
        let mark = match line.mark {
            Mark::Added => '+',
            Mark::Removed => '-',
            Mark::Context => ' ',
        };
        let (old, new) = (place(line.old), place(line.new));
        let change = line.change.map_or(".".to_owned(), |at| at.to_string());
        self.record(&format!("{mark} {old} {new} {change} | {}", line.text));
        if !line.has_newline {
            self.record("\\ no newline at the end");
        }
    }

    fn record(&mut self, record: &str) {
        self.0.push_str(record);
        self.0.push('\n');
    }

    /// All of it.
    pub fn text(&self) -> &str {
        &self.0
    }

    /// The part with this number, from 1. None if there are fewer.
    pub fn part(&self, number: usize) -> Option<Part<'_>> {
        cut(&self.0, PART_LIMIT, number)
    }
}

fn happened(path: &RepoPath, status: &FileStatus) -> String {
    let path = quoted(path.as_str());
    match status {
        FileStatus::Added => format!("File {path}: added"),
        FileStatus::Deleted => format!("File {path}: deleted"),
        FileStatus::Modified => format!("File {path}: modified"),
        FileStatus::Renamed { from } => {
            format!("File {path}: renamed from {}", quoted(from.as_str()))
        }
    }
}

/// With its own path only if that is not the one of the File it is in.
fn function(change: &FunctionChange, file: &RepoPath) -> String {
    let id = change.id();
    let name = quoted(id.name.as_str());
    let test = if change.is_test() { "test " } else { "" };
    let edit = match change.edit() {
        FunctionEdit::Added => "added",
        FunctionEdit::Removed => "removed",
        FunctionEdit::Signature => "signature changed",
        FunctionEdit::Body => "body changed",
        FunctionEdit::DocOnly => "only its comment changed",
    };
    let at = if id.path == *file {
        String::new()
    } else {
        format!(", at {}", quoted(id.path.as_str()))
    };
    let counts = counts(change.added(), change.removed());
    format!("{test}function {name}, {edit}, {counts}{at}")
}

fn counts(added: LineCount, removed: LineCount) -> String {
    format!("+{} -{}", added.get(), removed.get())
}

fn place(line: Option<LineNumber>) -> String {
    line.map_or(".".to_owned(), |line| line.get().to_string())
}

/// Of the first four it is known only that one side is so. The other can be text that nobody is
/// shown, and Claude has to know that.
const fn no_lines(why: NoHunks) -> &'static str {
    match why {
        NoHunks::Binary => {
            "Its lines are not here: before or after the change it is a binary file."
        }
        NoHunks::TooLarge => "Its lines are not here: before or after the change it is over 2 MB.",
        NoHunks::Link => {
            "Its lines are not here: before or after the change it is a symbolic link."
        }
        NoHunks::Submodule => {
            "Its lines are not here: before or after the change it is a commit of another repository."
        }
        NoHunks::Renamed => "It has no changed lines: it was moved, and its text is the same.",
        NoHunks::Mode => "It has no changed lines: only its mode changed.",
        NoHunks::Empty => "It has no lines: it is empty.",
    }
}

/// A piece of a content.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Part<'a> {
    /// What is in it. All parts together are the content.
    pub text: &'a str,
    /// How many there are.
    pub of: usize,
    /// Whether it goes on with a line of the part before.
    pub starts_inside_a_line: bool,
}

/// Cuts a text into parts of at most this many bytes, counted as JSON writes them, and gives the
/// one with this number, from 1. A part ends with a line, unless the line alone is over the limit.
/// An empty text is one part.
///
/// The limit has to be at least 6, the most that one character takes.
pub fn cut(text: &str, limit: usize, number: usize) -> Option<Part<'_>> {
    let mut found = None;
    let (mut start, mut of) = (0, 0);
    while start < text.len() || of == 0 {
        let rest = text.get(start..)?;
        let part = rest.get(..end_of_part(rest, limit))?;
        of += 1;
        if of == number {
            found = Some((start, part));
        }
        start += part.len();
    }
    let (start, part) = found?;
    Some(Part {
        text: part,
        of,
        starts_inside_a_line: !text.get(..start)?.ends_with('\n') && start > 0,
    })
}

fn end_of_part(rest: &str, limit: usize) -> usize {
    let mut size = 0;
    let mut end_of_line = None;
    for (at, c) in rest.char_indices() {
        size += size_in_json(c);
        // The first is always taken, or there would be no end of parts.
        if size > limit && at > 0 {
            return end_of_line.unwrap_or(at);
        }
        if c == '\n' {
            end_of_line = Some(at + 1);
        }
    }
    rest.len()
}

/// How many bytes `serde_json` writes for it in a string.
fn size_in_json(c: char) -> usize {
    match c {
        '"' | '\\' | '\n' | '\r' | '\t' | '\u{8}' | '\u{c}' => 2,
        '\0'..='\u{1f}' => 6,
        _ => c.len_utf8(),
    }
}

/// As a JSON string, so that a newline in it ends no record and a quote not the text.
pub(crate) fn quoted(text: &str) -> String {
    let mut quoted = String::from('"');
    for c in text.chars() {
        match c {
            '"' | '\\' => quoted.extend(['\\', c]),
            '\n' => quoted.push_str("\\n"),
            '\r' => quoted.push_str("\\r"),
            '\t' => quoted.push_str("\\t"),
            // Writing to a text doesn't fail.
            c if c.is_control() => drop(write!(quoted, "\\u{:04x}", u32::from(c))),
            c => quoted.push(c),
        }
    }
    quoted.push('"');
    quoted
}
