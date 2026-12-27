//! What the map says in words of our own (D-149). `development/design/pull-request-view.md` lists
//! them.

use service::world::LeftOut;

use super::names::LETTERS;
use super::things::Stands;
use crate::panels::letters::told;

/// Where you are: in the System, and in these things.
pub(super) fn way(system: &str, things: impl Iterator<Item = String>) -> String {
    let things = things.map(|name| format!(" › {}", start(&name)));
    format!("You are in {}{}", start(system), things.collect::<String>())
}

/// The start of a name, with the number of each character that can't be seen (D-95).
fn start(name: &str) -> String {
    let mut letters = name.chars();
    let start: String = letters.by_ref().take(LETTERS).collect();
    let end = if letters.next().is_some() { "…" } else { "" };
    format!("{}{end}", told(&start))
}

/// The line on a floor with nothing on it: that of the System, or the one in this thing. It says
/// what is drawn and never that there is nothing, since not every language is read (D-112).
pub(super) fn on_empty(floor: Option<Stands<'_>>) -> String {
    match floor {
        None => "Nothing to show".to_owned(),
        Some(Stands::Group(group)) => {
            let LeftOut {
                tests,
                without_functions: others,
            } = group.left_out;
            let left_out = match (tests, others) {
                (0, 0) => None,
                (_, 0) => Some(files(tests, "", " of tests")),
                (0, _) => Some(files(others, "", "")),
                _ => {
                    let tests = files(tests, "", " of tests");
                    Some(format!("{tests} and {}", files(others, "other ", "")))
                }
            };
            not_drawn("files", left_out)
        }
        Some(Stands::File(file)) => {
            let left_out = match file.tests_left_out {
                0 => None,
                1 => Some("1 test".to_owned()),
                count => Some(format!("{count} tests")),
            };
            not_drawn("functions", left_out)
        }
        Some(Stands::Function(_)) => "Nothing here yet".to_owned(),
    }
}

fn not_drawn(what: &str, left_out: Option<String>) -> String {
    let left_out = left_out.map(|them| format!(": {them} didn't change"));
    format!("No {what} drawn here{}", left_out.unwrap_or_default())
}

fn files(count: usize, before: &str, after: &str) -> String {
    let files = if count == 1 { "file" } else { "files" };
    format!("{count} {before}{files}{after}")
}
