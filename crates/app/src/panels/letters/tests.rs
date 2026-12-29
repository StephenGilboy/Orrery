use egui::{Context, RawInput};

use super::*;

/// Does this in a window with the app's fonts, where a point has one pixel.
pub(in crate::panels) fn in_a_window(mut work: impl FnMut(&mut Ui)) {
    let ctx = Context::default();
    ctx.set_fonts(look::fonts());
    // They are there from the next frame on.
    ctx.run_ui(RawInput::default(), |_| {})
        .textures_delta
        .clear();
    let mut output = ctx.run_ui(RawInput::default(), |ui| work(ui));
    output.textures_delta.clear();
}

fn fonts() -> [FontId; 4] {
    [
        look::code(11.5),
        look::text(14.0),
        look::semibold(18.0),
        look::title(23.0),
    ]
}

/// Of how many pictures the text is made.
fn pictures(ui: &Ui, font: &FontId, text: String) -> usize {
    let galley = ui.fonts_mut(|fonts| fonts.layout_no_wrap(text, font.clone(), look::TEXT));
    let glyphs = galley.rows.iter().flat_map(|row| &row.glyphs);
    glyphs
        .filter(|glyph| glyph.uv_rect.size != Vec2::ZERO)
        .count()
}

/// Letters that a character can follow. The text font lacks the second and the code font the third.
const FIRST: [char; 3] = ['a', 'ℂ', 'ḯ'];

/// Every character that is drawn adds a picture between two letters.
fn assert_each_is_seen(font: &FontId, least: usize) {
    in_a_window(|ui| {
        let mut letters = Letters::new(font.clone());
        let has = ui.fonts_mut(|fonts| fonts.characters(&font.family).clone());
        let (mut drawn, mut numbers) = (0, 0);
        for c in has.into_keys().filter(|c| *c != ' ') {
            if letters.width(ui, c).is_none() {
                numbers += 1;
                continue;
            }
            drawn += 1;
            for before in FIRST {
                let seen = pictures(ui, font, format!("{before}{c}b"));
                assert_eq!(seen, 3, "{before}{c}b");
            }
        }
        // So that neither all nor none pass.
        assert!(drawn > 3_000 && numbers > least, "{drawn} and {numbers}");
    });
}

// One test for each font, because each takes seconds.

#[test]
fn every_character_of_the_code_font_that_is_not_a_number_is_seen_between_two_letters() {
    assert_each_is_seen(&look::code(11.5), 200);
}

#[test]
fn every_character_of_the_text_font_that_is_not_a_number_is_seen_between_two_letters() {
    assert_each_is_seen(&look::text(14.0), 200);
}

#[test]
fn every_character_of_the_semibold_font_that_is_not_a_number_is_seen_between_two_letters() {
    // It has 26 pictures of its maker's own that the text font leaves blank.
    assert_each_is_seen(&look::semibold(18.0), 180);
}

#[test]
fn every_character_of_the_title_font_that_is_not_a_number_is_seen_between_two_letters() {
    assert_each_is_seen(&look::title(23.0), 200);
}

#[test]
fn a_character_is_drawn_or_stands_as_its_number() {
    in_a_window(|ui| {
        for font in fonts() {
            let mut letters = Letters::new(font.clone());
            for c in ['a', '~', ' ', 'é', '−', '✓', 'ж', '…'] {
                assert!(letters.width(ui, c).is_some(), "{c} in {font:?}");
            }
            // Marks of D-85, blanks, letters of no font, and marks that vanish though a font has
            // them: the last one only after a letter that the text font lacks.
            let others = [
                '\u{202e}', '\u{200b}', '\t', '\n', '\u{a0}', '\u{2004}', '\u{3000}', '中', '😀',
                '\u{e31}', '\u{301}', '\u{311}', '\u{336}',
            ];
            for c in others {
                assert_eq!(letters.width(ui, c), None, "{c:?} in {font:?}");
            }
        }
        assert_eq!(Letters::new(look::text(14.0)).width(ui, '\u{20dd}'), None);
    });
}

/// The marks of D-85, whatever the fonts have.
#[test]
fn no_mark_is_drawn() {
    in_a_window(|ui| {
        for font in fonts() {
            let mut letters = Letters::new(font.clone());
            for c in ('\0'..=char::MAX).filter(|c| marks::is_mark(*c)) {
                assert_eq!(letters.width(ui, c), None, "{c:?} in {font:?}");
            }
        }
    });
}

