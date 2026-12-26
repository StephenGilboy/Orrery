//! Where the entries of the legend stand, without a window.

use egui::{Context, RawInput};

use super::*;

/// The legend in a pane so wide: its height, and the words of each entry with all of its place.
fn legend(context: &Context, width: f32) -> (f32, Vec<(String, Rect)>) {
    let mut legend = None;
    // The fonts are there from the second frame on.
    for _ in 0..2 {
        let mut output = context.run_ui(RawInput::default(), |ui| {
            legend = Some(Legend::new(ui.painter(), width));
        });
        output.textures_delta.clear();
    }
    let legend = legend.unwrap();
    let entries = legend.entries.iter().map(|(_, words, middle)| {
        let chip = Rect::from_center_size(middle.to_pos2(), Vec2::splat(CHIP));
        let text = words.size();
        let start = chip.right_center() + vec2(BESIDE, -text.y / 2.0);
        let all = chip.union(Rect::from_min_size(start, text));
        (words.text().to_owned(), all)
    });
    (legend.height(), entries.collect())
}

fn context() -> Context {
    let context = Context::default();
    context.set_fonts(look::fonts());
    context
}

#[test]
fn in_a_pane_of_any_width_from_280_on_every_entry_is_whole_and_in_the_legend() {
    let context = context();
    let mut rows = vec![];
    for width in 280..=1000 {
        let width = width as f32;
        let (height, entries) = legend(&context, width);
        let words: Vec<_> = entries.iter().map(|(words, _)| words.as_str()).collect();
        assert_eq!(
            words,
            [
                "code changed, in this step",
                "code changed, in another step",
                "tests changed",
                "paper trail",
                "removed",
                "untouched"
            ]
        );
        let pane = Rect::from_min_size(Pos2::ZERO, vec2(width, height));
        for (words, place) in &entries {
            assert!(
                pane.shrink2(vec2(15.9, 10.0)).contains_rect(*place),
                "{words} at {width}"
            );
        }
        for pair in entries.windows(2) {
            let [one, next] = [pair[0].1, pair[1].1];
            let is_beside = next.min.x >= one.max.x + 13.9 && next.center().y == one.center().y;
            let is_below = next.min.x == 16.0 && next.min.y > one.max.y;
            assert!(is_beside || is_below, "{} at {width}", pair[1].0);
            // It is in the next row only where it has no room in this one.
            assert!(is_beside || one.max.x + 14.0 + next.width() > width - 16.0 - 0.1);
        }
        rows.push((height - 24.0) / 20.0);
    }
    assert_eq!(
        [rows[0], rows[580 - 280], rows[1000 - 280]],
        [4.0, 2.0, 1.0]
    );
    assert!(rows.is_sorted_by(|narrow, wide| narrow >= wide), "{rows:?}");
}

#[test]
fn in_a_pane_with_no_room_for_any_entry_each_has_a_row() {
    let (height, entries) = legend(&context(), 10.0);
    assert_eq!((height, entries.len()), (24.0 + 6.0 * 20.0, 6));
}
