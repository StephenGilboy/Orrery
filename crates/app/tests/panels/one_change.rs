//! Reading one change at a time: the bar, the arrows, and which answers count.

use core_rules::model::FileStatus;
use service::api::queries::FileLines;

use super::answers::made::{MadeFunction, path};
use super::*;

const CALL: &str = "function claims_for_call, only the comment above it changed, +7 −6";
const ROUTED: &str = "function claims_for_routed, its code changed, +3 −8";
/// The arrow of the first File of [`eight`].
const FILE: &str = "file src/a.rs, +7 −7";
const READING: &str = "Reading the diff";

#[path = "annotated.rs"]
mod annotated;
mod buttons;
#[path = "folding.rs"]
mod folding;
#[path = "in_part.rs"]
mod in_part;
mod looks;
mod named;
mod notes;
mod place;
mod selected;
mod start;
mod to_map;
mod way;

/// A File of so many changed Functions, `one_0` and so on, each with a line for another. All that
/// is between them stays.
fn functions(path: &str, name: &str, count: usize) -> Made {
    let mut made = Made::new(path, 0, &[]);
    for i in 0..count {
        let name = format!("{name}_{i}");
        let start = made.rows.len();
        let first = format!(" fn {name}() {{");
        let rows = [&first, "-    old", "+    new", " }", " "];
        made.rows.extend(rows.map(str::to_owned));
        let rows = start..start + 4;
        made.functions.push(MadeFunction { name, rows, doc: 0 });
    }
    made
}

/// Eight changes in two Files, the last of them a hundred new lines outside any Function.
fn eight() -> Making {
    let many = functions("src/a.rs", "one", 7);
    Making::of(vec![many, Made::counted("src/b.rs", 0, 100)])
}

fn window_with(making: &Making) -> Window {
    let mut window = window(making.state());
    window.read(making.diff(1));
    window
}

/// The ids of all changes of Step 1, in the order of the diff.
fn ids(making: &Making) -> Vec<BlockId> {
    let files = making.diff(1).files.into_iter();
    let changes = files.flat_map(|file| file.changes);
    changes.map(|change| change.id).collect()
}

/// How many rows are between these two places.
fn rows_between(above: Rect, below: Rect) -> f32 {
    (below.min.y - above.max.y) / 18.0
}

/// How many rows the lines of `claims_for_call` take in #565.
const LINES_OF_CALL: f32 = 25.0;

/// Which changes of Step 1 are open.
fn open(window: &Window, making: &Making) -> Vec<usize> {
    let folded = window.harness.state().panes.folded();
    let ids = ids(making);
    assert!(folded.iter().all(|id| ids.contains(id)));
    let open = (0..ids.len()).filter(|i| !folded.contains(&ids[*i]));
    open.collect()
}

impl Window {
    /// The service answers what was asked for last.
    fn serve_diff(&mut self, making: &Making) {
        let wanted = self.harness.state().asked.last.clone().unwrap();
        self.answer(&wanted, making);
    }

    fn answer(&mut self, wanted: &DiffAsk, making: &Making) {
        let panes = &mut self.harness.state_mut().panes;
        panes.read(wanted, Ok(making.answer(wanted)));
        self.harness.run();
    }

    fn fail(&mut self, wanted: &DiffAsk) {
        let panes = &mut self.harness.state_mut().panes;
        panes.read(wanted, Err(ReadError::NotOpen));
        self.harness.run();
    }

    /// Everything that was asked for since the last time.
    fn asks(&mut self) -> Vec<DiffAsk> {
        std::mem::take(&mut self.harness.state_mut().asked.diffs)
    }

    /// The arrow of every change, and whether that is open. A File with none but lines outside
    /// every function has one for both.
    fn arrows(&self) -> Vec<(String, bool)> {
        let all = self.all_arrows();
        let has_more = |told: &str| all.iter().any(|(_, of, _)| of.as_deref() == Some(told));
        let without = |told: &str| without_lines(told.trim_end_matches(selected::SHOWN));
        let its = all.iter().filter(|(told, _, _)| !has_more(&without(told)));
        its.map(|(told, _, is_open)| (told.clone(), *is_open))
            .collect()
    }

    /// Every arrow, the File that it says it is in, and whether what is under it is open.
    fn all_arrows(&self) -> Vec<(String, Option<String>, bool)> {
        let nodes = self.diff_pane().children_recursive();
        let its = nodes.filter_map(|node| {
            let node = node.accesskit_node();
            let is_open = node.data().is_expanded()?;
            assert_eq!(node.role(), Role::Button);
            Some((node.label()?, node.description(), is_open))
        });
        its.collect()
    }

    fn are_open(&self) -> Vec<bool> {
        self.arrows().into_iter().map(|(_, is)| is).collect()
    }

    fn arrow<'a>(&'a self, name: &'a str) -> Node<'a> {
        self.button(name)
    }

    /// Whether the arrow in the row of this name points down, and not to the right. Its middle is so
    /// far from the left edge of the pane.
    fn points_down(&mut self, name: &str, middle: u32) -> bool {
        let corner = self.arrow(name).rect().left_top();
        let picture = self.picture();
        let pixel = |right: i32, down: i32| {
            let x = corner.x as i32 + middle as i32 + right;
            let y = corner.y as i32 + 9 + down;
            picture.get_pixel(x as u32, y as u32).0
        };
        assert_eq!(pixel(0, 0), look::SECONDARY_TEXT.to_array(), "{name}");
        let is_down = pixel(2, -3) == look::SECONDARY_TEXT.to_array();
        assert!(is_down || pixel(2, -3) == look::TILE.to_array(), "{name}");
        is_down
    }

