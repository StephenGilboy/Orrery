//! The text from the Repository in an answer, and the parts it is given in (D-99).

use std::fmt::Write;

use service::api::inside::{Leaves, NotOpened};
use service::api::queries::Side;
use service::api::{
    FileStatus, FunctionChange, LineCount, LineNumber, NoHunks, Package, PackageKind, PackageRoot,
    RepoPath,
};
use service::map::FunctionEdit;
use service::socket::{
    Change, ChangedAnswer, CutText, ExplanationOrWhy, FileLines, FileOfStep, FunctionSourceAnswer,
    FunctionSteps, FunctionStepsAnswer, InputOfFunction, Line, Mark, PullRequestAnswer, StepAnswer,
    StepOfFunction, StepsAnswer, StepsOrWhy, UsedByStep, WayOfStep, WhatItCalls, WhatItDoes,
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

    /// A Function with a record for each input, each step and each way of a step, and last the
    /// Functions that its explanation names. These are last because a new explanation can name
    /// others, and then no part before them moves. Nothing of what the explanation says is in it.
    pub fn of_function_steps(answer: &FunctionStepsAnswer) -> Self {
        let mut content = Self::default();
        let function = &answer.function;
        let (name, path) = (
            quoted(function.name.as_str()),
            quoted(function.path.as_str()),
        );
        let version = match answer.side {
            Side::Base => "removed, as it was before",
            Side::Head => "as it is after the change",
        };
        content.record(&format!("Function {name} in {path}, {version}"));
        match &answer.inside {
            StepsOrWhy::Opened(steps) => content.steps(steps),
            StepsOrWhy::NotOpened(why) => content.record(no_steps(*why)),
        }
        if let ExplanationOrWhy::Whole(explanation) = &answer.explanation {
            for (at, named) in (1..).zip(&explanation.named) {
                let (name, path) = (quoted(named.name.as_str()), quoted(named.path.as_str()));
                content.record(&format!("Named {at}: {name} in {path}"));
            }
        }
        content
    }

    fn steps(&mut self, steps: &FunctionSteps) {
        for input in &steps.inputs {
            let InputOfFunction {
                number,
                name,
                written_type,
            } = input;
            let written = written_type.as_ref().map_or(String::new(), |written| {
                format!(", type {}", cut_text(written))
            });
            self.record(&format!("Input {number}: {}{written}", cut_text(name)));
        }
        self.left_out(steps.inputs_left_out, "inputs");
        if let Some(gives) = &steps.gives {
            self.record(&format!("Gives {}", cut_text(gives)));
        }
        for step in &steps.steps {
            self.record(&one_step(step));
            for (at, way) in (1..).zip(&step.ways) {
                let WayOfStep { answer, leaves } = way;
                let leaves =
                    leaves.map_or(String::new(), |leaves| format!(", {}", to_where(leaves)));
                self.record(&format!(
                    "Way {at} of step {}: {}{leaves}",
                    step.number,
                    cut_text(answer)
                ));
            }
            self.left_out(step.ways_left_out, &format!("ways of step {}", step.number));
        }
    }

    fn left_out(&mut self, count: usize, what: &str) {
        if count > 0 {
            self.record(&format!("Not listed: {count} more {what}"));
        }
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

fn one_step(step: &StepOfFunction) -> String {
    let within = step.within.map_or(String::new(), |within| {
        let way = within
            .way
            .map_or(String::new(), |way| format!("way {way} of "));
        format!(" in {way}step {}", within.step)
    });
    let does = match step.does {
        WhatItDoes::Decision => "decision",
        WhatItDoes::Filter => "filter",
        WhatItDoes::ListCall => "list call",
        WhatItDoes::Loop => "loop",
        WhatItDoes::Reduce => "reduce",
        WhatItDoes::Action => "action",
    };
    let lines = match (step.first.get(), step.last.get()) {
        (first, last) if first == last => format!("line {first}"),
        (first, last) => format!("lines {first} to {last}"),
    };
    let mut record = format!(
        "Step {}{within}: {does} {}, {lines}",
        step.number,
        cut_text(&step.name)
    );
    if let Some(bound_to) = &step.bound_to {
        record.push_str(&format!(", kept as {}", cut_text(bound_to)));
    }
    if let Some(leaves) = step.may_leave {
        record.push_str(&format!(", may leave {}", to_where(leaves)));
    }
    for (at, used) in step.uses.iter().enumerate() {
        let before = if at == 0 { "uses " } else { "" };
        let used = match used {
            UsedByStep::Input(number) => format!("input {number}"),
            UsedByStep::Step(number) => format!("step {number}"),
        };
        record.push_str(&format!(", {before}{used}"));
    }
    if step.uses_left_out > 0 {
        record.push_str(&format!(" and {} more", step.uses_left_out));
    }
    match &step.calls {
        None => {}
        Some(WhatItCalls::InThisFunction) => record.push_str(", calls a function inside this one"),
        Some(WhatItCalls::InThisFile(name)) => {
            record.push_str(&format!(", calls {} in this file", quoted(name.as_str())));
        }
        Some(WhatItCalls::Imported) => record.push_str(", calls something imported"),
        Some(WhatItCalls::NotKnown) => {
            record.push_str(", calls something, and nobody knows where it is");
        }
    }
    record
}

const fn to_where(leaves: Leaves) -> &'static str {
    match leaves {
        Leaves::Call => "to the end of the call",
        Leaves::Callback => "to the end of the closure",
        Leaves::Round => "to the next round",
        Leaves::Loop => "to behind the loop",
        Leaves::Switch => "to behind the switch",
        Leaves::Block => "to behind the block",
        Leaves::Catch => "to the catch",
    }
}

const fn no_steps(why: NotOpened) -> &'static str {
    match why {
        NotOpened::NoSuchFunction => "It has no steps here: its file has no such function.",
        NotOpened::NoBody => "It has no steps: it has no body.",
        NotOpened::NotUnderstood => "It has no steps here: its code can't be understood.",
        NotOpened::TooManySteps => "It has no steps here: it has more than 2,000.",
        NotOpened::TooDeep => "It has no steps here: they stand in each other too deep.",
        NotOpened::TooMuchUsed => "It has no steps here: they use too much of each other.",
    }
}

/// In quotes, and behind them how much is missing. Claude has to give a name back without that.
fn cut_text(text: &CutText) -> String {
    let shown = quoted(&text.text);
    match text.left_out {
        0 => shown,
        1 => format!("{shown} (and 1 character more)"),
        more => format!("{shown} (and {more} characters more)"),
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
