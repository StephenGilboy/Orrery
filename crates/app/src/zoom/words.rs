//! What the map says in words of our own (D-149). `development/design/pull-request-view.md` lists
//! them.

use service::api::StepNumber;
use service::api::inside::{
    CanEnd, Change, Inside as Opened, Leaves, NotOpened, OpenFunctionError, Sides,
};
use service::api::queries::Side;
use service::map::FunctionEdit;
use service::open::{CameFrom, OriginKind};
use service::world::{Changed, GroupKind, Kind, LeftOut, Presence};

use super::names::LETTERS;
use super::parts::{Band, BandOf, CallTo, Floor, Inside, Kind as KindOfPart, Part, Sign, Steps};
use super::pins::{Look, Pins};
use super::things::{Map, Stands};
use crate::look::words::{after_a_name, can_end, from, function};
use crate::panels::letters::told;

/// Of a thing that the shown Commit lacks.
pub(super) const NOT_HERE: &str = "not in this version";

/// Where you are: in the System, and in these things. The last one may be lacking. `inside` is what is
/// known of the steps of the Function that you are in, if you are in one.
pub(super) fn way(
    system: &str,
    things: impl Iterator<Item = String>,
    is_lacking: bool,
    inside: Option<&Inside>,
    is_in_step: bool,
    side: Side,
) -> String {
    let things = things.map(|name| format!(" › {}", start(&name)));
    let mut way = format!("You are in {}{}", start(system), things.collect::<String>());
    if is_lacking {
        way = format!("{way}, {NOT_HERE}");
    }
    if is_in_step {
        // What isn't drawn on the floor of the Function is no matter of this one.
        way + in_part(inside)
    } else {
        way + &of_steps(inside, side)
    }
}

/// That nobody knows what changed.
fn in_part(inside: Option<&Inside>) -> &'static str {
    match inside {
        Some(inside) if inside.is_read_in_part() => {
            ", only one version can be shown, so changes aren't marked"
        }
        _ => "",
    }
}

/// What has to be said of a Function with these steps, behind its own words: that nobody knows what
/// changed, that something changed which isn't drawn (D-176), and how much of what goes in isn't
/// shown (D-175).
fn of_steps(inside: Option<&Inside>, side: Side) -> String {
    let Some(inside) = inside.filter(|inside| !inside.is_missing(side)) else {
        return String::new();
    };
    let mut words = in_part(Some(inside)).to_owned();
    if inside.hides_a_change {
        words += ", something that isn't drawn here changed";
    }
    let shown = inside.inputs_in_place();
    if inside.inputs > shown {
        let [shown, all] = [shown, inside.inputs].map(count);
        words += &format!(", {shown} of {all} inputs shown");
        if inside.hides_a_changed_input {
            words += ", and another one changed";
        }
    }
    words
}

/// The words for the part with this number: what it is, its name, and what happened to it (D-175).
pub(super) fn part(floor: &Floor, number: usize, side: Side) -> Option<Line> {
    let part = floor.parts.get(number)?;
    let mut parts = vec![start(&part.whole(side, LETTERS))];
    parts.extend(signs(part).into_iter().map(str::to_owned));
    parts.extend(part.calls(side).map(|it| call_to(it).to_owned()));
    parts.extend(part.ends(side).map(|it| can_end(it).to_owned()));
    if part.is_lacking(side) {
        parts.push(NOT_HERE.to_owned());
    }
    let [shown, all] = floor.lines(side, number);
    if all > shown {
        let [shown, all] = [shown, all].map(count);
        parts.push(format!("{shown} of {all} lines shown"));
    }
    let kind = match part.kind {
        KindOfPart::GoesIn => "goes in",
        KindOfPart::ComesOut => "comes out",
        KindOfPart::Step => "step",
        KindOfPart::Decision => "decision",
        KindOfPart::Filter => "filter step",
        KindOfPart::Map => "map step",
        KindOfPart::Loop => "loop",
        KindOfPart::Reduce => "reduce step",
    };
    Some(Line {
        kind: format!("{kind} "),
        rest: parts.join(", "),
    })
}

/// Where the code is that a step calls (D-186).
pub(super) fn call_to(call: CallTo) -> &'static str {
    match call {
        CallTo::SameFunction => "in this function",
        CallTo::SameFile => "in this file",
        CallTo::Imported => "imported",
        CallTo::NotKnown => "a call",
    }
}

/// What a colour or a sign stands for, in the key below the map (D-203).
pub(super) fn sign(of: Sign) -> &'static str {
    match of {
        Sign::CallsThisFile => "calls code in this file",
        Sign::CallsElsewhere => "calls other code, or Orrery doesn't know where",
        Sign::CanEnd(CanEnd::Here) => "the call can end here",
        Sign::CanEnd(CanEnd::Inside) => "it can end inside",
    }
}