    fn whole_box(&self) -> Node<'_> {
        self.harness.get_by_role_and_label(Role::CheckBox, WHOLE)
    }

    /// As a screen reader presses it, which can be out of view too.
    fn switch(&mut self, name: &str) {
        self.arrow(name).click_accesskit();
        self.harness.run();
    }

    /// `Whole file` is pressed, and the service answers. From then on each choice is read anew.
    fn whole(&mut self, making: &Making) {
        self.press_whole();
        self.serve_diff(making);
        self.asks();
    }

    fn press_whole(&mut self) {
        self.whole_box().click_accesskit();
        self.harness.run();
    }

    fn is_whole(&self) -> bool {
        let node = self.whole_box().accesskit_node();
        node.toggled() == Some(Toggled::True)
    }

    /// The sentence of the bar.
    fn sentence(&self) -> String {
        self.diff()[0].clone()
    }

    fn is_dim(&self, name: &str) -> bool {
        self.button(name).accesskit_node().is_disabled()
    }

    fn focus(&mut self, name: &str) {
        self.button(name).focus();
        self.harness.run();
    }

    /// The top of what is scrolled.
    fn top(&self) -> f32 {
        // Below the row for the name of a change.
        self.button("Next change").rect().max.y + NAME + 12.0
    }

    /// This key goes down and stays there for so many frames, as the system tells it.
    fn hold(&mut self, key: Key, frames: usize) {
        for frame in 0..frames {
            self.key(key, true, frame > 0);
        }
        self.key(key, false, false);
    }

    fn key(&mut self, key: Key, pressed: bool, repeat: bool) {
        self.harness.input_mut().events.push(egui::Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat,
            modifiers: Modifiers::NONE,
        });
        self.harness.step();
    }
}

mod what_stands_there {
    use super::*;

    #[test]
    fn under_the_path_stands_each_change_with_what_happened_to_it_and_its_lines() {
        let mut window = window_with(&pull_request_565());
        assert_eq!(window.sentence(), "2 changes, none folded");
        let expected = [CALL, ROUTED].map(|name| (name.to_owned(), true));
        assert_eq!(window.arrows(), expected);
        let row = |name: &str| window.arrow(name).rect();
        let path = window.place_of(CALLS);
        assert_eq!(row(CALL).min.y, window.top() + 18.0);
        assert!(path.max.y <= row(CALL).min.y + 1.0);
        // The lines of each are right under it.
        assert_eq!(rows_between(row(CALL), row(ROUTED)), LINES_OF_CALL);
        let is_there = |text: &str, above: Rect, below: f32| {
            let drawn = window.drawn().into_iter();
            let mut its = drawn.filter(|(its, _)| its.starts_with(text));
            let (_, at) = its.next().unwrap();
            assert!(its.next().is_none(), "{text}");
            at.min.y > above.max.y - 1.0 && at.max.y < below + 1.0
        };
        let of_call = "/// They carry every Scope of the token";
        assert!(is_there(of_call, row(CALL), row(ROUTED).min.y));
        let of_routed = "/// Crate-private, so no caller can";
        assert!(is_there(of_routed, row(ROUTED), WINDOW[1]));
        // The name and the lines are in its first row, and what happened to it in the next.
        let its = row(ROUTED);
        let name = window.place_of("claims_for_routed");
        let words = window.place_of("Its code changed");
        let lines = window.place_of("+3 −8");
        assert!(its.expand(1.0).contains_rect(name) && its.expand(1.0).contains_rect(lines));
        assert_eq!((words.min.x, words.min.y), (name.min.x, name.min.y + 18.0));
        assert!(its.expand(1.0).contains_rect(words) && name.max.x < lines.min.x);
        assert!((its.max.x - lines.max.x - 5.0).abs() < 1.0);
        // A name could have the same words in it.
        assert_eq!(window.color_of("claims_for_routed"), look::TEXT);
        assert_eq!(window.color_of("Its code changed"), look::SECONDARY_TEXT);
        // The arrow stands left of the picture. It points down if its lines are there, and else to
        // the right.
        assert_eq!(
            [CALL, ROUTED].map(|name| window.points_down(name, 26)),
            [true; 2]
        );
        window.switch(CALL);
        let are_down = [CALL, ROUTED].map(|name| window.points_down(name, 26));
        assert_eq!(are_down, [false, true]);
        // So does that of a File, further left.
        let file = window.all_arrows()[0].0.clone();
        assert!(window.points_down(&file, 9));
        window.switch(&file);
        assert!(!window.points_down(&file, 9));
    }

    /// The words are those of the map and of the design page.
    #[test]
    fn each_kind_of_change_has_its_words() {
        let mut its = Made::new(
            "src/new.rs",
            40,
            &[
                (1, &["+fn added() {", "+}"]),
                (5, &["-fn removed() {", "-}"]),
                (
                    10,
                    &[
                        "-fn signature() {",
                        "+fn signature(a: u8) {",
                        "     1",
                        " }",
                    ],
                ),
                (20, &[" fn body() {", "-    1", "+    2", " }"]),
                (30, &["-/// Old", "+/// New", " fn doc() {", "     1", " }"]),
                (38, &["+use outside;"]),
            ],
        )
        .function("added", "fn added() {")
        .function("removed", "fn removed() {")
        .function("signature", "fn signature() {")
        .function("body", "fn body() {")
        .function("doc", "/// Old");
        let whole = Made::new("src/whole.rs", 3, &[(2, &["+use all;"])]);
        let from = path("src/old.rs");
        its.status = FileStatus::Renamed { from };
        let window = window_with(&Making::of(vec![its, whole]));
        let boxes = window.arrows();
        let told: Vec<_> = boxes.iter().map(|(told, _)| told.as_str()).collect();
        let expected = [
            "function added, new function, +2 −0",
            "function removed, function removed, +0 −2",
            "function signature, how it is called, or what it gives back, changed, +1 −1",
            "function body, its code changed, +1 −1",
            "function doc, only the comment above it changed, +1 −1",
            "Rest of the file, +1 −0",
            "file src/whole.rs, +1 −0",
        ];
        assert_eq!(told, expected);
        let design = include_str!("../../../../development/design/pull-request-view.md");
        for words in [
            "`Rest of the file`",
            "`All of this file`",
            "`2 changes, 1 folded`",
            "`2 changes, none folded`",
            "`Reading the diff`",
            "`function claims_for_routed, its code changed, +3 −8`",
        ] {
            assert!(design.contains(words), "{words}");
        }
    }

    #[test]
    fn a_file_without_hunks_counts_for_no_change() {
        let mut making = eight();
        let from = path("src/before.rs");
        let mut moved = Made::new("src/moved.rs", 3, &[]);
        moved.status = FileStatus::Renamed { from };
        making.files.push(moved);
        let window = window_with(&making);
        assert_eq!(window.arrows().len(), 8);
        assert_eq!(making.diff(1).files.len(), 3);
        assert_eq!(window.sentence(), "8 changes, none folded");
    }

