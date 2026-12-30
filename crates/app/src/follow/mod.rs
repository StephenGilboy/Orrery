//! Following what goes into a Function, one press at a time (D-184): where you are on its way and what
//! the card says there. It knows neither the map nor the diff.

pub mod below;
mod card;
pub mod code;
pub mod inputs;
pub mod route;
mod walk;

use egui::epaint::text::ByteRangeExt as _;
use egui::text::LayoutJob;
use egui::{Color32, Ui};
use service::api::RepoPath;

use crate::panels::letters::Letters;

pub use card::{Card, Piece, Row};
pub use walk::{Main, NoStop, Walk};

/// Adds a text from the code to a line in the font of these letters.
fn add_code(ui: &Ui, names: &mut Letters, job: &mut LayoutJob, text: &str, color: Color32) {
    let its = names.drawn(ui, text, color);
    for section in its.sections {
        let part = section.byte_range.slice(&its.text);
        job.append(part, section.leading_space, section.format);
    }
}

/// The name of a File without its folders.
fn file_name(path: &RepoPath) -> &str {
    let path = path.as_str();
    path.rsplit('/').next().unwrap_or(path)
}