/// What else there is to say of a band.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Also {
    pub(super) words: String,
    /// Whether it is said of a change.
    pub(super) is_change: bool,
}

/// The words for a way that leaves (D-184).
fn leaving(leaves: Leaves) -> &'static str {
    match leaves {
        Leaves::Call => "ends the call",
        Leaves::Callback => "ends this callback",
        Leaves::Round => "goes on with the next round",
        Leaves::Loop => "leaves the loop",
        Leaves::Switch => "leaves the switch",
        Leaves::Block => "leaves this block",
        Leaves::Catch => "goes to the catch",
    }
}

/// What a band is for, and what else there is to say of it in this Commit, or in the other if this one
/// lacks it (D-177).
pub(super) fn band(band: &Band, side: Side) -> (String, Option<Also>) {
    let says = |words: &str| {
        Some(Also {
            words: words.to_owned(),
            is_change: false,
        })
    };
    let changed = |words: String| {
        Some(Also {
            words,
            is_change: true,
        })
    };
    match &band.of {
        BandOf::Asked => ("first".to_owned(), None),
        BandOf::Way {
            answer,
            change,
            leaves: [base, head],
        } => {
            let is_new = *change == Change::Changed && side == Side::Head;
            let [now, before] = match (change, side) {
                (Change::Changed, Side::Base) => [*base, None],
                (Change::Changed, Side::Head) => [*head, *base],
                // Both have the same, or only one of them has it.
                _ => [base.or(*head), None],
            };
            let more = match (now.map(leaving), before.map(leaving)) {
                (Some(words), _) if is_new => changed(format!("now {words}")),
                (None, Some(words)) => changed(format!("no longer {words}")),
                (Some(words), _) => says(words),
                (None, None) if band.parts.is_empty() => says("no steps"),
                (None, None) => None,
            };
            (start(&answer.shown()), more)
        }
        BandOf::More { ways, is_changed } => {
            // It stands for two at least.
            let more = changed("something in them changed".to_owned()).filter(|_| *is_changed);
            (format!("{} more", count(*ways)), more)
        }
    }
}

/// What a reader hears of a band, before what stands on it.
pub(super) fn told_band(it: &Band, side: Side) -> String {
    let (name, more) = band(it, side);
    let (name, change) = match &it.of {
        BandOf::Asked => (format!("{name}, before it decides"), Change::Same),
        BandOf::Way { change, .. } => (format!("way {name}"), *change),
        BandOf::More { .. } => (format!("{name} ways"), Change::Same),
    };
    let mut parts = vec![name];
    parts.extend(more.map(|more| more.words));
    parts.extend(what_became(change).map(str::to_owned));
    if it.is_lacking(side) {
        parts.push(NOT_HERE.to_owned());
    }
    parts.join(", ")
}

fn what_became(change: Change) -> Option<&'static str> {
    match change {
        Change::Same => None,
        Change::Changed => Some("changed"),
        Change::OnlyBase => Some("removed"),
        Change::OnlyHead => Some("new"),
    }
}

/// What the outline and the pin of a part say.
fn signs(part: &Part) -> Vec<&'static str> {
    let mut signs = vec![];
    signs.extend(what_became(part.change));
    signs.extend(part.is_changed_within.then_some("something in it changed"));
    signs.extend(part.is_changed_in_use.then_some("what it uses changed"));
    signs
}

/// A number with a comma before each three digits.
fn count(number: usize) -> String {
    let digits = number.to_string();
    let mut words = String::new();
    for (at, digit) in digits.char_indices() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            words.push(',');
        }
        words.push(digit);
    }
    words
}

/// What a reader hears of a thing: what it is, what happened to it, and what else others see on the
/// map with this Commit shown.
pub(super) fn thing(map: Map<'_>, stands: Stands<'_>, pins: &Pins<'_>) -> String {
    let Line { kind, rest } = heard(map, stands, pins);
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
pub(super) fn line(map: Map<'_>, stands: Stands<'_>, pins: &Pins<'_>) -> Line {
    let mut line = heard(map, stands, pins);
    if let Some((them, count)) = left_out(stands) {
        let are = if count == 1 { "isn't" } else { "aren't" };
        line.rest += &format!(", {them} didn't change and {are} drawn");
    }
    line.rest += &of_steps(map.insides.get(&stands.thing().id), map.side);
    line
}

fn heard(map: Map<'_>, stands: Stands<'_>, pins: &Pins<'_>) -> Line {
    let thing = stands.thing();
    let (kind, name) = kind_and_name(map, stands);
    let mut parts = vec![name];
    parts.extend(where_from(map, stands).or_else(|| what_happened(stands)));
    parts.extend(match pins.look(&thing.id, &thing.steps) {
        Look::Other => steps(&thing.steps),
        Look::Current | Look::LeftOut => Some("in this step".to_owned()),
    });
    if pins.look(&thing.id, &thing.steps) == Look::LeftOut {
        parts.push("folded".to_owned());
    }
    if map.lacks(stands) {
        parts.push(NOT_HERE.to_owned());
    }
    Line {
        kind: kind.map(|kind| format!("{kind} ")).unwrap_or_default(),
        rest: parts.join(", "),
    }
}

/// The kind says as much as the name of the shared packages and the root do.
fn kind_and_name(map: Map<'_>, stands: Stands<'_>) -> (Option<&'static str>, String) {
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
            (kind, map.name_of(function))
        }
    };
    (Some(kind), start(name))
}