    #[test]
    fn with_a_single_change_the_bar_has_only_whole_file_and_what_happened_stands_there() {
        let making = Making::of(vec![functions("src/a.rs", "only", 1)]);
        let mut window = window_with(&making);
        let told = "function only_0, its code changed, +1 −1";
        assert_eq!(window.arrows(), [(told.to_owned(), true)]);
        assert_eq!(window.diff()[0], "file src/a.rs");
        assert!(window.harness.query_by_label("Next change").is_none());
        assert!(window.harness.query_by_label("Fold all").is_none());
        assert!(window.harness.query_by_label("Unfold all").is_none());
        let whole = window.whole_box().rect();
        assert_eq!(whole.max.x.round(), WINDOW[0] - 12.0);
        // Its name is a step to the right of the path.
        let left = window.place_of("only_0").min.x;
        assert_eq!(left, window.place_of("src/a.rs").min.x + 21.0);
        window.focus_diff();
        window.press(Key::Space);
        assert_eq!(window.asked_for(), [1]);
        // Beside it stands that the diff is read, until it is there.
        assert!(!window.diff().contains(&READING.to_owned()));
        window.whole_box().click();
        window.harness.run();
        assert_eq!(window.sentence(), READING);
        assert!(window.place_of(READING).max.x < whole.min.x);
        window.serve_diff(&making);
        assert_eq!(window.diff()[0], "file src/a.rs");
        assert!(window.is_whole());
    }

    #[test]
    fn the_bar_stays_in_view_while_the_diff_scrolls_and_hides_what_is_behind_it() {
        let making = eight();
        let mut window = window_with(&making);
        let bar = |window: &Window| {
            let names = ["Unfold all", "Previous change", "Next change"];
            names.map(|name| window.button(name).rect())
        };
        let before = bar(&window);
        let sentence = window.place_of("8 changes, none folded");
        let above = |window: &mut Window| {
            let height = (window.top() - BAR) as u32;
            let picture = window.picture();
            image::imageops::crop_imm(&picture, 1_000, BAR as u32, 440, height).to_image()
        };
        let picture = above(&mut window);
        window.press(Key::Tab);
        window.focus_diff();
        window.press(Key::PageDown);
        assert!(!window.diff().contains(&"file src/a.rs".to_owned()));
        assert_eq!(bar(&window), before);
        assert_eq!(window.place_of("8 changes, none folded"), sentence);
        window.press(Key::ArrowDown);
        // But for the line of the focus around the pane.
        let inside = |image: &RgbaImage| {
            let (width, height) = image.dimensions();
            image::imageops::crop_imm(image, 5, 5, width - 10, height - 5).to_image()
        };
        let scrolled = above(&mut window);
        assert!(inside(&scrolled) == inside(&picture));
        // Up to the last row above the lines, wherever they are scrolled to.
        let edge = window.top() as u32 - 1;
        window.press(Key::PageDown);
        assert!(window.diff()[1..].iter().all(|told| told == "+line"));
        for _ in 0..6 {
            let picture = window.picture();
            let row = (1_010..1_430).map(|x| picture.get_pixel(x, edge).0);
            assert!(row.clone().all(|pixel| pixel == look::PANE.to_array()));
            window.harness.hover_at(pos2(1_200.0, 500.0));
            window.harness.event(egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, -5.0),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Unknown,
                modifiers: Modifiers::NONE,
            });
            window.harness.run_steps(20);
        }
    }

    /// Each row of it that has no room for all goes on in the next one.
    #[test]
    fn in_a_narrow_pane_nothing_of_the_bar_is_beside_it_or_on_something_else() {
        for width in [440.0, 280.0, 200.0, 140.0, 60.0, 10.0, 1.0] {
            let making = eight();
            let mut window = window(making.state());
            window.harness.state_mut().diff_width = width;
            window.harness.run();
            window.read(making.diff(1));
            let names = ["Unfold all", "Previous change", "Next change"];
            let places = names.map(|name| window.button(name).rect());
            for (i, place) in places.iter().enumerate() {
                assert!(place.is_finite(), "{width}: {place}");
                if width >= 140.0 {
                    let left = WINDOW[0] - width;
                    assert!(place.min.x >= left && place.max.x <= WINDOW[0], "{width}");
                    let sentence = window.place_of("8 changes, none folded");
                    assert!(!place.intersects(sentence), "{width}");
                }
                for other in &places[..i] {
                    assert!(!place.intersects(*other), "{width}: {place} and {other}");
                }
            }
            for key in [Key::Tab, Key::Space, Key::Tab, Key::Space, Key::PageDown] {
                window.press(key);
            }
        }
    }

    #[test]
    fn nothing_moves_in_the_bar_while_it_says_that_the_diff_is_read() {
        let making = eight();
        let mut window = window_with(&making);
        let places = |window: &Window| {
            let names = ["Unfold all", "Previous change", "Next change"];
            names.map(|name| window.button(name).rect())
        };
        // Among them is one in which one sentence has room beside the button and the other hasn't.
        window.whole(&making);
        for width in (200..260).step_by(5) {
            window.harness.state_mut().diff_width = width as f32;
            let (told, _) = window.arrows().swap_remove(0);
            window.switch(&told);
            assert_eq!(window.sentence(), READING);
            let reading = places(&window);
            window.serve_diff(&making);
            assert_eq!(places(&window), reading, "{width}");
        }
    }

    #[test]
    fn it_can_be_drawn_in_a_window_of_any_height() {
        for height in [1.0, 30.0, 62.0, 100.0, 170.0] {
            let making = eight();
            let mut window = window_of(making.state(), [1_440.0, height]);
            window.read(making.diff(1));
            window.focus("Next change");
            window.press(Key::Space);
            window.serve_diff(&making);
            assert_eq!(open(&window, &making), [0], "{height}");
        }
    }
}

mod choosing {
    use super::*;

