//! What the map says of a Block in words, below the map and in the accessibility tree. They are
//! listed in `development/design/pull-request-view.md`.

use service::map::{Block, BlockState, FunctionEdit, Kind, Kinds, PackageState, PlateName};

use super::marks;

/// Said when no Block is selected.
pub(super) const NOTHING: &str = "Nothing is selected";

/// The name of a Plate, and that nothing is on it if so. That of the Functions has the languages
/// that are read, since a function in another one isn't there (D-112).
pub(super) fn plate(name: PlateName, is_empty: bool) -> String {
    match (name, is_empty) {
        (PlateName::Functions, false) => "Functions in Rust and TypeScript".to_owned(),
        (PlateName::Functions, true) => "Functions in Rust and TypeScript: none changed".to_owned(),
        (_, false) => name.to_string(),
        (_, true) => format!("{name}: none"),
    }
}

/// The full name of a Block and its state, such as `claims_for_routed, body changed, hidden`.
pub(super) fn name_and_state(block: &Block, is_of_the_step: bool, is_hidden: bool) -> String {
    let name = marks::as_numbers(block.label.full());
    let state = state(block.state);
    let step = if is_of_the_step { ", in this step" } else { "" };
    let hidden = if is_hidden { ", hidden" } else { "" };
    format!("{name}, {state}{hidden}{step}")
}

fn state(state: BlockState) -> String {
    let changed_or_removed = |is_removed| if is_removed { "removed" } else { "changed" };
    match state {
        BlockState::Package(PackageState::Untouched) => "untouched".to_owned(),
        BlockState::Package(PackageState::Changed(of)) => format!("changed: {}", kinds(of)),
        BlockState::Package(PackageState::Removed(of)) => format!("removed: {}", kinds(of)),
        BlockState::File {
            kind: of,
            is_removed,
        } => {
            format!("{}: {}", changed_or_removed(is_removed), kind(of))
        }
        BlockState::Function { edit, is_test } => {
            let test = if is_test { ", test" } else { "" };
            format!("{}{test}", edited(edit))
        }
    }
}

fn kinds(of: Kinds) -> String {
    of.iter().map(kind).collect::<Vec<_>>().join(", ")
}

fn kind(of: Kind) -> &'static str {
    match of {
        Kind::Code => "code",
        Kind::Tests => "tests",
        Kind::PaperTrail => "paper trail",
    }
}

/// What happened to a Function. The diff says it in the same words.
pub(crate) fn edited(edit: FunctionEdit) -> &'static str {
    match edit {
        FunctionEdit::Added => "added",
        FunctionEdit::Removed => "removed",
        FunctionEdit::Signature => "signature changed",
        FunctionEdit::Body => "body changed",
        FunctionEdit::DocOnly => "doc comment changed",
    }
}