/// Of a new Function that came from another: which one that is, or which one it is now while it is
/// shown as that other one (D-206).
fn where_from(map: Map<'_>, stands: Stands<'_>) -> Option<String> {
    let CameFrom { function, kind } = map.came_from(stands)?;
    let Stands::Function(new) = stands else {
        return None;
    };
    let now = || start(new.name.as_str());
    Some(match (map.shown_as(stands), kind) {
        (None, _) => format!("{} {}", from(*kind), start(function.name.as_str())),
        (Some(_), OriginKind::Moved) => format!("moved to {}", now()),
        (Some(_), OriginKind::Copied) => format!("most of its code is in {} too", now()),
    })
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
    let kept = up_to(name, LETTERS);
    // Nearly every name is so, and a reader can be told of thousands in each frame.
    let is_plain = |letter: u8| letter == b' ' || letter.is_ascii_graphic();
    let mut start = if kept.bytes().all(is_plain) {
        kept.to_owned()
    } else {
        told(kept)
    };
    if kept.len() < name.len() {
        start.push('…');
    }
    start
}

/// The first characters of a text, at most so many.
pub(super) fn up_to(text: &str, most: usize) -> &str {
    // Counting them one by one takes long for thousands of texts in each frame.
    if let Some(start) = text.get(..most).filter(|start| start.is_ascii()) {
        return start;
    }
    let end = text.char_indices().nth(most).map(|(at, _)| at);
    end.and_then(|end| text.get(..end)).unwrap_or(text)
}

/// The line on a floor with nothing on it: that of the System, or the one in this thing. It says
/// what is drawn and never that there is nothing, since not every language is read (D-112). `steps` is
/// what is known of those of a Function (D-175, D-176).
pub(super) fn on_empty(floor: Option<Stands<'_>>, steps: Option<&Steps>, side: Side) -> String {
    match floor {
        None => "Nothing to show".to_owned(),
        Some(stands @ Stands::Group(_)) => not_drawn("files", stands),
        Some(stands @ Stands::File(_)) => not_drawn("functions", stands),
        Some(Stands::Function(_)) => match steps {
            None => "Nothing here yet".to_owned(),
            Some(Steps::Awaited) => "Reading the steps".to_owned(),
            Some(Steps::Known(inside)) => match inside.why_missing(side) {
                Some(reason) => {
                    let why = not_opened(reason);
                    format!("The steps in this version can't be shown. {why}.")
                }
                None => "No steps to show here".to_owned(),
            },
            Some(Steps::Refused(reasons)) => not_opened(reason_of(reasons, side)),
            Some(Steps::Failed(error)) => {
                let why = match error {
                    OpenFunctionError::NoThread => {
                        "your computer can't do one more thing at once right now".to_owned()
                    }
                    OpenFunctionError::UnknownFunction(_) => {
                        "neither version has this function".to_owned()
                    }
                    OpenFunctionError::NotOpen => "no pull request is open".to_owned(),
                    OpenFunctionError::Repo(error) => error.to_string(),
                };
                format!("The steps can't be read: {why}")
            }
        },
    }
}

/// The reason in the Commit on this side, or in the other if this one lacks the Function.
fn reason_of(reasons: &Sides<NotOpened>, side: Side) -> NotOpened {
    match (reasons, side) {
        (Sides::Base(reason) | Sides::Head(reason), _)
        | (Sides::Both { base: reason, .. }, Side::Base)
        | (Sides::Both { head: reason, .. }, Side::Head) => *reason,
    }
}

/// Why a Function has no steps that could be shown (D-176).
fn not_opened(reason: NotOpened) -> String {
    match reason {
        NotOpened::NoSuchFunction => "Orrery can't find this function in its file".to_owned(),
        NotOpened::NoBody => "This function is only declared, so it has no steps".to_owned(),
        NotOpened::NotUnderstood => "Orrery can't make sense of this function's code".to_owned(),
        NotOpened::TooManySteps => {
            let most = count(Opened::MOST_STEPS);
            format!("This function has more than {most} steps, which is too many to show")
        }
        NotOpened::TooDeep => {
            let most = Opened::DEEPEST;
            format!("This function has steps more than {most} deep, which is too deep to show")
        }
        NotOpened::TooMuchUsed => {
            "The steps of this function use more than Orrery can follow".to_owned()
        }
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