    /// The lines of all changes are there, so nothing is read for it (D-130).
    #[test]
    fn an_arrow_folds_the_change_at_once_and_the_same_again_opens_it() {
        let making = pull_request_565();
        let mut window = window_with(&making);
        let all = window.diff();
        window.asks();
        let is_of_call = |told: &String| told.contains("called Tool");
        assert!(all.iter().any(is_of_call));

        window.arrow(CALL).click_accesskit();
        window.harness.step();
        window.harness.step();
        assert_eq!(open(&window, &making), [1]);
        assert_eq!(window.are_open(), [false, true]);
        assert_eq!(window.sentence(), "2 changes, 1 folded");
        assert!(!window.diff().iter().any(is_of_call));
        let row = |name| window.arrow(name).rect();
        assert_eq!(row(ROUTED).min.y, row(CALL).max.y);

        window.switch(CALL);
        assert_eq!(window.diff(), all);
        assert_eq!(window.are_open(), [true, true]);
        assert_eq!(window.asks(), []);
        assert_eq!(window.asked(), [], "no command is sent for it");
    }

    /// The lines of a whole File stand once below all its changes, and are marked anew.
    #[test]
    fn with_the_whole_file_the_arrow_follows_at_once_and_the_lines_when_they_are_read() {
        let making = pull_request_565();
        let mut window = window_with(&making);
        window.whole(&making);
        let all = window.diff();
        let row = |window: &Window, name| window.arrow(name).rect();
        assert_eq!(row(&window, ROUTED).min.y, row(&window, CALL).max.y);

        window.switch(CALL);
        assert_eq!(open(&window, &making), [1]);
        assert_eq!(window.asks().len(), 1);
        assert_eq!(window.are_open(), [false, true]);
        assert_eq!(window.sentence(), READING);
        assert_eq!(window.diff()[1..], all[1..]);

        window.serve_diff(&making);
        assert_eq!(window.are_open(), [false, true]);
        assert_eq!(window.sentence(), "2 changes, 1 folded");
        assert_ne!(window.diff(), all);

        window.switch(CALL);
        window.serve_diff(&making);
        assert_eq!(window.diff(), all);
        assert_eq!(window.are_open(), [true, true]);
        assert_eq!(window.asks().len(), 1);
        assert_eq!(window.asked(), [], "no command is sent for it");
    }

    /// What comes then is the whole File with this choice, and no answer to another one.
    #[test]
    fn a_change_folded_while_the_whole_file_is_read_is_folded_in_it() {
        let making = pull_request_565();
        let mut window = window_with(&making);
        window.asks();
        window.press_whole();
        window.switch(CALL);
        // Those that are there follow at once.
        let row = |window: &Window, name| window.arrow(name).rect();
        assert_eq!(row(&window, ROUTED).min.y, row(&window, CALL).max.y);
        let asks = window.asks();
        let [all, one] = &asks[..] else {
            panic!("two are asked for: {asks:?}")
        };
        window.answer(all, &making);
        assert_eq!(window.sentence(), READING);
        window.answer(one, &making);
        assert_eq!(window.sentence(), "2 changes, 1 folded");
        assert_eq!(window.are_open(), [false, true]);
        let folded = ids(&making)[..1].iter().cloned().collect();
        let annotated = vec![];
        assert_eq!(one.lines, AskedLines::WholeFile { folded, annotated });
        assert!(window.diff().len() > 30, "it is the whole File");
    }

    /// They stand as their answer has them, and not as `Whole file` is ticked.
    #[test]
    fn while_the_whole_file_is_read_the_lines_that_are_there_stay_under_their_change() {
        let making = pull_request_565();
        let mut window = window_with(&making);
        window.press_whole();
        window.switch(ROUTED);
        assert_eq!(window.sentence(), READING);
        let [call, routed] = [CALL, ROUTED].map(|name| window.arrow(name).rect());
        assert_eq!(rows_between(call, routed), LINES_OF_CALL);
        // And the other way round: those of a whole File stand below all changes.
        window.serve_diff(&making);
        window.press_whole();
        window.switch(ROUTED);
        let [call, routed] = [CALL, ROUTED].map(|name| window.arrow(name).rect());
        assert_eq!(rows_between(call, routed), 0.0);
    }

    #[test]
    fn next_and_previous_walk_through_the_eight_changes_and_stop_at_the_ends() {
        let making = eight();
        let mut window = window_with(&making);
        assert!(!window.is_dim("Next change") && !window.is_dim("Previous change"));
        for at in 0..8 {
            window.click("Next change");
            assert_eq!(open(&window, &making), [at]);
            window.serve_diff(&making);
            assert_eq!(window.sentence(), "8 changes, 7 folded");
            assert_eq!(window.is_dim("Next change"), at == 7);
            assert_eq!(window.is_dim("Previous change"), at == 0);
        }
        window.asks();
        window.click("Next change");
        assert_eq!(window.asks(), []);
        assert_eq!(window.focused().as_deref(), Some("Next change"));

        window.click("Unfold all");
        window.serve_diff(&making);
        for at in (0..8).rev() {
            window.click("Previous change");
            assert_eq!(open(&window, &making), [at]);
            window.serve_diff(&making);
        }
        window.asks();
        window.click("Previous change");
        assert_eq!(window.asks(), []);
    }

    #[test]
    fn with_three_of_the_eight_shown_each_starts_over() {
        let making = eight();
        for (name, to) in [("Next change", 0), ("Previous change", 7)] {
            let mut window = window_with(&making);
            for at in [0, 2, 3, 6, 7] {
                let (told, _) = window.arrows().swap_remove(at);
                window.switch(&told);
            }
            assert_eq!(open(&window, &making), [1, 4, 5]);
            window.serve_diff(&making);
            assert_eq!(window.sentence(), "8 changes, 5 folded");
            window.click(name);
            assert_eq!(open(&window, &making), [to]);
        }
    }

    #[test]
    fn with_every_change_folded_the_paths_and_arrows_stay_and_unfold_all_brings_all_back() {
        let making = eight();
        let mut window = window_with(&making);
        let all = window.diff();
        assert!(window.is_dim("Unfold all"));
        window.click("Unfold all");
        assert_eq!(window.asks().len(), 1, "that is the first one");
        for (told, _) in window.arrows() {
            window.switch(&told);
        }
        window.serve_diff(&making);
        let expected = ["8 changes, all folded", "file src/a.rs", "file src/b.rs"];
        assert_eq!(window.diff(), expected);
        assert_eq!(window.are_open(), [false; 8]);
        assert!(!window.is_dim("Next change") && !window.is_dim("Unfold all"));

        window.click("Unfold all");
        window.serve_diff(&making);
        // The last arrow was brought into view, and its place at the top is still remembered.
        window.press(Key::PageUp);
        assert_eq!(window.diff(), all);
        assert_eq!(window.are_open(), [true; 8]);
        assert_eq!(window.focused().as_deref(), Some("Unfold all"));
    }

