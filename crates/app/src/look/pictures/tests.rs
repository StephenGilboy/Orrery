use egui::{Rect, vec2};

use super::*;

const KINDS: [Kind; 3] = [Kind::Code, Kind::Tests, Kind::PaperTrail];

/// Every picture there is.
fn all() -> Vec<Picture> {
    let of = |is_gone| {
        let pages = KINDS.map(|kind| Picture::Page { kind, is_gone });
        pages.into_iter().chain([Picture::Block { is_gone }])
    };
    [false, true].into_iter().flat_map(of).collect()
}

/// The points of each shape, with its fill and its line.
fn drawn(shapes: &[Shape]) -> Vec<(Vec<Pos2>, Color32, Stroke)> {
    let stroke = |of: &egui::epaint::PathStroke| match of.color {
        egui::epaint::ColorMode::Solid(color) => Stroke::new(of.width, color),
        egui::epaint::ColorMode::UV(_) => panic!("a colour that changes along the line"),
    };
    let its = shapes.iter().map(|shape| match shape {
        Shape::Path(path) => (path.points.clone(), path.fill, stroke(&path.stroke)),
        Shape::LineSegment { points, stroke } => (points.to_vec(), Color32::TRANSPARENT, *stroke),
        other => panic!("{other:?}"),
    });
    its.collect()
}

fn level(picture: Picture) -> Vec<(Vec<Pos2>, Color32, Stroke)> {
    drawn(&picture.shapes(Pos2::ZERO, vec2(SIZE, 0.0), vec2(0.0, SIZE)))
}

/// The sign is what the picture has on its body, and the only part in that colour.
#[test]
fn the_sign_alone_is_that_of_the_picture() {
    let color = Color32::from_rgb(1, 2, 3);
    let place = (Pos2::new(7.0, 9.0), vec2(30.0, 0.0), vec2(-5.0, 20.0));
    for picture in all() {
        let whole = drawn(&picture.shapes(place.0, place.1, place.2));
        let sign = drawn(&picture.sign(place.0, place.1, place.2, color));
        assert!((1..5).contains(&sign.len()) && sign.len() < whole.len());
        for (part, of_whole) in sign.iter().rev().zip(whole.iter().rev()) {
            assert_eq!(part.0, of_whole.0, "{picture:?}");
            assert_eq!(part.2.width, of_whole.2.width);
            assert!([part.1, part.2.color].contains(&color));
        }
    }
}

#[test]
fn a_file_and_a_function_have_the_picture_of_what_happened_to_them() {
    let from = service::api::RepoPath::new("a").unwrap();
    for kind in KINDS {
        for (status, is_gone) in [
            (FileStatus::Added, false),
            (FileStatus::Modified, false),
            (FileStatus::Renamed { from: from.clone() }, false),
            (FileStatus::Deleted, true),
        ] {
            let expected = Picture::Page { kind, is_gone };
            assert_eq!(Picture::of_file(kind, &status), expected);
            assert_eq!(expected.name(), "file");
        }
    }
    for (edit, is_gone) in [
        (FunctionEdit::Added, false),
        (FunctionEdit::Signature, false),
        (FunctionEdit::Body, false),
        (FunctionEdit::DocOnly, false),
        (FunctionEdit::Removed, true),
    ] {
        let expected = Picture::Block { is_gone };
        assert_eq!(Picture::of_function(edit), expected);
        assert_eq!(expected.name(), "function");
    }
}

/// The points alone, without any colour.
#[test]
fn no_two_have_the_same_shapes() {
    let points = |picture| {
        let its = level(picture).into_iter();
        its.map(|(points, ..)| points).collect::<Vec<_>>()
    };
    let all = all();
    for (i, one) in all.iter().enumerate() {
        for other in &all[..i] {
            assert_ne!(points(*one), points(*other), "{one:?} and {other:?}");
        }
    }
}

/// The points of the lines on a page of this Kind, without its outline and its corner.
fn sign(kind: Kind) -> Vec<Vec<Pos2>> {
    let page = Picture::Page {
        kind,
        is_gone: false,
    };
    let its = level(page).into_iter().skip(2);
    its.map(|(points, ..)| points).collect()
}

#[test]
fn code_has_level_lines_and_a_test_a_tick() {
    let lines = sign(Kind::Code);
    assert_eq!(lines.len(), 3);
    assert!(lines.iter().all(|its| its[0].y == its[1].y));
    assert!(lines.is_sorted_by(|one, next| one[0].y < next[0].y));

    let [tick] = &sign(Kind::Tests)[..] else {
        panic!("it is one line")
    };
    // Down a bit to the right, then up again and further than it came.
    let [start, turn, end] = tick[..] else {
        panic!("{tick:?}")
    };
    assert!(start.x < turn.x && turn.x < end.x, "{tick:?}");
    assert!(turn.y > start.y + 1.0 && end.y < start.y - 1.0, "{tick:?}");
}

