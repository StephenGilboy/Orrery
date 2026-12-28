//! What the map says in words of our own (D-149). `development/design/pull-request-view.md` lists
//! them.

use service::api::StepNumber;
use service::api::queries::Side;
use service::map::FunctionEdit;
use service::world::{Changed, GroupKind, Kind, LeftOut, Presence};

use super::names::LETTERS;
use super::parts::Inside;
use super::pins::{Look, Pins};
use super::things::Stands;
use crate::look::words::{after_a_name, function};
use crate::panels::letters::told;

/// Of a thing that the shown Commit lacks.
pub(super) const NOT_HERE: &str = "not in this version";

/// Where you are: in the System, and in these things. The last one may be lacking.
pub(super) fn way(system: &str, things: impl Iterator<Item = String>, is_lacking: bool) -> String {
    let things = things.map(|name| format!(" › {}", start(&name)));
    let mut way = format!("You are in {}{}", start(system), things.collect::<String>());
    if is_lacking {
        way = format!("{way}, {NOT_HERE}");
    }
    way
}

/// What a reader hears of a thing: what it is, what happened to it, and what else others see on the
/// map with this Commit shown.
pub(super) fn thing(stands: Stands<'_>, side: Side, pins: &Pins<'_>) -> String {
    let Line { kind, rest } = heard(stands, side, pins);
    format!("{kind}{rest}")
}

/// The words for a thing in two parts, since the second can lose its start where there is no room.
pub(super) struct Line {
    /// What it is, with the space after that.
    pub(super) kind: String,
    /// Its name and all that is said of it.
    pub(super) rest: String,
}

/// What a line says when it names the System.
pub(super) fn system(name: &str) -> Line {
    Line {
        kind: String::new(),
        rest: format!("{}, the whole system", start(name)),
    }
}

/// The same words as those of [`thing`], and what in it isn't drawn.
pub(super) fn line(stands: Stands<'_>, side: Side, pins: &Pins<'_>) -> Line {
    let mut line = heard(stands, side, pins);
    if let Some((them, count)) = left_out(stands) {
        let are = if count == 1 { "isn't" } else { "aren't" };
        line.rest += &format!(", {them} didn't change and {are} drawn");
    }
    line
}

fn heard(stands: Stands<'_>, side: Side, pins: &Pins<'_>) -> Line {
    let thing = stands.thing();
    let (kind, name) = kind_and_name(stands);
    let mut parts = vec![name];
    parts.extend(what_happened(stands));
    parts.extend(match pins.look(&thing.id, &thing.steps) {
        Look::Other => steps(&thing.steps),
        Look::Current | Look::LeftOut => Some("in this step".to_owned()),
    });
    if pins.look(&thing.id, &thing.steps) == Look::LeftOut {
        parts.push("folded".to_owned());
    }
    if stands.is_lacking(side) {
        parts.push(NOT_HERE.to_owned());
    }
    Line {
        kind: kind.map(|kind| format!("{kind} ")).unwrap_or_default(),
        rest: parts.join(", "),
    }
}

/// The kind says as much as the name of the shared packages and the root do.
fn kind_and_name(stands: Stands<'_>) -> (Option<&'static str>, String) {
    let (kind, name) = match stands {
        Stands::Group(group) => match group.kind {
            GroupKind::Application => ("application", group.name.as_str()),
            GroupKind::Library => ("library", group.name.as_str()),
            GroupKind::Alone => ("package", group.name.as_str()),
            GroupKind::Shared => return (None, "shared packages".to_owned()),
            GroupKind::Root => return (None, "root".to_owned()),
        },
        Stands::File(file) => {
            let kind = match file.kind {
                Kind::Code => "file of code",
                Kind::Tests => "file of tests",
                Kind::PaperTrail => "document",
            };
            (kind, file.path.as_str())
        }
        Stands::Function(function) => {
            let kind = if function.is_test { "test" } else { "function" };
            (kind, function.name.as_str())
        }
    };
    (Some(kind), start(name))
}