    /// The last change has a hundred lines, so its first can stand at the top.
    #[test]
    fn next_goes_to_the_first_line_of_the_change_or_as_near_as_the_pane_scrolls() {
        let making = eight();
        let mut window = window_with(&making);
        window.click("Previous change");
        assert_eq!(window.diff()[1], "+line", "its lines are there");
        let first = window.place_of("11");
        assert!((first.min.y - window.top()).abs() < 5.0, "{first}");

        // What is there of the seventh fits in the pane, in the first frame already.
        window.button("Previous change").click();
        window.harness.step();
        window.harness.step();
        assert_eq!(window.diff()[1], "file src/a.rs");
        window.harness.run();
        assert_eq!(window.diff()[1], "file src/a.rs");
        // Where you scroll to then is yours.
        window.click("Next change");
        assert_eq!(window.diff()[1], "+line");
        window.press(Key::PageUp);
        assert_eq!(window.diff()[1], "file src/a.rs");
        window.harness.run();
        assert_eq!(window.diff()[1], "file src/a.rs");
    }

    #[test]
    fn with_the_whole_file_next_waits_for_the_lines() {
        let making = eight();
        let mut window = window_with(&making);
        window.whole(&making);
        window.click("Previous change");
        assert_eq!(window.diff()[1], "file src/a.rs");
        window.serve_diff(&making);
        assert_eq!(window.diff()[1], "+line");
        window.press(Key::PageUp);
        window.press(Key::PageUp);
        assert_eq!(window.diff()[1], "file src/a.rs");
        window.harness.run();
        assert_eq!(window.diff()[1], "file src/a.rs");
    }

    #[test]
    fn only_the_lines_of_shown_changes_are_said_to_be_missing() {
        let making = pull_request_565();
        let mut window = window(making.state());
        let mut diff = making.diff(1);
        diff.files[0].lines = FileLines::TooMuch;
        window.read(diff);
        assert!(window.diff()[2].starts_with("Lines are missing here: +10 −14."));
        window.switch(CALL);
        assert!(window.diff()[2].starts_with("Lines are missing here: +3 −8."));
        window.switch(ROUTED);
        assert_eq!(window.diff(), ["2 changes, all folded", CALLS_TOLD]);
    }

    /// Going to a change is given up by any other choice.
    #[test]
    fn the_bar_or_an_arrow_before_the_lines_are_there_leaves_the_diff_where_it_is() {
        let making = Making::of(vec![functions("src/a.rs", "one", 40)]);
        for is_failed in [false, true] {
            for name in [Some("Unfold all"), Some("Fold all"), None] {
                let mut window = window_with(&making);
                window.whole(&making);
                window.click("Previous change");
                if is_failed {
                    let wanted = window.asks().pop().unwrap();
                    window.fail(&wanted);
                }
                if let Some(name) = name {
                    window.click(name);
                } else if is_failed {
                    // Then nothing has an arrow.
                    continue;
                } else {
                    let (first, _) = window.arrows().swap_remove(0);
                    window.switch(&first);
                }
                window.serve_diff(&making);
                assert_eq!(window.diff()[1], "file src/a.rs", "{is_failed}, {name:?}");
            }
        }
    }

    #[test]
    fn after_a_failure_try_again_still_goes_to_the_change() {
        let making = eight();
        let mut window = window_with(&making);
        window.whole(&making);
        window.click("Previous change");
        let wanted = window.asks().pop().unwrap();
        window.fail(&wanted);
        window.click("Try again");
        window.serve_diff(&making);
        assert_eq!(window.diff()[1], "+line");
    }

    #[test]
    fn a_change_without_its_lines_leads_to_its_own_row() {
        let mut making = eight();
        // Under it there are rows enough to scroll.
        making.files.push(Made::counted("src/c.rs", 0, 100));
        let mut window = window(making.state());
        let mut diff = making.diff(1);
        diff.files[1].lines = FileLines::TooMuch;
        window.read(diff);
        for _ in 0..8 {
            window.click("Next change");
        }
        window.harness.state_mut().panes.switch(&ids(&making)[8]);
        window.harness.run();
        assert_eq!(window.diff()[1], "All of this file, +100 −0");
        assert!(window.diff()[2].starts_with("Lines are missing here: +100 "));
    }
}

mod late_answers {
    use super::*;

    #[test]
    fn in_whichever_order_two_answers_come_the_one_to_the_last_choice_counts() {
        let making = pull_request_565();
        for is_first_late in [false, true] {
            let mut window = window_with(&making);
            window.whole(&making);
            window.switch(CALL);
            window.switch(ROUTED);
            let asks = window.asks();
            let [first, last] = &asks[..] else {
                panic!("two are asked for: {asks:?}")
            };
            let before = window.diff();
            if is_first_late {
                window.answer(last, &making);
                window.answer(first, &making);
            } else {
                window.answer(first, &making);
                assert_eq!(window.diff(), before);
                assert_eq!(window.sentence(), READING);
                window.answer(last, &making);
            }
            assert_eq!(window.sentence(), "2 changes, all folded");
            let mut alone = window_with(&making);
            alone.switch(CALL);
            alone.switch(ROUTED);
            alone.whole(&making);
            assert_eq!(window.diff(), alone.diff());
            assert_ne!(window.diff(), before);
        }
    }

    #[test]
    fn the_first_of_two_answers_to_the_same_choice_counts_and_a_late_failure_does_nothing() {
        let making = pull_request_565();
        let mut window = window_with(&making);
        window.whole(&making);
        window.switch(CALL);
        window.switch(ROUTED);
        window.switch(ROUTED);
        let asks = window.asks();
        assert_eq!(asks.len(), 3);
        assert_eq!(asks[0], asks[2]);
        window.answer(&asks[0], &making);
        let its = window.diff();
        assert_eq!(window.sentence(), "2 changes, 1 folded");
        window.fail(&asks[1]);
        window.fail(&asks[2]);
        assert_eq!(window.diff(), its);
    }

