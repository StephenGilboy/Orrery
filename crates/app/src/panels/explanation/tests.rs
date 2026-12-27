use egui::epaint::text::ByteRangeExt as _;
use egui::{Color32, Context, FontFamily, RawInput, Stroke};

use super::super::letters::tests::in_a_window;
use super::*;

/// As wide as the frame leaves it in a pane of 420.
const WIDTH: f32 = 348.0;

fn laid(ui: &Ui, text: &str) -> Laid {
    Explanation::new().lay_out(ui, text, WIDTH)
}

/// Each section of a text: its letters, font, size, row and what is behind it.
fn looks(galley: &Galley) -> Vec<(String, FontId, f32, Color32)> {
    let sections = galley.job.sections.iter();
    let sections = sections.filter(|section| !section.byte_range.is_empty());
    let look = |section: &egui::text::LayoutSection| {
        let format = &section.format;
        (
            galley.job.text[section.byte_range.as_usize()].to_owned(),
            format.font_id.clone(),
            format.line_height.unwrap(),
            format.background,
        )
    };
    sections.map(look).collect()
}

const NONE: Color32 = Color32::TRANSPARENT;

#[test]
fn each_kind_of_line_has_its_font_its_size_and_its_rows() {
    in_a_window(|ui| {
        let all = laid(
            ui,
            "**The `a` point**\n**A `b` label**\nText **bold** `c`\n- Item `d`\n1. Other\n\
             ```\nlet e;\n```",
        );
        let looks: Vec<_> = all.texts.iter().map(|(_, text)| looks(text)).collect();
        let is = |text: &str, font: FontId, row: f32| (text.to_owned(), font, row, NONE);
        let code =
            |text: &str, size: f32, row: f32| (text.to_owned(), look::code(size), row, look::CODE);
        let plain = |text: &str| is(text, look::text(15.0), 23.0);
        let expected = [
            vec![
                is("The ", look::semibold(18.0), 25.0),
                code("a", 16.5, 25.0),
                is(" point", look::semibold(18.0), 25.0),
            ],
            vec![
                is("A ", look::semibold(13.0), 18.0),
                code("b", 11.5, 18.0),
                is(" label", look::semibold(13.0), 18.0),
            ],
            vec![
                plain("Text "),
                is("bold", look::semibold(15.0), 23.0),
                plain(" "),
                code("c", 13.5, 23.0),
            ],
            vec![plain("•")],
            vec![plain("Item "), code("d", 13.5, 23.0)],
            vec![plain("1.")],
            vec![plain("Other")],
            vec![is("let e;", look::code(13.5), 20.0)],
        ];
        assert_eq!(looks, expected);
        assert_ne!(look::semibold(15.0).family, FontFamily::Proportional);
        // The grey of a block is a shape of its own, as wide as the frame.
        let grey = all.greys[0];
        assert_eq!((grey.width(), grey.height()), (WIDTH, 32.0));
        assert_eq!(all.greys.len(), 1);
        assert_eq!(grey.max.y, all.size.y);
        assert_eq!(all.texts[7].0, pos2(8.0, grey.min.y + 6.0));
        for (_, text) in &all.texts {
            let colors = text.job.sections.iter().map(|section| section.format.color);
            assert!(colors.eq(text.job.sections.iter().map(|_| look::TEXT)));
        }
    });
}

#[test]
fn semibold_letters_are_other_shapes_than_those_of_text() {
    in_a_window(|ui| {
        let width = |font: FontId| {
            let text = "claims".to_owned();
            ui.painter().layout_no_wrap(text, font, look::TEXT).size().x
        };
        assert!(width(look::semibold(15.0)) > width(look::text(15.0)) + 0.5);
    });
}

/// Where each text starts, from the top, and how high all of it is.
fn tops(ui: &Ui, text: &str) -> (Vec<f32>, f32) {
    let all = laid(ui, text);
    let tops = all.texts.iter().map(|(place, _)| place.y).collect();
    (tops, all.size.y)
}