#[test]
fn the_width_is_measured_again_when_a_point_gets_more_pixels() {
    let mut letters = Letters::new(look::text(14.0));
    // A sign that is rare is kept elsewhere.
    let tried = ['i', '🄾'];
    let mut widths = [0.0; 2];
    in_a_window(|ui| widths = tried.map(|c| letters.width(ui, c).unwrap()));
    let ctx = Context::default();
    ctx.set_fonts(look::fonts());
    ctx.set_pixels_per_point(1.7);
    ctx.run_ui(RawInput::default(), |_| {})
        .textures_delta
        .clear();
    let mut output = ctx.run_ui(RawInput::default(), |ui| {
        for (c, width) in tried.into_iter().zip(widths) {
            let fresh = Letters::new(look::text(14.0)).width(ui, c).unwrap();
            assert!(fresh != width, "{c}: {width} in both");
            assert_eq!(letters.width(ui, c), Some(fresh), "{c}");
        }
    });
    output.textures_delta.clear();
}

#[test]
fn the_width_is_the_one_that_egui_gives_it() {
    in_a_window(|ui| {
        let font = look::text(14.0);
        let mut letters = Letters::new(font.clone());
        for c in ['i', 'W', ' '] {
            let galley = |text: String| {
                ui.fonts_mut(|fonts| fonts.layout_no_wrap(text, font.clone(), look::TEXT))
            };
            let width = galley(format!("x{c}x")).size().x - galley("xx".to_owned()).size().x;
            let by = letters.width(ui, c).unwrap() - width;
            assert!(by.abs() < 0.6, "{c} by {by}");
        }
    });
}

#[test]
fn a_number_has_a_look_of_its_own_and_the_letters_around_it_do_not() {
    in_a_window(|ui| {
        let mut letters = Letters::new(look::code(11.5));
        let job = letters.drawn(ui, "a[U+202E]\u{202e}b中", look::TEXT);
        assert_eq!(job.text, "a[U+202E][U+202E]b[U+4E2D]");
        let parts: Vec<_> = job
            .sections
            .iter()
            .filter(|part| !part.byte_range.is_empty())
            .map(|part| {
                let text = &job.text[part.byte_range.start.0..part.byte_range.end.0];
                let is_underlined = part.format.underline != Stroke::NONE;
                (text, part.format.color != look::TEXT, is_underlined)
            })
            .collect();
        let expected = [
            ("a[U+202E]", false, false),
            ("[U+202E]", true, true),
            ("b", false, false),
            ("[U+4E2D]", true, true),
        ];
        assert_eq!(parts, expected);
    });
}

#[test]
fn in_a_row_of_the_diff_a_number_looks_different_and_a_tab_is_four_spaces() {
    in_a_window(|ui| {
        let mut letters = Letters::new(look::code(11.5));
        let cell = letters.width(ui, '0').unwrap();
        let pieces = letters.row(ui, "\ta[U+202E]\u{202e}b", look::TEXT);
        let pieces: Vec<_> = pieces
            .iter()
            .map(|(x, piece)| {
                let [part] = &piece.sections[..] else {
                    panic!("{piece:?}");
                };
                let number = (part.format.color, part.format.underline.color);
                let is_number = number == (look::MAIN_BUTTON, look::MAIN_BUTTON);
                let is_plain = part.format == TextFormat::simple(look::code(11.5), look::TEXT);
                assert!(is_number != is_plain, "{part:?}");
                ((x / cell).round() as usize, &*piece.text, is_number)
            })
            .collect();
        let expected = [
            (0, "    a[U+202E]", false),
            (13, "[U+202E]", true),
            (21, "b", false),
        ];
        assert_eq!(pieces, expected);
    });
}

/// What comes after a text in its row stands where the text is said to end.
#[test]
fn a_text_is_as_long_as_its_row_has_it() {
    in_a_window(|ui| {
        for font in fonts() {
            let mut letters = Letters::new(font.clone());
            for text in ["\t", "\u{202e}", "a\t中\u{202e}\tb"] {
                let row = letters.row(ui, &format!("{text}\u{202e}"), look::TEXT);
                let (end, _) = row
                    .iter()
                    .rfind(|(_, piece)| !piece.text.is_empty())
                    .unwrap();
                let by = letters.length(ui, text) - end;
                assert!(by.abs() < 0.01, "{text:?} in {font:?} by {by}");
            }
        }
    });
}