    #[test]
    fn a_failure_says_why_below_the_bar_and_another_choice_reads_again() {
        let making = pull_request_565();
        let mut window = window_with(&making);
        window.whole(&making);
        window.switch(CALL);
        let wanted = window.asks().pop().unwrap();
        window.fail(&wanted);
        let said = window.diff();
        assert_eq!(said[0], "2 changes, 1 folded");
        assert!(said[1].starts_with("The diff can't be read: "));
        assert_eq!(said.len(), 2);

        window.click("Try again");
        assert_eq!(window.asks(), std::slice::from_ref(&wanted));
        assert_eq!(window.diff(), ["2 changes, 1 folded", READING]);
        window.fail(&wanted);

        window.click("Unfold all");
        assert_eq!(window.diff(), ["2 changes, none folded", READING]);
        window.serve_diff(&making);
        assert_eq!(window.are_open(), [true, true]);
    }

    /// By change the lines of all are asked for, so a failure is there whatever you choose.
    #[test]
    fn after_a_failure_by_change_another_choice_is_kept_for_try_again() {
        let making = pull_request_565();
        let mut window = window(making.state());
        let wanted = window.asks().pop().unwrap();
        window.fail(&wanted);
        window.click("Next change");
        let said = window.diff();
        assert_eq!(said[0], "2 changes, 1 folded");
        assert!(said[1].starts_with("The diff can't be read: "));
        assert_eq!(window.asks(), []);
        window.click("Try again");
        assert_eq!(window.asks(), [wanted]);
        window.serve_diff(&making);
        assert_eq!(window.are_open(), [true, false]);
    }

    #[test]
    fn the_sentence_is_read_out_when_it_changes() {
        let window = window_with(&pull_request_565());
        let mut nodes = window.harness.root().children_recursive();
        let is_it = |node: &Node<'_>| node.value().as_deref() == Some("2 changes, none folded");
        let node = nodes.find(is_it).unwrap();
        assert_eq!(node.accesskit_node().live(), Live::Polite);
    }
}

mod how_long_it_lasts {
    use super::*;

    #[test]
    fn another_step_by_key_or_from_outside_shows_everything_from_the_top() {
        let making = pull_request_565();
        for is_by_key in [true, false] {
            let mut window = window_with(&making);
            window.switch(CALL);
            window.serve_diff(&making);
            window.asks();
            for number in [2, 1] {
                if is_by_key {
                    let key = [Key::ArrowLeft, Key::ArrowRight][number as usize - 1];
                    window.focus_diff();
                    window.press(key);
                    window.serve();
                } else {
                    window.someone_else_does(move_to(number));
                }
                assert_eq!(window.asked_for(), [number]);
                window.serve_diff(&making);
            }
            assert_eq!(window.are_open(), [true, true]);
            assert_eq!(window.sentence(), "2 changes, none folded");
        }
    }

    #[test]
    fn a_step_that_was_left_and_entered_again_before_a_frame_shows_everything_too() {
        let making = eight();
        let mut making = Making {
            packages: vec![("other".to_owned(), "other".to_owned())],
            ..making
        };
        making.files.push(Made::counted("other/c.rs", 1, 1));
        for is_whole in [true, false] {
            let mut window = window_with(&making);
            window.click("Previous change");
            assert_eq!(window.diff()[1], "+line");
            if is_whole {
                window.whole(&making);
            }
            window.asks();
            let away = after(&making.state(), move_to(2));
            let shown = window.harness.state_mut();
            shown.update(away);
            shown.update(making.state());
            window.harness.run();
            // By change it is the one that was asked for last, and all of its lines are there.
            assert_eq!(window.asks().len(), usize::from(is_whole));
            if is_whole {
                window.serve_diff(&making);
            }
            assert_eq!(window.are_open(), [true; 8]);
            assert_eq!(window.sentence(), "8 changes, none folded");
            // Your place is kept (D-182), and under each change are its lines again.
            assert_eq!(window.diff()[1], "+line");
            window.focus_diff();
            window.press_at_once(Key::PageUp, 9);
            let mut fresh = window_with(&making);
            if is_whole {
                fresh.whole(&making);
            }
            assert_eq!(window.diff(), fresh.diff());
        }
    }

    #[test]
    fn a_narration_or_a_mark_on_the_same_step_changes_nothing() {
        let making = eight();
        let mut window = window_with(&making);
        window.click("Previous change");
        window.serve_diff(&making);
        window.press(Key::ArrowDown);
        window.asks();
        let before = (window.diff(), window.are_open());
        window.someone_else_does(Command::SetUnderstood(step(1)));
        window.someone_else_does(Command::SetNarration {
            step: step(1),
            text: "It changes the claims.".to_owned(),
            annotations: vec![],
            by: "Claude".to_owned(),
        });
        assert_eq!((window.diff(), window.are_open()), before);
        assert_eq!(window.asks(), []);
    }
}

mod keys {
    use super::*;

    #[test]
    fn space_and_return_press_what_has_the_focus_and_the_focus_stays_there() {
        let making = eight();
        for key in [Key::Space, Key::Enter] {
            let mut window = window_with(&making);
            window.focus("Next change");
            for at in 0..3 {
                window.press(key);
                assert_eq!(open(&window, &making), [at]);
                assert_eq!(window.focused().as_deref(), Some("Next change"));
                window.serve_diff(&making);
            }
            window.press(Key::Tab);
            assert_eq!(window.focused().as_deref(), Some(WHOLE));
            window.press(Key::Tab);
            assert_eq!(window.focused(), Some(FILE.to_owned()));
            window.press(Key::Tab);
            let first = window.arrows()[0].0.clone();
            assert_eq!(window.focused(), Some(first.clone()));
            window.press(key);
            assert_eq!(open(&window, &making), [0, 2]);
            window.serve_diff(&making);
            assert_eq!(window.focused(), Some(first));
        }
    }

    /// The other panes were drawn before it, and the diff is asked for in the next frame.
    #[test]
    fn a_press_asks_for_another_frame_at_once() {
        let mut window = window_with(&eight());
        window.focus("Next change");
        window.key(Key::Space, true, false);
        let outputs = &window.harness.output().viewport_output;
        let output = &outputs[&egui::ViewportId::ROOT];
        assert!(output.repaint_delay.is_zero());
    }

    /// A press that comes while the lines are read counts too.
    #[test]
    fn space_again_and_again_does_not_wait_for_an_answer() {
        let making = eight();
        let mut window = window_with(&making);
        window.focus("Next change");
        for _ in 0..5 {
            window.press(Key::Space);
        }
        assert_eq!(open(&window, &making), [4]);
    }

