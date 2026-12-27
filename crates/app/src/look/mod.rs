//! Fonts and colours: the one table of both, from `development/design/pull-request-view.md`.

pub mod pictures;
pub(crate) mod words;

use std::sync::Arc;

use egui::{Color32, FontData, FontDefinitions, FontFamily, FontId};

/// Text on a light pane.
pub const TEXT: Color32 = Color32::from_rgb(0x0E, 0x1A, 0x2B);
/// Less important text on a light pane.
pub const SECONDARY_TEXT: Color32 = Color32::from_rgb(0x4A, 0x55, 0x65);
/// The background of a pane.
pub const PANE: Color32 = Color32::WHITE;
/// The background of a tile on a pane.
pub const TILE: Color32 = Color32::from_rgb(0xF3, 0xF5, 0xF7);
/// Behind the code in an explanation, which stands on a tile.
pub const CODE: Color32 = Color32::from_rgb(0xE3, 0xE8, 0xEE);
/// The main button of a pane.
pub const MAIN_BUTTON: Color32 = Color32::from_rgb(0xB9, 0x3F, 0x0B);
/// Behind the current Step in the list.
pub const CURRENT_STEP: Color32 = Color32::from_rgb(0xFD, 0xEB, 0xDD);
/// The part of the progress bar that is done.
pub const DONE: Color32 = Color32::from_rgb(0xD9, 0x48, 0x0F);

/// Behind the map.
pub const MAP: Color32 = Color32::from_rgb(0x0E, 0x1A, 0x2B);
/// The sheet of a Plate.
pub const SHEET: Color32 = Color32::from_rgb(0x16, 0x26, 0x3B);
/// The edge of a sheet.
pub const SHEET_EDGE: Color32 = Color32::from_rgb(0x3A, 0x53, 0x75);
/// The top of a Block whose code changed.
pub const CHANGED: Color32 = Color32::from_rgb(0xFF, 0xB9, 0x8A);
/// The outline of a Block whose code changed.
pub const CHANGED_EDGE: Color32 = Color32::from_rgb(0xFF, 0x8A, 0x3D);
/// The top of any other Block.
pub const UNTOUCHED: Color32 = Color32::from_rgb(0x4C, 0x62, 0x7F);
/// The top of a Block whose change is folded.
pub const FOLDED: Color32 = Color32::from_rgb(0x33, 0x44, 0x5C);
/// The dotted outline of one.
pub const FOLDED_EDGE: Color32 = Color32::from_rgb(0x7F, 0x91, 0xA8);
/// Its text.
pub const FOLDED_TEXT: Color32 = Color32::from_rgb(0xC6, 0xD0, 0xDC);
/// Text on the map, but for a Block whose code changed or whose change is folded.
pub const ON_MAP: Color32 = Color32::from_rgb(0xE8, 0xEE, 0xF6);
/// The line around the selected Block.
pub const SELECTED: Color32 = Color32::WHITE;
/// The broken outline of tests, of paper trail and of what was removed.
pub const BROKEN_EDGE: Color32 = Color32::from_rgb(0xDC, 0xE5, 0xF0);

/// Behind an added line of the diff.
pub const ADDED: Color32 = Color32::from_rgb(0xDD, 0xF0, 0xE4);
/// The text of an added line.
pub const ADDED_TEXT: Color32 = Color32::from_rgb(0x0C, 0x5A, 0x2A);
/// Behind a removed line.
pub const REMOVED: Color32 = Color32::from_rgb(0xFB, 0xE3, 0xDF);
/// The text of a removed line.
pub const REMOVED_TEXT: Color32 = Color32::from_rgb(0x8A, 0x1C, 0x0E);

/// The page of a File.
pub const FILE: Color32 = Color32::from_rgb(0xD6, 0xE0, 0xEC);
/// Its folded corner.
pub const FILE_CORNER: Color32 = Color32::from_rgb(0x9A, 0xA1, 0xAA);
/// The block of a Function.
pub const FUNCTION: Color32 = Color32::from_rgb(0x2A, 0x9D, 0x8F);

const TITLES: &str = "titles";
const SEMIBOLD: &str = "semibold";

/// The fonts: Inter for text, in two weights, JetBrains Mono for code and Space Grotesk for titles.
pub fn fonts() -> FontDefinitions {
    let files: [(&str, &[u8]); 4] = [
        (
            "Inter",
            include_bytes!("../../assets/fonts/Inter-Regular.ttf"),
        ),
        (
            "Inter SemiBold",
            include_bytes!("../../assets/fonts/Inter-SemiBold.ttf"),
        ),
        (
            "JetBrains Mono",
            include_bytes!("../../assets/fonts/JetBrainsMono-Regular.ttf"),
        ),
        (
            "Space Grotesk",
            include_bytes!("../../assets/fonts/SpaceGrotesk-Medium.ttf"),
        ),
    ];
    let mut fonts = FontDefinitions::empty();
    for (name, bytes) in files {
        let font = Arc::new(FontData::from_static(bytes));
        fonts.font_data.insert(name.to_owned(), font);
    }
    let families = [
        (
            FontFamily::Proportional,
            ["Inter", "JetBrains Mono", "Space Grotesk"],
        ),
        (
            FontFamily::Name(SEMIBOLD.into()),
            ["Inter SemiBold", "JetBrains Mono", "Space Grotesk"],
        ),
        (
            FontFamily::Monospace,
            ["JetBrains Mono", "Inter", "Space Grotesk"],
        ),
        (
            FontFamily::Name(TITLES.into()),
            ["Space Grotesk", "Inter", "JetBrains Mono"],
        ),
    ];
    for (family, names) in families {
        let names = names.map(str::to_owned).to_vec();
        fonts.families.insert(family, names);
    }
    fonts
}

/// Text, 12 to 15 points high on a pane.
pub fn text(size: f32) -> FontId {
    FontId::proportional(size)
}

/// What stands out in an explanation: its headline, its labels and single words.
pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(SEMIBOLD.into()))
}

/// Code, paths, names and counts.
pub fn code(size: f32) -> FontId {
    FontId::monospace(size)
}

/// Titles, 23 points high.
pub fn title(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(TITLES.into()))
}