#[test]
fn blank_lines_are_14_and_an_item_and_a_label_have_4_above_them_without_one() {
    in_a_window(|ui| {
        for (text, expected, height) in [
            ("a\nb", vec![0.0, 23.0], 46.0),
            ("a\n\n\n\nb", vec![0.0, 37.0], 60.0),
            ("\n\na\n\n", vec![0.0], 23.0),
            ("# a\nb", vec![0.0, 25.0], 48.0),
            ("a\n# b\nc", vec![0.0, 27.0, 45.0], 68.0),
            ("a\n\n# b\n\nc", vec![0.0, 37.0, 69.0], 92.0),
            ("- a\n- b", vec![0.0, 0.0, 27.0, 27.0], 50.0),
            ("a\n\n1. b", vec![0.0, 37.0, 37.0], 60.0),
            ("a\n```\nb\nc\n```\nd", vec![0.0, 29.0, 75.0], 98.0),
            ("```\nb\n```\n\nd", vec![6.0, 46.0], 69.0),
        ] {
            assert_eq!(tops(ui, text), (expected, height), "{text}");
        }
    });
}

#[test]
fn the_text_of_an_item_starts_16_further_in_or_after_a_long_number_on_all_rows() {
    in_a_window(|ui| {
        let words = "word ".repeat(30);
        for (mark, least) in [("-", 16.0), ("1.", 16.0), ("123456789.", 60.0)] {
            let all = laid(ui, &format!("{mark} {words}"));
            let [(mark_at, mark), (at, text)] = &all.texts[..] else {
                panic!("{} texts", all.texts.len());
            };
            assert_eq!(*mark_at, Pos2::ZERO);
            assert!(text.rows.len() > 2 && text.rows.iter().all(|row| row.pos.x == 0.0));
            assert!(at.x + text.size().x <= WIDTH, "{}", at.x);
            assert!(at.x >= mark.size().x + 4.0);
            if least == 16.0 {
                assert_eq!(at.x, 16.0);
            } else {
                assert!((least..100.0).contains(&at.x), "{}", at.x);
            }
        }
    });
}

#[test]
fn a_long_line_goes_on_below_in_a_block_and_in_a_line_of_code() {
    in_a_window(|ui| {
        let long = "x".repeat(200);
        let all = laid(ui, &format!("```\n{long}\n```"));
        assert!(all.texts[0].1.rows.len() > 4);
        assert!(all.texts[0].1.size().x <= WIDTH - 16.0);
        assert_eq!(all.texts[0].1.size().y % 20.0, 0.0);
        let all = laid(ui, &format!("`{long}`"));
        assert!(all.texts[0].1.rows.len() > 4);
        assert!(all.texts[0].1.size().x <= WIDTH);
        assert_eq!(all.texts[0].1.size().y % 23.0, 0.0);
    });
}