    #[test]
    fn a_key_that_is_held_down_counts_once() {
        let making = eight();
        for key in [Key::Space, Key::Enter] {
            let mut window = window_with(&making);
            window.focus("Next change");
            window.hold(key, 30);
            assert_eq!(open(&window, &making), [0]);
            window.press(Key::Tab);
            window.hold(key, 30);
            assert!(window.is_whole());
            window.press(Key::Tab);
            window.hold(key, 30);
            assert_eq!(open(&window, &making), [] as [usize; 0]);
            // When it was opened, the whole File, and that with all open.
            assert_eq!(window.asks().len(), 3);
        }
    }

    #[test]
    fn a_press_and_its_repeats_in_one_slow_frame_count_once() {
        let making = eight();
        let mut window = window_with(&making);
        window.focus("Next change");
        for repeat in [false, true, true] {
            window.harness.input_mut().events.push(egui::Event::Key {
                key: Key::Space,
                physical_key: None,
                pressed: true,
                repeat,
                modifiers: Modifiers::NONE,
            });
        }
        window.harness.step();
        window.key(Key::Space, true, true);
        assert_eq!(open(&window, &making), [0]);
    }

    /// The name in what a reader hears of an arrow, if it is that of a Function.
    fn name_of(told: &str) -> Option<&str> {
        told.strip_prefix("function ")?.split(',').next()
    }

    #[test]
    fn tab_reaches_every_arrow_in_order_and_brings_it_into_view() {
        // Between two Files with several arrows are more lines than the pane has room for.
        let making = Making::of(vec![
            functions("src/a.rs", "one", 2),
            Made::counted("src/b.rs", 0, 100),
            functions("src/c.rs", "two", 2),
        ]);
        let mut window = window_with(&making);
        window.focus("Next change");
        window.press(Key::Tab);
        let boxes = window.all_arrows();
        assert_eq!(boxes.len(), 7);
        for (told, _, _) in &boxes {
            window.press(Key::Tab);
            assert_eq!(window.focused().as_deref(), Some(told.as_str()));
            if let Some(name) = name_of(told) {
                // After the arrow of a Function comes the button that opens its map.
                window.press(Key::Tab);
                let button = format!("Open the map of {name}");
                assert_eq!(window.focused(), Some(button));
                window
                    .harness
                    .key_press_modifiers(Modifiers::SHIFT, Key::Tab);
                window.harness.run();
                assert_eq!(window.focused().as_deref(), Some(told.as_str()));
            }
            let place = window.arrow(told).rect();
            assert!(
                place.min.y >= window.top() - 0.1 && place.max.y <= WINDOW[1] + 0.1,
                "{told}: {place}"
            );
            assert_eq!(window.ring(), Some(place.shrink(2.0)));
            if name_of(told).is_some() {
                window.press(Key::Tab);
            }
        }
        // The last has the focus on its button, and each other Function's comes before its arrow.
        for (told, _, _) in boxes.iter().rev() {
            for _ in 0..1 + usize::from(name_of(told).is_some() && *told != boxes[6].0) {
                window
                    .harness
                    .key_press_modifiers(Modifiers::SHIFT, Key::Tab);
                window.harness.run();
            }
            assert_eq!(window.focused().as_deref(), Some(told.as_str()));
            let place = window.arrow(told).rect();
            assert!(place.min.y >= window.top() - 0.1, "{told}: {place}");
        }
    }

    /// It doesn't wait for the key to come up, or for anything else to draw the window again.
    #[test]
    fn an_arrow_comes_into_view_while_the_key_is_still_down() {
        let making = Making::of(vec![
            Made::counted("src/a.rs", 0, 100),
            functions("src/b.rs", "one", 1),
        ]);
        let mut window = window_with(&making);
        let boxes = window.all_arrows();
        window.arrow(&boxes[0].0).focus();
        window.harness.run();
        window.key(Key::Tab, true, false);
        window.harness.run();
        assert_eq!(window.focused().as_ref(), Some(&boxes[1].0));
        let place = window.arrow(&boxes[1].0).rect();
        assert!(place.max.y <= WINDOW[1], "{place}");
    }

    #[test]
    fn from_each_control_the_arrows_scroll_and_walk() {
        let making = Making {
            packages: vec![("other".to_owned(), "other".to_owned())],
            ..eight()
        };
        let mut making = making;
        making.files.push(Made::counted("other/c.rs", 1, 1));
        let mut window = window_with(&making);
        let bar = [
            "Fold all",
            "Unfold all",
            "Previous change",
            "Next change",
            WHOLE,
        ];
        let mut names = bar.map(str::to_owned).to_vec();
        names.extend(window.all_arrows().into_iter().take(2).map(|its| its.0));
        window.focus_diff();
        for name in names {
            window.press(Key::Tab);
            assert_eq!(window.focused(), Some(name.clone()));
            let top = window.diff()[1].clone();
            for (there, back) in [(Key::ArrowDown, Key::ArrowUp), (Key::PageDown, Key::PageUp)] {
                window.press(there);
                assert_ne!(window.diff()[1], top, "{name}");
                window.press(back);
                assert_eq!(window.diff()[1], top, "{name}");
            }
            assert_eq!(window.focused(), Some(name.clone()));
            window.press(Key::ArrowRight);
            assert_eq!(window.asked(), [move_to(2)], "{name}");
            window.harness.state_mut().answered(Ok(()));
        }
    }

    #[test]
    fn on_another_step_the_focus_stays_on_the_bar_if_it_is_there_and_goes_to_the_pane_else() {
        let making = pull_request_565();
        let mut window = window_with(&making);
        window.focus("Next change");
        window.someone_else_does(move_to(2));
        assert_eq!(window.focused().as_deref(), Some("Next change"));
        window.someone_else_does(move_to(1));
        window.serve_diff(&making);
        window.arrow(CALL).focus();
        window.harness.run();
        window.someone_else_does(move_to(2));
        assert_eq!(window.focused().as_deref(), Some("Diff of Step 2 of 3"));

        // The second Step has a single change.
        let mut making = eight();
        making.packages = vec![("other".to_owned(), "other".to_owned())];
        making.files.push(Made::counted("other/c.rs", 1, 1));
        let mut window = super::window(making.state());
        window.focus("Next change");
        window.someone_else_does(move_to(2));
        assert_eq!(window.focused().as_deref(), Some("Diff of Step 2 of 2"));
    }