#[test]
fn the_paper_trail_has_two_upright_lines_with_a_bowl_at_their_left() {
    let [bowl, top, one, other] = &sign(Kind::PaperTrail)[..] else {
        panic!("it has four parts")
    };
    for its in [one, other] {
        assert_eq!(its[0].x, its[1].x);
        assert!(its[1].y - its[0].y > 5.0, "{its:?}");
    }
    assert!(other[0].x > one[0].x + 1.0);
    assert_eq!([one[0].y, one[1].y], [other[0].y, other[1].y]);
    assert!(top[0].y == top[1].y && top[0].y < one[0].y + 1.0);
    // The bowl is on the upper part alone.
    let left = bowl.iter().map(|at| at.x).fold(f32::MAX, f32::min);
    assert!(left < one[0].x - 2.0, "{bowl:?}");
    assert!(
        bowl.iter()
            .all(|at| at.x <= one[0].x && at.y < one[1].y - 1.0)
    );
}

#[test]
fn only_what_is_gone_has_dashes_and_no_fill() {
    for picture in all() {
        let (Picture::Page { is_gone, .. } | Picture::Block { is_gone }) = picture;
        let its = level(picture);
        let has_fill = its
            .iter()
            .any(|(_, fill, _)| [FILE, FUNCTION, FILE_CORNER].contains(fill));
        assert_eq!(has_fill, !is_gone, "{picture:?}");
        let short = its.iter().filter(|(points, ..)| {
            points.len() == 2 && points[0].distance(points[1]) < DASH[0] + 0.01
        });
        assert_eq!(short.count() > 5, is_gone, "{picture:?}");
        // Nothing is behind the letter then, so it can't be white.
        let is_white = its
            .iter()
            .any(|(.., stroke)| stroke.color == Color32::WHITE);
        let is_block = matches!(picture, Picture::Block { .. });
        assert_eq!(is_white, is_block && !is_gone, "{picture:?}");
    }
}

#[test]
fn each_keeps_to_its_square_also_on_a_slanted_floor() {
    let corner = pos2(100.0, 50.0);
    for (right, down) in [
        (vec2(16.0, 0.0), vec2(0.0, 16.0)),
        (vec2(64.0, 0.0), vec2(-12.8, 51.2)),
        (vec2(8.0, 2.0), vec2(-3.0, 6.0)),
    ] {
        let area = right.x * down.y - right.y * down.x;
        for picture in all() {
            let its = drawn(&picture.shapes(corner, right, down));
            for (points, _, stroke) in its {
                // As thick as on a level one of this size.
                assert!(stroke.width <= 1.61 * right.length() / SIZE, "{picture:?}");
                for at in points {
                    let its = at - corner;
                    let x = (its.x * down.y - its.y * down.x) / area;
                    let y = (its.y * right.x - its.x * right.y) / area;
                    let is_in = |part: f32| (-0.001..=1.001).contains(&part);
                    assert!(is_in(x) && is_in(y), "{picture:?}: {x} {y}");
                }
            }
        }
    }
}

/// Or the row or the edge of the pane would cut it off.
#[test]
fn no_line_of_a_level_one_is_wider_than_its_square() {
    for picture in all() {
        for (points, _, stroke) in level(picture) {
            let room = Rect::from_min_size(Pos2::ZERO, vec2(SIZE, SIZE)).shrink(stroke.width / 2.0);
            assert!(
                points.iter().all(|at| room.expand(0.001).contains(*at)),
                "{picture:?}"
            );
        }
    }
}

#[test]
fn a_larger_one_has_no_more_dashes() {
    for picture in all() {
        let large = picture.shapes(Pos2::ZERO, vec2(80.0, 0.0), vec2(0.0, 80.0));
        assert_eq!(large.len(), level(picture).len(), "{picture:?}");
    }
}

/// It means that something was changed, and none of these says that.
#[test]
fn none_has_the_orange_of_a_change() {
    let ours = [
        FILE,
        FILE_CORNER,
        FUNCTION,
        SECONDARY_TEXT,
        Color32::WHITE,
        Color32::TRANSPARENT,
    ];
    for picture in all() {
        for (_, fill, stroke) in level(picture) {
            assert!(ours.contains(&fill), "{picture:?}");
            assert!(
                stroke.is_empty() || ours.contains(&stroke.color),
                "{picture:?}"
            );
        }
    }
}