#[test]
fn the_tree_has_the_letters_and_only_marks_and_odd_blanks_as_numbers() {
    let text = "中 😀 e\u{301} \u{202e}\u{a0}\t";
    assert_eq!(told(text), "中 😀 e\u{301} [U+202E][U+00A0][U+0009]");
}

#[test]
fn a_text_that_is_too_long_loses_its_start_and_never_a_part_of_a_number() {
    in_a_window(|ui| {
        let mut letters = Letters::new(look::text(14.5));
        let text = "ab\u{202e}c/de\nfgh";
        // What is left when the first characters are cut.
        let parts = [
            "a", "b", "[U+202E]", "c", "/", "d", "e", "[U+000A]", "f", "g", "h",
        ];
        let width = |ui: &Ui, job: LayoutJob| ui.painter().layout_job(job).size().x;
        let whole = letters.drawn(ui, text, look::TEXT);
        assert_eq!(whole.text, parts.concat());
        let whole = width(ui, whole);
        let mut before = parts.len();
        for room in (0..300).map(|room| room as f32) {
            let its = letters.end(ui, text, look::TEXT, room);
            if room >= whole {
                assert_eq!(its.text, parts.concat(), "{room}");
                continue;
            }
            let end = its.text.strip_prefix('…').unwrap();
            let cut = (0..=parts.len()).find(|cut| parts[*cut..].concat() == end);
            let cut = cut.unwrap_or_else(|| panic!("{end} is a part of a number"));
            assert!((1..=before).contains(&cut), "{end}");
            before = cut;
            let size = width(ui, its.clone());
            assert!(
                size < room + 1.0 || cut == parts.len(),
                "{end}: {size} of {room}"
            );
            // One more wouldn't fit.
            let more = format!("…{}", parts[cut - 1..].concat());
            let more = width(
                ui,
                LayoutJob::simple_singleline(more, look::text(14.5), look::TEXT),
            );
            assert!(more > room - 1.0 || cut == 1, "{more} fits {room}");
        }
        // `…` takes more room than the first letter does.
        assert_eq!(before, 2);
    });
}

/// Some letters stand nearer to each other than each is wide, and some further away. So at each
/// quarter of a point as much is there as fits, tried here with each number of letters. Where not
/// one fits only the `…` is there, also if that is too wide itself.
#[test]
fn as_much_of_a_text_is_there_as_fits_however_its_letters_stand() {
    in_a_window(|ui| {
        for font in [look::text(12.5), look::semibold(14.0), look::code(12.0)] {
            for text in [
                "ToToWaWaAVAVAYLTLT",
                "ffifflrnrnf.f,r.r,",
                "a/long-name/of.rs",
                "<–<–<–<–<–<–<–<–",
                "a name\u{202e}",
            ] {
                let mut letters = Letters::new(font.clone());
                let cuts: Vec<_> = text
                    .char_indices()
                    .map(|(from, _)| from)
                    .chain([text.len()])
                    .map(|from| letters.drawn(ui, &format!("…{}", &text[from..]), look::TEXT))
                    .collect();
                let whole = letters.drawn(ui, text, look::TEXT);
                for room in (0..560).map(|quarter| quarter as f32 / 4.0) {
                    let all = [&whole].into_iter().chain(&cuts[1..]);
                    let expected = all.into_iter().find(|job| is_whole(ui, job, room));
                    let its = letters.end(ui, text, look::TEXT, room);
                    let expected = expected.map_or("…", |job| &job.text);
                    assert_eq!(its.text, expected, "{font:?} in {room}");
                }
            }
        }
    });
}

/// Working out where to cut a text costs no more than its end does.
#[test]
fn of_a_text_of_a_million_letters_only_the_end_is_laid_out() {
    in_a_window(|ui| {
        let mut letters = Letters::new(look::text(14.5));
        let text = format!("{}end", "x".repeat(1_000_000));
        let its = letters.end(ui, &text, look::TEXT, 100.0).text;
        assert!(
            its.starts_with("…x") && its.ends_with("xend") && its.len() < 40,
            "{its}"
        );
        let whole = letters.end(ui, &text, look::TEXT, f32::INFINITY).text;
        assert_eq!(whole.chars().count(), 1_001);
    });
}
