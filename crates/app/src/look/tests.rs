use egui_kittest::Harness;

use super::*;

/// The marks of D-85 as they are written there: the control characters, the two separators of lines
/// and what Unicode calls default ignorable.
const MARKS: [(u32, u32); 19] = [
    (0x0, 0x1F),
    (0x7F, 0x9F),
    (0xAD, 0xAD),
    (0x34F, 0x34F),
    (0x61C, 0x61C),
    (0x115F, 0x1160),
    (0x17B4, 0x17B5),
    (0x180B, 0x180F),
    (0x200B, 0x200F),
    (0x2028, 0x202E),
    (0x2060, 0x206F),
    (0x3164, 0x3164),
    (0xFE00, 0xFE0F),
    (0xFEFF, 0xFEFF),
    (0xFFA0, 0xFFA0),
    (0xFFF0, 0xFFF8),
    (0x1BCA0, 0x1BCA3),
    (0x1D173, 0x1D17A),
    (0xE0000, 0xE0FFF),
];

/// Every pane asks this one list, so what it lacks could turn the text around in each of them.
#[test]
fn each_mark_is_one_and_no_other_character_is() {
    for c in '\0'..=char::MAX {
        let number = u32::from(c);
        let mut marks = MARKS.iter();
        let expected = marks.any(|(first, last)| (*first..=*last).contains(&number));
        assert_eq!(marks::is_mark(c), expected, "{}", marks::number(c));
    }
}

#[test]
fn a_number_has_four_digits_or_more() {
    for (c, number) in [
        ('\n', "[U+000A]"),
        ('\u{202E}', "[U+202E]"),
        ('\u{E0041}', "[U+E0041]"),
    ] {
        assert_eq!(marks::number(c), number);
    }
}

#[test]
fn text_code_and_titles_are_each_in_the_font_of_the_design_page() {
    let fonts = fonts();
    for (font, name) in [
        (text(13.0), "Inter"),
        (code(13.0), "JetBrains Mono"),
        (title(23.0), "Space Grotesk"),
    ] {
        assert_eq!(fonts.families[&font.family][0], name);
    }
}

#[test]
fn each_of_the_three_fonts_has_the_signs_the_window_uses() {
    // The harness panics when it lays out a sign that no font has.
    let ui = |ui: &mut egui::Ui| {
        for font in [text(13.0), code(13.0), title(23.0)] {
            ui.label(egui::RichText::new("Aa0 …“”→›+−�#[_]").font(font));
        }
    };
    let mut harness = Harness::builder()
        .with_context_setup(|ctx| ctx.set_fonts(fonts()))
        .build_ui(ui);
    harness.run();
}
