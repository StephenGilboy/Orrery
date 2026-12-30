//! How a File and a Function look in the diff, and the words for what happened to them (D-129,
//! D-146).

use std::collections::BTreeSet;
use std::sync::Arc;

use egui::{Color32, pos2, vec2};

use super::*;

/// The height of a row, and the width and height of a picture.
const ROW: f32 = 18.0;
const PICTURE: f32 = 16.0;
/// Where a path has its picture and its text, from the left edge of the pane.
const PATH: [f32; 2] = [18.0, 39.0];
/// The same for a Function.
const CHANGE: [f32; 2] = [39.0, 60.0];
const PAGE: Color32 = Color32::from_rgb(0xD6, 0xE0, 0xEC);
const BLOCK: Color32 = Color32::from_rgb(0x2A, 0x9D, 0x8F);
/// The longest of the words.
const SIGNATURE: &str = "How it is called, or what it gives back, changed";

/// The words of D-129 for a Function, each with a File in which that happened to `it`.
fn functions_of_d_129() -> [(&'static str, Made); 5] {
    let made = |rows: &[&str], starts| {
        let its = [rows, &["+use outside;"]].concat();
        Made::new("src/a.rs", 9, &[(3, &its)]).function("it", starts)
    };
    let body = [" fn it() {", "-    1", "+    2", " }"];
    let signature = ["-fn it() {", "+fn it(a: u8) {", "     1", " }"];
    let doc = ["-/// Old", "+/// New", " fn it() {", "     1", " }"];
    [
        ("New function", made(&["+fn it() {", "+}"], "fn it() {")),
        ("Function removed", made(&["-fn it() {", "-}"], "fn it() {")),
        (SIGNATURE, made(&signature, "fn it() {")),
        ("Its code changed", made(&body, "fn it() {")),
        ("Only the comment above it changed", made(&doc, "/// Old")),
    ]
}

/// A new Function `it` whose lines were in this one of the base.
fn that_came_from(old: &str, kind: OriginKind) -> Making {
    let [(_, made), ..] = functions_of_d_129();
    let it = BlockId::function(&path(&made.path), &QualifiedName::new("it").unwrap());
    let function = Arc::new(FunctionId {
        path: path("src/old.rs"),
        name: QualifiedName::new(old).unwrap(),
    });
    let mut making = Making::of(vec![made]);
    making.origins = [(it, CameFrom { function, kind })].into_iter().collect();
    making
}

/// A File of one change that is new, deleted or moved.
fn file_with(status: FileStatus) -> Made {
    let row: &[&str] = match status {
        FileStatus::Deleted => &["-line"],
        _ => &["+line"],
    };
    let lines = match status {
        FileStatus::Added => 0,
        FileStatus::Deleted => 1,
        _ => 3,
    };
    let mut made = Made::new("src/a.rs", lines, &[(1, row)]);
    made.status = status;
    made
}

/// The words begin with a small letter after a name.
fn small(words: &str) -> String {
    words[..1].to_lowercase() + &words[1..]
}

impl Window {
    fn left(&self) -> f32 {
        WINDOW[0] - self.harness.state().diff_width
    }

    /// The room of the picture that begins here in the row of this text.
    fn picture_room(&self, text: &str, left: f32) -> Rect {
        let middle = self.place_of(text).center().y;
        let at = pos2(self.left() + left, middle - PICTURE / 2.0);
        Rect::from_min_size(at, vec2(PICTURE, PICTURE))
    }

    /// Every colour in this room.
    pub(super) fn colors_in(&mut self, room: Rect) -> BTreeSet<[u8; 4]> {
        let picture = self.crop(room);
        picture.pixels().map(|pixel| pixel.0).collect()
    }

    pub(super) fn crop(&mut self, room: Rect) -> RgbaImage {
        let all = self.picture();
        let [x, y] = [room.min.x, room.min.y].map(|at| at.round() as u32);
        let [width, height] = [room.width(), room.height()].map(|size| size as u32);
        image::imageops::crop_imm(&all, x, y, width, height).to_image()
    }

    /// What is drawn in a row of the diff from this height on, from left to right.
    fn row_at(&self, middle: f32) -> Vec<(String, Rect)> {
        let left = self.left();
        let mut its = self.drawn();
        its.retain(|(text, at)| {
            !text.is_empty() && at.min.x >= left && (at.center().y - middle).abs() < ROW / 2.0
        });
        its
    }
}

fn has(colors: &BTreeSet<[u8; 4]>, color: Color32) -> bool {
    colors.contains(&color.to_array())
}

mod pictures {
    use super::*;

    #[test]
    fn before_a_path_stands_the_page_and_before_a_function_the_green_block() {
        let mut window = window_with(&pull_request_565());
        for (text, [picture, name], fill, other) in [
            (CALLS, PATH, PAGE, BLOCK),
            ("claims_for_call", CHANGE, BLOCK, PAGE),
            ("claims_for_routed", CHANGE, BLOCK, PAGE),
        ] {
            assert_eq!(window.place_of(text).min.x - window.left(), name, "{text}");
            let room = window.picture_room(text, picture);
            let colors = window.colors_in(room);
            assert!(has(&colors, fill) && !has(&colors, other), "{text}");
            assert!(!has(&colors, look::CHANGED_EDGE), "orange is for a change");
        }
        // The page has an outline, and the letter on the block is white.
        let page = window.picture_room(CALLS, PATH[0]);
        assert!(has(&window.colors_in(page), look::SECONDARY_TEXT));
        let block = window.picture_room("claims_for_call", CHANGE[0]);
        assert!(has(&window.colors_in(block), Color32::WHITE));
        // The arrow stands left of it, under the picture of the File.
        assert!(window.points_down(CALL, PATH[0] as u32 + 8));
        let row = window.arrow(CALL).rect();
        let picture = window.picture();
        // The block is in the middle of the name's row, with a point free above and below.
        let x = window.left() + CHANGE[0] + PICTURE / 2.0;
        let is_block = [0.5, 1.5, 16.5, 17.5].map(|down| {
            let y = row.min.y + down;
            picture.get_pixel(x as u32, y as u32).0 == BLOCK.to_array()
        });
        assert_eq!(is_block, [false, true, true, false]);
    }

    #[test]
    fn the_only_function_of_a_step_has_its_picture_where_any_other_has() {
        let making = Making::of(vec![functions("src/a.rs", "only", 1)]);
        let mut window = window_with(&making);
        assert_eq!(window.place_of("only_0").min.x - window.left(), CHANGE[1]);
        let room = window.picture_room("only_0", CHANGE[0]);
        assert!(has(&window.colors_in(room), BLOCK));
    }

    /// Those lines are neither, so their words begin where a picture would.
    #[test]
    fn the_lines_outside_every_function_have_none() {
        let mut both = functions("src/a.rs", "one", 1);
        both.rows.push("+use outside;".to_owned());
        let window = window_with(&Making::of(vec![both]));
        let place = window.place_of("Rest of the file");
        assert_eq!(place.min.x - window.left(), CHANGE[0]);
        let whole = Made::new("src/b.rs", 3, &[(2, &["+use all;"])]);
        let mut window = window_with(&Making::of(vec![whole]));
        let place = window.place_of("All of this file");
        assert_eq!(place.min.x - window.left(), CHANGE[0]);
        let before = Rect::from_min_max(pos2(window.left(), place.min.y), place.left_bottom());
        assert_eq!(window.colors_in(before), [look::TILE.to_array()].into());
    }

    #[test]
    fn the_page_has_a_sign_of_its_own_for_code_tests_and_paper_trail() {
        let making = pull_request_565();
        let mut window = window_with(&making);
        let mut pages = Vec::new();
        for (number, path) in [
            (1, CALLS),
            (2, "crates/counterpoint/tests/calls_behaviour.rs"),
            (3, "GLOSSARY.md"),
        ] {
            window.someone_else_does(move_to(number));
            window.read(making.diff(number));
            let room = window.picture_room(path, PATH[0]);
            let page = window.crop(room);
            assert!(page.pixels().any(|pixel| pixel.0 == PAGE.to_array()));
            pages.push(page);
        }
        for (one, other) in [(0, 1), (0, 2), (1, 2)] {
            let pairs = pages[one].pixels().zip(pages[other].pixels());
            let off = pairs.filter(|(a, b)| a != b).count();
            assert!(off > 15, "{one} and {other}: {off}");
        }
    }

    /// What is gone is told by its dashes, and not only by a colour that is missing.
    #[test]
    fn what_is_gone_has_dashes_and_no_fill() {
        let edge = |picture: &RgbaImage, color: Color32| {
            // Down the left side, which is straight between the corners.
            let row = |y| (0..4).any(|x| picture.get_pixel(x, y).0 == color.to_array());
            (4..12).map(row).collect::<Vec<_>>()
        };
        for status in [FileStatus::Modified, FileStatus::Deleted] {
            let is_gone = status == FileStatus::Deleted;
            let mut window = window_with(&Making::of(vec![file_with(status)]));
            let room = window.picture_room("src/a.rs", PATH[0]);
            let picture = window.crop(room);
            assert_eq!(has(&window.colors_in(room), PAGE), !is_gone);
            let edge = edge(&picture, look::SECONDARY_TEXT);
            assert_eq!(edge.contains(&false), is_gone, "{edge:?}");
            assert!(edge.contains(&true));
        }
        for (words, made) in functions_of_d_129() {
            let is_gone = words == "Function removed";
            let mut window = window_with(&Making::of(vec![made]));
            let room = window.picture_room("it", CHANGE[0]);
            let picture = window.crop(room);
            let green = picture.pixels().filter(|its| its.0 == BLOCK.to_array());
            assert_eq!(green.count() < 100, is_gone, "{words}");
            // Beside the letter.
            let inside = picture.get_pixel(3, 4).0;
            let expected = if is_gone { look::TILE } else { BLOCK };
            assert_eq!(inside, expected.to_array(), "{words}");
            let edge = edge(&picture, BLOCK);
            assert_eq!(edge.contains(&false), is_gone, "{words}: {edge:?}");
        }
    }
}

mod rows {
    use super::*;

    /// The place of all that is drawn of this text, which goes on over several rows.
    fn rows_of(window: &Window, text: &str) -> Vec<Rect> {
        let mut left = text;
        let mut places = Vec::new();
        for (piece, at) in window.drawn() {
            if let Some(rest) = left.strip_prefix(&*piece).filter(|_| !piece.is_empty()) {
                left = rest;
                places.push(at);
            }
        }
        assert_eq!(left, "", "{:?}", window.drawn());
        places
    }

    #[test]
    fn a_long_path_and_a_long_name_go_on_beside_their_picture() {
        let path = format!("src/{}end.rs", "a_folder/".repeat(20));
        let name = "n".repeat(150);
        for width in [440.0, 300.0, 212.0] {
            let making = Making::of(vec![functions(&path, &name, 2)]);
            let mut window = window(making.state());
            window.harness.state_mut().diff_width = width;
            window.harness.run();
            window.read(making.diff(1));
            let name = format!("{name}_0");
            for (text, [picture, left]) in [(&path, PATH), (&name, CHANGE)] {
                let rows = rows_of(&window, text);
                // The picture isn't there again.
                let at = pos2(window.left() + picture, rows[1].min.y + 1.0);
                let below = window.colors_in(Rect::from_min_size(at, vec2(PICTURE, PICTURE)));
                assert!(!has(&below, PAGE) && !has(&below, BLOCK), "{width}");
                assert!(rows.len() > 2, "{width}: {rows:?}");
                for (i, row) in rows.iter().enumerate() {
                    assert_eq!(row.min.x - window.left(), left, "{width}: {i}");
                    assert!(row.max.x <= WINDOW[0], "{width}: {i}");
                    assert_eq!((row.min.y - rows[0].min.y).round(), i as f32 * ROW);
                }
            }
        }
    }

    #[test]
    fn the_longest_words_go_on_under_the_name_in_the_narrowest_pane() {
        let [_, _, (words, made), ..] = functions_of_d_129();
        assert_eq!(words, SIGNATURE);
        let making = Making::of(vec![made]);
        let mut window = window(making.state());
        window.harness.state_mut().diff_width = 212.0;
        window.harness.run();
        window.read(making.diff(1));
        let rows = rows_of(&window, words);
        assert!(rows.len() > 1, "{rows:?}");
        for (i, row) in rows.iter().enumerate() {
            assert_eq!(row.min.x - window.left(), CHANGE[1], "{i}");
            assert!(row.max.x <= WINDOW[0] - 5.0, "{i}: {row}");
        }
    }

    /// The window is never so narrow that the diff has less than 212.
    #[test]
    fn nothing_stands_on_the_number_of_lines() {
        let mut made = functions("src/a.rs", &"n".repeat(60), 1);
        let many = |sign: &str| vec![format!("{sign}    more"); 122];
        made.rows.splice(1..1, [many("-"), many("+")].concat());
        made.functions[0].rows.end += 244;
        made.rows.extend([" ".to_owned()]);
        let outside = |sign: &str| vec![format!("{sign}outside"); 123];
        made.rows.extend([outside("-"), outside("+")].concat());
        let making = Making::of(vec![made]);
        for width in [440.0, 300.0, 212.0] {
            let mut window = window(making.state());
            window.harness.state_mut().diff_width = width;
            window.harness.run();
            window.read(making.diff(1));
            // Without the lines of the first the rows of both are in view.
            let (first, _) = window.arrows().swap_remove(0);
            window.switch(&first);
            let drawn = window.drawn();
            let counts = drawn.iter().filter(|(text, _)| text == "+123 −123");
            let counts: Vec<_> = counts.map(|(_, at)| *at).collect();
            assert_eq!(counts.len(), 2, "{width}");
            for count in counts {
                let row = window.row_at(count.center().y);
                let (last, before) = row.split_last().unwrap();
                assert!(!before.is_empty() || last.1 != count, "{width}");
                for (text, at) in row.iter().filter(|(_, at)| *at != count) {
                    assert!(at.max.x < count.min.x, "{width}: {text}");
                }
            }
        }
    }

    #[test]
    fn a_click_on_the_words_switches_the_change_they_are_about() {
        let making = pull_request_565();
        let mut window = window_with(&making);
        let words = window.place_of("Its code changed");
        window.harness.hover_at(words.center());
        for pressed in [true, false] {
            let button = egui::Event::PointerButton {
                pos: words.center(),
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            };
            window.harness.input_mut().events.push(button);
            window.harness.step();
        }
        window.harness.run();
        assert_eq!(open(&window, &making), [0]);
        assert_eq!(window.focused().as_deref(), Some(ROUTED));
        let row = window.arrow(ROUTED).rect();
        assert_eq!(row.height(), 2.0 * ROW);
    }
}

mod words {
    use super::*;

    const DESIGN: &str = include_str!("../../../../development/design/pull-request-view.md");

    /// The first five rows of the table, for a Function of code and for one of a File of tests.
    #[test]
    fn what_happened_to_a_function_stands_in_its_own_row_under_the_name() {
        for (words, mut made) in functions_of_d_129() {
            for path in ["src/a.rs", "tests/a.rs"] {
                made.path = path.to_owned();
                let window = window_with(&Making::of(vec![made.clone()]));
                let name = window.place_of("it");
                let said = window.place_of(words);
                assert_eq!(said.min.x, name.min.x, "{words}");
                assert_eq!((said.min.y - name.min.y).round(), ROW, "{words}");
                assert_eq!(window.row_at(said.center().y).len(), 1, "{words}");
                assert_eq!(window.color_of("it"), look::TEXT);
                assert_eq!(window.color_of(words), look::SECONDARY_TEXT);
                let (told, _) = &window.arrows()[0];
                let start = format!("function it, {}, +", small(words));
                assert!(told.starts_with(&start), "{told}");
                assert!(DESIGN.contains(&format!("`{words}`")), "{words}");
            }
        }
    }

    #[test]
    fn where_a_new_function_came_from_stands_there_too() {
        for (kind, words) in [
            (OriginKind::Moved, "New function, moved from publishPage"),
            (
                OriginKind::Copied,
                "New function. Most of its code is from publishPage",
            ),
        ] {
            let window = window_with(&that_came_from("publishPage", kind));
            let [name, said] = ["it", words].map(|text| window.place_of(text));
            assert_eq!(said.min.x, name.min.x, "{words}");
            assert_eq!((said.min.y - name.min.y).round(), ROW, "{words}");
            assert_eq!(window.color_of(words), look::SECONDARY_TEXT);
            let told = format!("function it, {}, +2 −0", small(words));
            assert_eq!(window.arrows()[0].0, told);
            // The lines of what is new are all there, as before.
            assert!(window.drawn().iter().any(|(text, _)| text == "fn it() {"));
            assert!(DESIGN.contains(&format!("`{words}`")), "{words}");
        }
    }

    #[test]
    fn what_happened_to_a_file_stands_in_its_own_row_under_the_path() {
        let from = path("old/Path.rs");
        for (status, words) in [
            (FileStatus::Added, "New file"),
            (FileStatus::Deleted, "File deleted"),
            (FileStatus::Renamed { from }, "Moved from old/Path.rs"),
        ] {
            let mut window = window_with(&Making::of(vec![file_with(status)]));
            let room = window.picture_room(words, PATH[0]).shrink(1.0);
            let colors = window.colors_in(room);
            assert_eq!(colors, [look::TILE.to_array()].into(), "{words}");
            let path = window.place_of("src/a.rs");
            let said = window.place_of(words);
            assert_eq!(said.min.x, path.min.x, "{words}");
            assert_eq!((said.min.y - path.min.y).round(), ROW, "{words}");
            assert_eq!(window.color_of(words), look::SECONDARY_TEXT);
            let told = window.diff();
            assert_eq!(told[..2], ["file src/a.rs", words]);
            assert!(told[2].starts_with("All of this file, "), "{}", told[2]);
        }
        for words in [
            "`New file`",
            "`File deleted`",
            "`Moved from old/path.rs`",
            "`Rest of the file`",
            "`All of this file`",
            "`file src/a.rs`",
            "`function claims_for_routed, its code changed, +3 −8`",
        ] {
            assert!(DESIGN.contains(words), "{words}");
        }
    }

    #[test]
    fn a_step_with_one_change_tells_it_with_its_kind_too() {
        let making = Making::of(vec![functions("src/a.rs", "only", 1)]);
        let window = window_with(&making);
        let told = "function only_0, its code changed, +1 −1";
        assert_eq!(window.arrows(), [(told.to_owned(), true)]);
    }
}

mod the_bar {
    use super::*;

    /// The picture in the row of the bar, by its colours.
    fn picture(window: &mut Window, name: &str) -> BTreeSet<[u8; 4]> {
        let place = window.place_of(name);
        assert_eq!(place.min.x - window.left(), 12.0 + PICTURE + 5.0, "{name}");
        let room = window.picture_room(name, 12.0);
        window.colors_in(room)
    }

    #[test]
    fn the_picture_stands_before_the_name_and_its_kind_is_told() {
        let mut made = functions("src/a.rs", "one", 1);
        made.rows.push("+use outside;".to_owned());
        let making = Making::of(vec![made]);
        let mut window = window_with(&making);
        for (name, fill) in [("one_0", BLOCK), ("a.rs, rest of the file", PAGE)] {
            window.click("Next change");
            window.serve_diff(&making);
            assert!(has(&picture(&mut window, name), fill), "{name}");
            // It is in the middle of the row, as the name is. The line of a page is blurred a bit.
            let mut room = window.picture_room(name, 12.0);
            room.min.y = room.min.y.floor();
            room.max.y = room.min.y + 1.0;
            let above = room.translate(vec2(0.0, -1.0));
            let is_pane = |colors: BTreeSet<_>| colors == [look::PANE.to_array()].into();
            assert!(!is_pane(window.colors_in(room)), "{name}");
            assert!(fill == PAGE || is_pane(window.colors_in(above)), "{name}");
            let kind = if fill == PAGE { "file" } else { "function" };
            assert!(window.tells(&format!("{kind} {name}")));
        }
        window.click("Unfold all");
        window.serve_diff(&making);
        window
            .harness
            .state_mut()
            .panes
            .select(&BlockId::file(&path("src/a.rs")));
        window.harness.run();
        let row = window.button("Next change").rect().max.y + NAME / 2.0;
        let its = window.row_at(row);
        assert_eq!(its.len(), 1);
        assert_eq!(its[0].0, "src/a.rs");
        let room = Rect::from_center_size(
            pos2(window.left() + 20.0, its[0].1.center().y),
            vec2(PICTURE, PICTURE),
        );
        assert!(has(&window.colors_in(room), PAGE));
    }

    /// Which pixels are of the page and which of its lines, whatever is behind it.
    fn page(window: &mut Window, text: &str, left: f32) -> Vec<[bool; 2]> {
        let mut room = window.picture_room(text, left);
        room.min.y = room.min.y.floor();
        let picture = window.crop(Rect::from_min_size(room.min, vec2(PICTURE, PICTURE)));
        let is = |its: &image::Rgba<u8>, color: Color32| its.0 == color.to_array();
        let pixels = picture.pixels();
        let pixels = pixels.map(|its| [is(its, PAGE), is(its, look::SECONDARY_TEXT)]);
        pixels.collect()
    }

    /// For the only change that is open and for a File that is selected on the map.
    #[test]
    fn a_file_has_the_page_there_that_stands_before_its_path() {
        let mut pages = Vec::new();
        for (at, status) in [
            ("src/a.rs", FileStatus::Modified),
            ("src/a.rs", FileStatus::Deleted),
            ("tests/a.rs", FileStatus::Modified),
            ("docs/a.md", FileStatus::Modified),
        ] {
            let mut made = file_with(status);
            made.path = at.to_owned();
            // Another one, so that there is something to choose.
            let mut other = file_with(FileStatus::Modified);
            other.path = at.replace("/a.", "/b.");
            let making = Making::of(vec![made, other]);
            let mut window = window_with(&making);
            let expected = page(&mut window, at, PATH[0]);
            assert!(!pages.contains(&expected), "{at} looks like another one");
            window.click("Next change");
            window.serve_diff(&making);
            let name = at.split('/').next_back().unwrap();
            let shown = page(&mut window, &format!("{name}, all of this file"), 12.0);
            assert!(shown == expected, "{at}, shown");

            // In a window of its own its path is in the bar first.
            let mut window = window_with(&making);
            window
                .harness
                .state_mut()
                .panes
                .select(&BlockId::file(&path(at)));
            window.harness.run();
            let bar = window.button("Next change").rect().max.y;
            assert!((bar..bar + NAME).contains(&window.place_of(at).center().y));
            assert!(page(&mut window, at, 12.0) == expected, "{at}, selected");
            pages.push(expected);
        }
    }

    #[test]
    fn a_removed_function_has_its_dashes_there_too() {
        let [_, (_, made), ..] = functions_of_d_129();
        let making = Making::of(vec![made]);
        let mut window = window_with(&making);
        window.click("Next change");
        window.serve_diff(&making);
        let row = window.button("Next change").rect().max.y + NAME / 2.0;
        let name = window.row_at(row)[0].1;
        let at = pos2(window.left() + 12.0, name.center().y - PICTURE / 2.0);
        let picture = window.crop(Rect::from_min_size(at, vec2(PICTURE, PICTURE)));
        assert_eq!(picture.get_pixel(3, 4).0, look::PANE.to_array());
        assert!(picture.pixels().any(|its| its.0 == BLOCK.to_array()));
    }

    #[test]
    fn so_has_a_deleted_file_that_is_selected_on_the_map() {
        let kept = functions("src/b.rs", "one", 1);
        let making = Making::of(vec![file_with(FileStatus::Deleted), kept]);
        let mut window = window_with(&making);
        for (name, is_gone) in [("src/a.rs", true), ("src/b.rs", false)] {
            window
                .harness
                .state_mut()
                .panes
                .select(&BlockId::file(&path(name)));
            window.harness.run();
            let row = window.button("Next change").rect().max.y + NAME / 2.0;
            let its = window.row_at(row);
            assert_eq!(its[0].0, name);
            let at = pos2(window.left() + 12.0, its[0].1.center().y - PICTURE / 2.0);
            let room = Rect::from_min_size(at, vec2(PICTURE, PICTURE));
            assert_eq!(has(&window.colors_in(room), PAGE), !is_gone, "{name}");
        }
    }
}

mod security {
    use super::*;

    /// A row that says what happened has the colour for that, and one with a name never has it.
    #[test]
    fn given_a_name_with_our_own_words_then_it_can_not_be_taken_for_them() {
        for name in [
            "New function",
            " Its code changed",
            "Function removed\n",
            "it\nNew function",
            "\u{202e}New file\u{200b} ",
            "function it, new function",
        ] {
            let mut made = functions("src/a.rs", "x", 2);
            made.functions[0].name = name.to_owned();
            let window = window_with(&Making::of(vec![made]));
            let first = window.arrow(&window.arrows()[0].0.clone()).rect();
            assert_eq!(first.height(), 2.0 * ROW, "{name:?}");
            let row = window.row_at(first.min.y + ROW / 2.0);
            let pieces = row.iter().map(|(text, _)| text.as_str());
            let pieces = pieces.filter(|text| !["+1 −1", "Open its map", "Map"].contains(text));
            let shown = name
                .replace('\n', "[U+000A]")
                .replace('\u{202e}', "[U+202E]")
                .replace('\u{200b}', "[U+200B]");
            assert_eq!(pieces.collect::<String>(), shown, "{name:?}");
            let told = &window.arrows()[0].0;
            let expected = format!("function {shown}, its code changed, +1 −1");
            assert_eq!(told, &expected);
            // Below it stands what happened, and nothing else.
            let below = window.row_at(first.max.y - ROW / 2.0);
            assert_eq!(below.len(), 1, "{name:?}");
            assert_eq!(below[0].0, "Its code changed");
        }
    }

    /// Its marks stand as numbers, and it takes the rows that it needs, all beside the picture.
    #[test]
    fn given_an_old_name_with_marks_or_1_000_letters_then_it_is_shown_as_any_name_is() {
        let old = format!("a\u{202e}b{}", "x".repeat(1_000));
        for kind in [OriginKind::Moved, OriginKind::Copied] {
            let making = that_came_from(&old, kind);
            let window = window_with(&making);
            let arrow = window.arrows().swap_remove(0).0;
            let place = window.arrow(&arrow).rect();
            let drawn = window.drawn().into_iter();
            let its = drawn.filter(|(_, at)| place.contains(at.center()));
            let its: Vec<_> = its.filter(|(_, at)| at.min.y > place.min.y + ROW).collect();
            let shown: String = its.iter().map(|(text, _)| text.as_str()).collect();
            let shown = shown.replace(' ', "");
            let whole = format!("from a[U+202E]b{}", "x".repeat(1_000)).replace(' ', "");
            assert!(shown.ends_with(&whole), "{shown}");
            for (text, at) in &its {
                assert!(at.min.x - window.left() >= CHANGE[1] - 0.5, "{text}");
                assert!(at.max.x <= place.max.x, "{text}");
            }
            assert!(!arrow.contains('\u{202e}') && arrow.contains("from a[U+202E]bxx"));
            assert!(arrow.ends_with("xx, +2 −0"), "{arrow}");
        }
    }

    /// A long name can be broken so that one of its rows is one of our sentences.
    #[test]
    fn given_a_name_that_wraps_to_our_words_then_its_colour_says_that_it_is_a_name() {
        let made = |before: usize| {
            let mut made = functions("src/a.rs", "x", 2);
            made.functions[0].name = format!("{} New function", "n".repeat(before));
            window_with(&Making::of(vec![made]))
        };
        let is_alone = |window: &Window| {
            let drawn = window.drawn();
            drawn.iter().any(|(text, _)| text == "New function")
        };
        let window = (20..60).map(made).find(is_alone).unwrap();
        assert_eq!(window.color_of("New function"), look::TEXT);
        assert_eq!(window.color_of("Its code changed"), look::SECONDARY_TEXT);
    }

    #[test]
    fn given_a_file_called_as_our_words_then_they_stand_below_it_all_the_same() {
        for name in ["New file", "File deleted", "file a", "All of this file"] {
            let mut made = file_with(FileStatus::Added);
            made.path = name.to_owned();
            let window = window_with(&Making::of(vec![made]));
            let told = window.diff();
            let expected = [&*format!("file {name}"), "New file"];
            assert_eq!(told[..2], expected);
            let path = window.place_of(name);
            assert_eq!(window.color_of(name), look::TEXT);
            let below = window.row_at(path.center().y + ROW);
            assert_eq!(below[0].0, "New file");
        }
    }

    /// Of a File only the end in another colour would tell it, so the bar has a picture.
    #[test]
    fn given_a_function_called_as_the_rest_of_a_file_then_the_bar_calls_it_a_function() {
        let name = "a.rs, rest of the file";
        let mut made = functions("src/a.rs", "x", 2);
        made.functions[0].name = name.to_owned();
        let making = Making::of(vec![made]);
        let mut window = window_with(&making);
        window.click("Next change");
        window.serve_diff(&making);
        assert!(window.tells(&format!("function {name}")));
        assert!(!window.tells(&format!("file {name}")));
        let room = window.picture_room(name, 12.0);
        let colors = window.colors_in(room);
        assert!(has(&colors, BLOCK) && !has(&colors, PAGE));
    }
}