/// None if nothing did, or if nobody can say what: of a File that is no longer text only the base
/// has the Functions (D-140).
fn what_happened(stands: Stands<'_>) -> Option<String> {
    let thing = stands.thing();
    let is_group = matches!(stands, Stands::Group(_));
    let words = match (thing.presence, thing.changed) {
        (Presence::OnlyBase | Presence::OnlyHead, Changed::Nothing) if !is_group => return None,
        (Presence::OnlyHead, _) => "new",
        (Presence::OnlyBase, _) => "removed",
        (Presence::InBoth, Changed::Nothing) => return None,
        (Presence::InBoth, Changed::Code) if !is_group => {
            return Some(after_a_name(function(FunctionEdit::Body)));
        }
        (Presence::InBoth, _) => match stands {
            Stands::Function(it) if !it.is_test => {
                return Some(after_a_name(function(FunctionEdit::DocOnly)));
            }
            _ => "changed",
        },
    };
    Some(words.to_owned())
}

/// The Steps that you aren't in. None if there are none.
fn steps(steps: &[StepNumber]) -> Option<String> {
    let numbers: Vec<_> = steps.iter().map(ToString::to_string).collect();
    match numbers.as_slice() {
        [] => None,
        [one] => Some(format!("in step {one}")),
        [first @ .., last] => Some(format!("in steps {} and {last}", first.join(", "))),
    }
}

/// The start of a name, with the number of each character that can't be seen (D-95).
pub(super) fn start(name: &str) -> String {
    let mut letters = name.chars();
    let start: String = letters.by_ref().take(LETTERS).collect();
    let end = if letters.next().is_some() { "…" } else { "" };
    format!("{}{end}", told(&start))
}

/// The line on a floor with nothing on it: that of the System, or the one in this thing. It says
/// what is drawn and never that there is nothing, since not every language is read (D-112). `inside` has
/// the steps of a Function, once they are known (D-175).
pub(super) fn on_empty(floor: Option<Stands<'_>>, inside: Option<&Inside>, side: Side) -> String {
    match floor {
        None => "Nothing to show".to_owned(),
        Some(stands @ Stands::Group(_)) => not_drawn("files", stands),
        Some(stands @ Stands::File(_)) => not_drawn("functions", stands),
        Some(Stands::Function(_)) => match inside {
            None => "Nothing here yet",
            Some(inside) if inside.is_missing(side) => "The steps in this version can't be shown",
            Some(_) => "No steps to show here",
        }
        .to_owned(),
    }
}

fn not_drawn(what: &str, stands: Stands<'_>) -> String {
    let left_out = left_out(stands).map(|(them, _)| format!(": {them} didn't change"));
    format!("No {what} drawn here{}", left_out.unwrap_or_default())
}

/// What isn't drawn in a group or a File since nothing in it changed, and how much that is. None
/// if everything is there.
fn left_out(stands: Stands<'_>) -> Option<(String, usize)> {
    match stands {
        Stands::Group(group) => {
            let LeftOut {
                tests,
                without_functions: others,
            } = group.left_out;
            let them = match (tests, others) {
                (0, 0) => return None,
                (_, 0) => files(tests, "", " of tests"),
                (0, _) => files(others, "", ""),
                _ => {
                    let tests = files(tests, "", " of tests");
                    format!("{tests} and {}", files(others, "other ", ""))
                }
            };
            Some((them, tests + others))
        }
        Stands::File(file) => match file.tests_left_out {
            0 => None,
            1 => Some(("1 test".to_owned(), 1)),
            count => Some((format!("{count} tests"), count)),
        },
        Stands::Function(_) => None,
    }
}

fn files(count: usize, before: &str, after: &str) -> String {
    let files = if count == 1 { "file" } else { "files" };
    format!("{count} {before}{files}{after}")
}