#[test]
fn a_character_that_can_not_be_drawn_is_its_number_in_every_kind_of_line() {
    in_a_window(|ui| {
        let all = laid(
            ui,
            "# a\u{202e}\n# b\u{202e}\n- c\u{202e} **d\u{202e}** `e\u{202e}f`\n```\ng\u{202e}\n```",
        );
        let numbers = all.texts.iter().flat_map(|(_, text)| {
            let sections = text.job.sections.iter();
            sections.filter(|section| &text.job.text[section.byte_range.as_usize()] == "[U+202E]")
        });
        let numbers: Vec<_> = numbers.map(|section| &section.format).collect();
        let sizes: Vec<_> = numbers.iter().map(|format| format.font_id.size).collect();
        assert_eq!(sizes, [18.0, 13.0, 15.0, 15.0, 13.5, 13.5]);
        for format in &numbers {
            assert_eq!(format.color, look::MAIN_BUTTON);
            assert_eq!(format.underline, Stroke::new(1.0, look::MAIN_BUTTON));
        }
        // On the grey it differs in nothing else, so the grey goes on through it.
        let code = &all.texts[3].1.job;
        let of_code = code.sections.iter().map(|section| &section.format);
        let of_code: Vec<_> = of_code.filter(|f| f.background == look::CODE).collect();
        let [before, number, after] = of_code[..] else {
            panic!("{of_code:?}");
        };
        assert_eq!(before, after);
        let like = TextFormat {
            color: before.color,
            underline: before.underline,
            ..number.clone()
        };
        assert_eq!(&like, before);
        let glyphs = |c| {
            let rows = all.texts[3].1.rows.iter();
            let mut glyphs = rows.flat_map(|row| row.glyphs.iter());
            glyphs.find(|glyph| glyph.chr == c).unwrap().pos.x
        };
        assert!(glyphs('f') - glyphs('e') < 9.5 * 8.2);
    });
}

/// 3 beside code is free, so that the grey, which is 3 wider than the code, touches no letter.
#[test]
fn beside_code_in_a_line_is_free_room_for_its_grey() {
    in_a_window(|ui| {
        for (text, expected) in [
            ("a `b`c", vec![0.0, 3.0, 3.0]),
            ("`b` c", vec![0.0, 3.0]),
            ("`b``c`", vec![0.0, 6.0]),
            ("a `\u{202e}b`", vec![0.0, 3.0, 0.0]),
            ("a `b\u{202e}c`", vec![0.0, 3.0, 0.0, 0.0]),
            ("**a** b", vec![0.0, 0.0]),
        ] {
            let all = laid(ui, text);
            let sections = all.texts[0].1.job.sections.iter();
            let sections = sections.filter(|section| !section.byte_range.is_empty());
            let free: Vec<_> = sections.map(|section| section.leading_space).collect();
            assert_eq!(free, expected, "{text}");
        }
    });
}

fn frame(ctx: &Context, work: &mut dyn FnMut(&Ui)) {
    let mut output = ctx.run_ui(RawInput::default(), |ui| work(ui));
    output.textures_delta.clear();
}

/// A laid out text is the same one in memory as long as nobody lays it out again, and what was
/// made of the marks still has the word that the test leaves in it.
#[test]
fn a_text_is_made_and_laid_out_once_for_each_text_width_and_scale() {
    let ctx = Context::default();
    ctx.set_fonts(look::fonts());
    frame(&ctx, &mut |_| {});
    let mut explanation = Explanation::new();
    // Keeps them, or another could come to the same place in memory.
    let mut seen: Vec<Arc<Galley>> = Vec::new();
    let mut made = 0;
    let marks = "**a `b` c** ** `\n- d\n```\n".repeat(160);
    let other = format!("{marks}.");
    let runs = [
        (&marks, WIDTH, 1.0),
        (&other, WIDTH, 1.0),
        (&other, WIDTH - 1.0, 1.0),
        (&other, WIDTH - 1.0, 2.0),
        (&marks, WIDTH, 1.0),
    ];
    for (i, (text, width, scale)) in runs.into_iter().enumerate() {
        ctx.set_pixels_per_point(scale);
        // The new scale is there from the frame after.
        frame(&ctx, &mut |_| {});
        for _ in 0..10 {
            frame(&ctx, &mut |ui| {
                assert_eq!(ui.pixels_per_point(), scale);
                let laid = explanation.lay_out(ui, text, width);
                let last = Arc::clone(&laid.texts.last().unwrap().1);
                if !seen.iter().any(|galley| Arc::ptr_eq(galley, &last)) {
                    seen.push(last);
                }
                made += usize::from(laid.told != "kept");
                "kept".clone_into(&mut explanation.made.as_mut().unwrap().told);
            });
        }
        assert_eq!((seen.len(), made), (i + 1, i + 1));
    }
}