    #[test]
    fn a_click_anywhere_on_the_row_of_a_change_switches_it_and_gives_it_the_focus() {
        let making = pull_request_565();
        // The scroll bar is at the right end.
        for part in [0.01, 0.5, 0.95] {
            let mut window = window_with(&making);
            let row = window.arrow(ROUTED).rect();
            let at = pos2(row.min.x + part * row.width(), row.center().y);
            window.harness.hover_at(at);
            for pressed in [true, false] {
                window
                    .harness
                    .input_mut()
                    .events
                    .push(egui::Event::PointerButton {
                        pos: at,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    });
                window.harness.step();
            }
            window.harness.run();
            assert_eq!(open(&window, &making), [0], "{part}");
            assert_eq!(window.focused().as_deref(), Some(ROUTED));
        }
    }
}

mod security {
    use super::*;

    /// Marks that turn text around are a known way to deceive a reviewer.
    #[test]
    fn a_mark_in_the_name_of_a_function_stands_as_its_number() {
        let mut making = pull_request_565();
        let made = functions("src/a.rs", "one\u{202e}two", 2);
        making.files = vec![made];
        let window = window_with(&making);
        let boxes = window.arrows();
        assert_eq!(
            boxes[0].0,
            "function one[U+202E]two_0, its code changed, +1 −1"
        );
        window.place_of("[U+202E]");
        let drawn = window.drawn();
        // What happened to it stands under the name.
        let end = window.place_of("two_0");
        let its = drawn.iter().filter(|(text, _)| text == "Its code changed");
        let first = its.map(|(_, place)| place.min.y).fold(f32::MAX, f32::min);
        assert_eq!(first, end.min.y + 18.0);
        assert!(drawn.iter().all(|(text, _)| !text.contains('\u{202e}')));
    }

    #[test]
    fn a_name_of_4_000_letters_takes_rows_of_its_own_and_covers_nothing() {
        let long = "x".repeat(4_000);
        let making = Making::of(vec![functions("src/a.rs", &long, 2)]);
        let mut window = window_with(&making);
        let boxes = window.arrows();
        assert!(boxes[0].0.starts_with(&format!("function {long}")));
        let lines = window.place_of("+1 −1");
        let drawn = window.drawn();
        let its: Vec<_> = drawn
            .iter()
            .filter(|(text, _)| text.starts_with("xxx"))
            .collect();
        assert!(its.len() > 38, "{}", its.len());
        let lines_drawn = drawn.iter().filter(|(text, _)| text == "+1 −1").count();
        assert_eq!(lines_drawn, 1, "only the first row has them");
        assert!(its.iter().all(|(_, place)| place.max.x < lines.min.x));
        // The keys lead through it, and to the other. It is higher than the pane, so its arrow is
        // at the top.
        window.focus("Next change");
        for _ in 0..3 {
            window.press(Key::Tab);
        }
        window.press(Key::PageDown);
        // The button that opens its map, and then the next arrow.
        window.press(Key::Tab);
        window.press(Key::Tab);
        let place = window.arrow(&boxes[1].0).rect();
        assert!((place.min.y - window.top()).abs() < 0.1, "{place}");
        assert_eq!(window.focused().as_ref(), Some(&boxes[1].0));
        window.press(Key::Space);
        assert_eq!(open(&window, &making), [0]);
    }

    #[test]
    fn of_a_name_the_tree_has_10_000_letters() {
        let made = functions("src/a.rs", &"é".repeat(10_001), 2);
        let window = window_with(&Making::of(vec![made]));
        let expected = format!("function {}…, its code changed, +1 −1", "é".repeat(10_000));
        assert_eq!(window.arrows()[0].0, expected);
    }

    #[test]
    fn a_long_name_ends_before_the_longest_counts() {
        let mut made = functions("src/a.rs", &"x".repeat(200), 1);
        made.rows.push("+outside".to_owned());
        let rows: Vec<_> = (0..12_000).map(|_| "+    more".to_owned()).collect();
        made.rows.splice(1..1, rows);
        made.functions[0].rows.end += 12_000;
        let window = window_with(&Making::of(vec![made]));
        let counts = window.place_of("+12001 −1");
        // The lines have the name too.
        let row = window.arrows()[0].0.clone();
        let row = window.arrow(&row).rect();
        let drawn = window.drawn();
        let names: Vec<_> = drawn
            .iter()
            .filter(|(text, place)| text.starts_with("xx") && row.contains(place.center()))
            .collect();
        assert!(names.len() > 2);
        assert!(names.iter().all(|(_, place)| place.max.x < counts.min.x));
    }

    /// Two Files can have changes of the same name.
    #[test]
    fn an_arrow_is_described_by_the_path_of_its_file() {
        let made = |path| Made::new(path, 3, &[(2, &["+x"])]);
        let window = window_with(&Making::of(vec![
            made("src/a\u{202e}.rs"),
            functions("src/b.rs", "one", 2),
            made(&"é".repeat(10_001)),
        ]));
        let its = window.all_arrows();
        let told: Vec<_> = its.iter().map(|its| (&*its.0, its.1.as_deref())).collect();
        let b = Some("file src/b.rs");
        let expected = [
            ("file src/a[U+202E].rs, +1 −0", None),
            ("file src/b.rs, +2 −2", None),
            ("function one_0, its code changed, +1 −1", b),
            ("function one_1, its code changed, +1 −1", b),
            (&*format!("file {}…, +1 −0", "é".repeat(10_000)), None),
        ];
        assert_eq!(told, expected);
    }

    #[test]
    fn a_step_of_3_000_changes_has_every_arrow_and_lays_out_those_in_view() {
        let making = Making::of(vec![functions("src/a.rs", "one", 3_000)]);
        let mut window = window_with(&making);
        assert_eq!(window.arrows().len(), 3_000);
        assert_eq!(window.sentence(), "3000 changes, none folded");
        let shapes = window.harness.output().shapes.len();
        assert!(shapes < 500, "{shapes}");
        window.click("Previous change");
        assert_eq!(open(&window, &making), [2_999]);
        window.serve_diff(&making);
        assert_eq!(window.sentence(), "3000 changes, 2999 folded");
        assert!(window.diff().contains(&"+    new".to_owned()));
    }
}
