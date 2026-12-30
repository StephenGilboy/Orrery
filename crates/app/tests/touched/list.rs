//! The list by itself, used by hand and by a reader.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use app::look;
use app::touched::{LedTo, List, Pressed};
use core_rules::model::QualifiedName;
use egui::accesskit::{Action, ActionRequest, Role, TreeId};
use egui::{Event, Key, Modifiers, Rect, Shape, Vec2, pos2, vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::wgpu::{WgpuTestRenderer, create_render_state, default_wgpu_setup};
use egui_kittest::{Harness, HarnessBuilder, Node};
use image::RgbaImage;
use service::map::BlockId;
use service::open::OriginKind;

use super::made::{EVERY_KIND, PULL_REQUEST_538, from, path, step, touched};

/// The room of the map in a window of 1440 by 900, below the title of the list.
const PANE: Vec2 = vec2(580.0, 800.0);
/// How high a row is, and the line with the keys.
const HIGH: f32 = 22.0;
const KEYS: f32 = 24.0;

pub struct Shown {
    pub list: List,
    /// What was asked for since the test looked last.
    asked: Vec<Pressed>,
    has_a_button: bool,
    /// How wide its room is, if not the whole window.
    width: Option<f32>,
}

pub struct Window {
    pub harness: Harness<'static, Shown>,
}

pub fn window(text: &str, number: u32) -> Window {
    window_of(text, number, PANE)
}

pub fn window_of(text: &str, number: u32, size: Vec2) -> Window {
    started(Harness::builder(), text, number, size)
}

/// One that can give its picture, and whether the driver is the one of the gate. Only the tests
/// that need a picture have one, since each starts a graphics driver of its own.
fn window_with_a_picture(text: &str, number: u32, size: Vec2) -> (Window, bool) {
    let render_state = create_render_state(
        default_wgpu_setup(),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let adapter = render_state.adapter.get_info();
    let builder = Harness::builder().renderer(WgpuTestRenderer::from_render_state(render_state));
    let window = started(builder, text, number, size);
    (window, adapter.name.starts_with("llvmpipe"))
}

fn started(builder: HarnessBuilder<Shown>, text: &str, number: u32, size: Vec2) -> Window {
    let shown = Shown {
        list: List::new(Arc::new(touched(text)), step(number)),
        asked: vec![],
        has_a_button: false,
        width: None,
    };
    let harness = builder
        .with_size(size)
        .with_step_dt(1.0 / 60.0)
        .with_context_setup(|context| context.set_fonts(look::fonts()))
        .allow_missing_glyphs()
        .build_ui_state(show, shown);
    let mut window = Window { harness };
    window.harness.run();
    window
}

fn show(ui: &mut egui::Ui, shown: &mut Shown) {
    let mut all = ui.ctx().content_rect();
    if let Some(width) = shown.width {
        all.max.x = width;
    }
    ui.scope_builder(egui::UiBuilder::new().max_rect(all), |ui| {
        ui.set_clip_rect(all);
        let pressed = shown.list.show(ui);
        if pressed != Pressed::default() {
            shown.asked.push(pressed);
        }
    });
    if shown.has_a_button {
        let at = Rect::from_min_size(pos2(all.max.x - 90.0, 0.0), vec2(60.0, 20.0));
        ui.place(at, egui::Button::new("Beside"));
    }
}

/// The id of a File or of a Function.
fn file(at: &str) -> BlockId {
    BlockId::file(&path(at))
}

fn function(at: &str, name: &str) -> BlockId {
    BlockId::function(&path(at), &QualifiedName::new(name).unwrap())
}

fn led_to(change: BlockId, of: &str) -> LedTo {
    LedTo {
        change,
        file: file(of),
    }
}

impl Window {
    fn list(&self) -> Node<'_> {
        self.harness.get_by_role(Role::Tree)
    }

    fn rows(&self) -> Vec<Node<'_>> {
        self.harness.get_all_by_role(Role::TreeItem).collect()
    }

    /// The row whose words for a reader start like this.
    fn row(&self, start: &str) -> Node<'_> {
        let is_it = |node: &Node<'_>| node.accesskit_node().label().unwrap().starts_with(start);
        let rows = self.rows();
        let its: Vec<_> = rows.into_iter().filter(is_it).collect();
        assert_eq!(its.len(), 1, "{start}");
        its.into_iter().next().unwrap()
    }

    fn has(&self, start: &str) -> bool {
        let rows = self.rows();
        rows.iter()
            .any(|node| node.accesskit_node().label().unwrap().starts_with(start))
    }

    fn presses(&mut self, key: Key) -> Vec<Pressed> {
        self.harness.key_press(key);
        self.harness.run();
        self.asked()
    }

    fn asked(&mut self) -> Vec<Pressed> {
        std::mem::take(&mut self.harness.state_mut().asked)
    }

    fn clicks_at(&mut self, at: egui::Pos2) -> Vec<Pressed> {
        // Long after the last, or it would be a double click.
        self.harness.run_steps(40);
        for pressed in [true, false] {
            self.harness.input_mut().events.extend([
                Event::PointerMoved(at),
                Event::PointerButton {
                    pos: at,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                },
            ]);
            self.harness.step();
        }
        self.harness.run();
        self.asked()
    }

    fn clicks(&mut self, start: &str) -> Vec<Pressed> {
        let at = self.row(start).rect().center();
        self.clicks_at(at)
    }

    fn clicks_the_arrow(&mut self, start: &str, depth: usize) -> Vec<Pressed> {
        let row = self.row(start).rect();
        self.clicks_at(pos2(16.0 + 16.0 * depth as f32, row.center().y))
    }

    fn focuses(&mut self) {
        self.list().focus();
        self.harness.run();
    }

    fn has_focus(&self) -> bool {
        let list = self.list().accesskit_node().locate().0;
        let focused = self.harness.ctx.memory(|memory| memory.focused());
        focused.is_some_and(|id| id.accesskit_id() == list)
    }

    /// What a reader hears of the selected row, up to the first comma.
    fn selected(&self) -> Option<String> {
        let rows = self.rows();
        let is_selected = |node: &&Node<'_>| node.accesskit_node().is_selected() == Some(true);
        let mut its = rows.iter().filter(is_selected);
        let first = its.next()?;
        assert!(its.next().is_none());
        let active = self
            .list()
            .accesskit_node()
            .active_descendant()
            .unwrap()
            .id();
        assert_eq!(active, first.accesskit_node().id());
        let told = first.accesskit_node().label().unwrap();
        Some(told.split(',').next().unwrap().to_owned())
    }

    fn is_open(&self, start: &str) -> Option<bool> {
        self.row(start).accesskit_node().data().is_expanded()
    }

    /// Every text that is drawn, with its place.
    fn drawn(&self) -> Vec<(String, Rect)> {
        let shapes = self.harness.output().shapes.iter();
        let text = shapes.filter_map(|clipped| match &clipped.shape {
            Shape::Text(text) => {
                let place = text.galley.rect.translate(text.pos.to_vec2());
                let is_seen = clipped.clip_rect.intersects(place);
                is_seen.then(|| (text.galley.text().to_owned(), place))
            }
            _ => None,
        });
        text.collect()
    }

    /// Where this text is drawn.
    fn place_of(&self, start: &str) -> Rect {
        let drawn = self.drawn();
        let mut its = drawn.iter().filter(|(text, _)| text == start);
        let (_, place) = its.next().unwrap_or_else(|| panic!("{start}: {drawn:?}"));
        assert!(its.next().is_none(), "{start}");
        *place
    }

    /// From where to where the mark goes.
    fn mark(&self) -> Option<Rect> {
        let shapes = self.harness.output().shapes.iter();
        let mut marks = shapes.filter_map(|clipped| match &clipped.shape {
            Shape::Rect(its) if its.fill == look::DONE => Some(its.rect),
            _ => None,
        });
        let mark = marks.next();
        assert!(marks.next().is_none());
        mark
    }

    /// The row that has the mark, up to its first comma.
    fn marked(&self) -> Option<String> {
        let mark = self.mark()?;
        let rows = self.rows();
        let row = rows
            .iter()
            .find(|row| row.rect().y_range() == mark.y_range());
        let told = row.unwrap().accesskit_node().label().unwrap();
        Some(told.split(',').next().unwrap().to_owned())
    }

    fn marks(&mut self, led_to: Option<&LedTo>) {
        self.harness.state_mut().list.mark(led_to);
        self.harness.run();
    }

    fn reveals(&mut self, led_to: &LedTo) {
        self.harness.state_mut().list.reveal(led_to);
        self.harness.run();
    }

    fn goes_to(&mut self, number: u32) {
        self.harness.state_mut().list.go_to(step(number));
        self.harness.run();
    }

    fn asks(&mut self, start: &str, action: Action) -> Vec<Pressed> {
        let target_node = self.row(start).accesskit_node().locate().0;
        let request = Event::AccessKitActionRequest(ActionRequest {
            action,
            target_tree: TreeId::ROOT,
            target_node,
            data: None,
        });
        self.harness.input_mut().events.push(request);
        self.harness.run();
        self.asked()
    }

    /// Where the first and the last row of the current Step are, if they can be selected.
    fn is_in_view(&self, start: &str) -> bool {
        let row = self.row(start).rect();
        let list = self.list().rect();
        row.min.y >= list.min.y - 0.01 && row.max.y <= list.max.y + 0.01
    }

    fn picture(&mut self) -> RgbaImage {
        self.harness.render().unwrap()
    }
}

const A: &str = "crates/core/src/a.rs";
const B: &str = "crates/core/src/b.rs";
const TEST: &str = "crates/core/tests/c.rs";

fn opened(id: BlockId) -> Vec<Pressed> {
    vec![Pressed {
        opened: Some(id),
        ..Pressed::default()
    }]
}

fn selected(id: BlockId) -> Vec<Pressed> {
    vec![Pressed {
        selected: Some(id),
        ..Pressed::default()
    }]
}

fn goes_to(id: BlockId) -> Vec<Pressed> {
    vec![Pressed {
        goes_to: Some(id),
        ..Pressed::default()
    }]
}

mod by_pointer {
    use super::*;

    #[test]
    fn a_file_and_a_function_of_the_step_ask_for_their_lines() {
        let mut window = window(EVERY_KIND, 2);
        assert_eq!(window.clicks("file src/a.rs"), opened(file(A)));
        assert_eq!(window.selected().unwrap(), "file src/a.rs");
        assert_eq!(window.is_open("file src/a.rs"), Some(true));
        assert!(window.has_focus());
        assert_eq!(window.clicks("function gone"), opened(function(B, "gone")));
        assert_eq!(window.selected().unwrap(), "function gone");
    }

    #[test]
    fn a_package_and_the_row_of_a_step_open_and_close() {
        let mut window = window(EVERY_KIND, 2);
        for (row, within) in [
            ("package core", "Tests, in step 4"),
            ("package (root)", "Documents, in step 5"),
            ("Documents, in step 5", "file README.md"),
        ] {
            let was_open = window.is_open(row) == Some(true);
            for is_open in [!was_open, was_open, !was_open, true] {
                if window.is_open(row) == Some(is_open) {
                    continue;
                }
                assert_eq!(window.clicks(row), []);
                assert_eq!(window.is_open(row), Some(is_open));
                assert_eq!(window.has(within), is_open);
                let its = window.selected().unwrap();
                assert!(row.starts_with(&its), "{its}");
            }
        }
    }

    #[test]
    fn the_arrow_of_a_file_opens_and_closes_it_and_leads_nowhere() {
        let mut window = window(EVERY_KIND, 2);
        assert_eq!(window.clicks_the_arrow("file src/a.rs", 2), []);
        assert!(!window.has("function first"));
        assert_eq!(window.selected().unwrap(), "file src/a.rs");
        assert!(window.has_focus());
        assert_eq!(window.clicks_the_arrow("file src/a.rs", 2), []);
        assert!(window.has("function first"));
        // Where a row has none it is the row.
        let its = opened(function(A, "first"));
        assert_eq!(window.clicks_the_arrow("function first", 3), its);
    }

    #[test]
    fn a_heading_and_a_line_of_text_only_take_the_focus() {
        let mut window = window(EVERY_KIND, 2);
        for row in [1.5, 13.5] {
            assert_eq!(window.clicks_at(pos2(200.0, row * HIGH)), []);
            assert_eq!(window.selected(), None);
            assert!(window.has_focus());
        }
    }

    #[test]
    fn what_another_step_has_is_selected_and_its_button_goes_there() {
        let mut window = window(EVERY_KIND, 4);
        let to_step = |window: &Window| {
            let its = window.harness.query_by_label("Go to step 2");
            its.map(|button| button.rect())
        };
        window.clicks("Code, in step 2");
        assert_eq!(to_step(&window), None);
        window.clicks_the_arrow("file src/a.rs", 3);
        for (row, id) in [
            ("function second", function(A, "second")),
            ("file src/b.rs", file(B)),
        ] {
            assert_eq!(window.clicks(row), selected(id.clone()));
            assert_eq!(window.selected().unwrap(), row);
            let place = to_step(&window).unwrap();
            let row = window.row(row).rect();
            assert!(row.contains_rect(place), "{row} {place}");
            assert_eq!(window.clicks_at(place.center()), goes_to(id));
            assert!(window.has_focus());
        }
        // It stands where the lines of its row do on the others.
        let drawn = window.drawn();
        assert!(drawn.iter().all(|(text, _)| text != "+2 −1"), "{drawn:?}");
        // On what the Step has there is none.
        window.clicks("file tests/c.rs");
        assert_eq!(to_step(&window), None);
        window.place_of("+2 −1");
    }

    #[test]
    fn the_wheel_scrolls_and_selects_nothing() {
        let mut window = window(PULL_REQUEST_538, 4);
        let before = window.row("package fermata").rect().min.y;
        window.harness.hover_at(pos2(200.0, 200.0));
        window.harness.run();
        window.harness.event(Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(0.0, 44.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: Modifiers::NONE,
        });
        window.harness.run_steps(30);
        assert!(window.row("package fermata").rect().min.y > before + 20.0);
        assert_eq!((window.selected(), window.asked()), (None, vec![]));
    }

    #[test]
    fn a_name_that_was_cut_is_there_whole_at_the_pointer() {
        let mut window = window_of(EVERY_KIND, 2, vec2(300.0, 400.0));
        for (row, whole) in [
            (
                "file src/b.rs",
                Some("src/b.rs\nmoved from crates/old/b.rs"),
            ),
            ("package core", Some("core\ncore-rules\nchanged, 3 files")),
            ("file src/a.rs", None),
        ] {
            let at = window.row(row).rect().center();
            window.harness.hover_at(at);
            window.harness.run_steps(60);
            let drawn = window.drawn();
            let is_there = |whole: &str| drawn.iter().any(|(text, _)| text == whole);
            assert!(whole.is_none_or(is_there), "{drawn:?}");
            assert_eq!(
                whole.is_some(),
                drawn.iter().any(|(text, _)| text.contains('\n'))
            );
        }
    }
}

/// The marks in it are in the letters of the Repository, and the row isn't higher.
#[test]
fn an_old_name_that_was_cut_is_there_whole_at_the_pointer() {
    let mut window = window_of(EVERY_KIND, 2, vec2(300.0, 400.0));
    let row = window.row("function first").rect();
    for kind in [OriginKind::Moved, OriginKind::Copied] {
        let old = format!("a\u{202E}b{}", "_c".repeat(30));
        let origins = from("crates/core/src/a.rs", "first", &old, kind);
        window
            .harness
            .state_mut()
            .list
            .name_origins(Arc::new(origins));
        window.harness.hover_at(row.center());
        window.harness.run_steps(60);
        assert_eq!(window.row("function first").rect(), row);
        let words = match kind {
            OriginKind::Moved => "moved from",
            OriginKind::Copied => "most of its code is from",
        };
        let whole = format!("first\n{words} a[U+202E]b{}", "_c".repeat(30));
        let drawn = window.drawn();
        assert!(drawn.iter().any(|(text, _)| *text == whole), "{drawn:?}");
    }
}

mod by_key {
    use super::*;

    /// FU-0180: Return would press a button that nobody sees.
    #[test]
    fn a_button_that_gets_the_focus_comes_into_view_with_its_row() {
        let mut window = window_of(EVERY_KIND, 4, vec2(580.0, 2.0 * HIGH + KEYS));
        window.asks("Code, in step 2", Action::Expand);
        let row = "file src/a.rs";
        window.asks(row, Action::Click);
        assert_eq!(window.selected().unwrap(), row);
        let wheel = |window: &mut Window, down: f32| {
            let at = window.list().rect().center();
            window.harness.hover_at(at);
            window.harness.event(Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: vec2(0.0, -down),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
                modifiers: Modifiers::NONE,
            });
            window.harness.run_steps(40);
        };
        for down in [2_000.0, -2_000.0] {
            window.focuses();
            wheel(&mut window, down);
            assert!(!window.is_in_view(row), "{down}");
            window.presses(Key::Tab);
            assert!(window.is_in_view(row), "{down}");
            // It can be scrolled away again, and only the focus brings it back.
            wheel(&mut window, down);
            assert!(!window.is_in_view(row), "{down}");
        }
    }

    #[test]
    fn nothing_is_selected_until_an_arrow_selects_the_first_row_of_the_step() {
        for key in [Key::ArrowDown, Key::ArrowUp, Key::PageDown, Key::PageUp] {
            let mut window = window(EVERY_KIND, 2);
            window.presses(Key::ArrowDown);
            assert_eq!(window.selected(), None, "without the focus");
            window.focuses();
            for other in [Key::ArrowLeft, Key::ArrowRight, Key::Enter, Key::Space] {
                assert_eq!(window.presses(other), []);
                assert_eq!(window.selected(), None);
            }
            window.presses(key);
            assert_eq!(window.selected().unwrap(), "package core");
        }
        // There are only Steps that something has, but if it had none nothing would be selected.
        let mut window = window(EVERY_KIND, 9);
        window.focuses();
        window.presses(Key::ArrowDown);
        assert_eq!(window.selected(), None);
    }

    #[test]
    fn up_and_down_pass_over_what_cannot_be_selected() {
        let mut window = window(EVERY_KIND, 3);
        window.focuses();
        window.presses(Key::ArrowDown);
        let mut rows = vec![window.selected().unwrap()];
        for key in [Key::ArrowDown; 4] {
            window.presses(key);
            rows.push(window.selected().unwrap());
        }
        for key in [Key::ArrowUp; 6] {
            window.presses(key);
            rows.push(window.selected().unwrap());
        }
        let [fresh, lib, old] = ["package fresh", "file src/lib.rs", "package old"];
        let [root, core, tools] = ["package (root)", "package core", "package tools"];
        assert_eq!(
            rows,
            [
                fresh, lib, old, root, root, old, lib, fresh, core, tools, tools
            ]
        );
    }

    #[test]
    fn two_keys_in_one_frame_are_two_keys() {
        let mut window = window(EVERY_KIND, 3);
        window.focuses();
        for _ in 0..2 {
            for pressed in [true, false] {
                window.harness.input_mut().events.push(Event::Key {
                    key: Key::ArrowDown,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                });
            }
        }
        window.harness.run();
        assert_eq!(window.selected().unwrap(), "file src/lib.rs");
    }

    /// You scrolled away from the selected row, and a key does something with it or nothing.
    #[test]
    fn right_and_left_bring_the_selected_row_back_into_view() {
        for (row, key) in [
            ("package core", Key::ArrowRight),
            ("package fresh", Key::ArrowRight),
            ("file src/lib.rs", Key::ArrowRight),
            ("package fresh", Key::ArrowLeft),
            ("package core", Key::ArrowLeft),
        ] {
            let mut window = window_of(EVERY_KIND, 3, vec2(580.0, 3.0 * HIGH + KEYS));
            let place = window.row(row).rect();
            window.focuses();
            while window.selected().as_deref() != Some(row) {
                let is_above = window
                    .selected()
                    .is_some_and(|its| window.row(&its).rect().min.y > place.min.y);
                window.presses([Key::ArrowDown, Key::ArrowUp][usize::from(is_above)]);
            }
            assert!(window.is_in_view(row), "{row}");
            window.harness.hover_at(pos2(200.0, 50.0));
            // To the end that is further away.
            for up in [1.0, -1.0] {
                window.harness.event(Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: vec2(0.0, 2_000.0 * up),
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Wheel,
                    modifiers: Modifiers::NONE,
                });
                window.harness.run_steps(60);
                if !window.is_in_view(row) {
                    break;
                }
            }
            assert!(!window.is_in_view(row), "{row}");
            window.presses(key);
            assert!(window.is_in_view(row), "{row} after {key:?}");
        }
    }

    #[test]
    fn a_page_is_what_is_in_view_less_two_rows() {
        let mut window = window(PULL_REQUEST_538, 4);
        window.focuses();
        window.presses(Key::ArrowDown);
        let first = window.row("package fermata").rect().min.y;
        window.presses(Key::PageDown);
        // 35 rows are in view.
        let told = window.selected().unwrap();
        assert_eq!(
            window.row(&told).rect().min.y - first,
            33.0 * HIGH,
            "{told}"
        );
        window.presses(Key::PageUp);
        assert_eq!(window.selected().unwrap(), "package fermata");
        for _ in 0..3 {
            window.presses(Key::PageDown);
        }
        assert_eq!(window.selected().unwrap(), "package (root)");
        assert!(window.is_in_view("package (root)"));
        for _ in 0..3 {
            window.presses(Key::PageUp);
        }
        assert!(window.rows()[0].accesskit_node().is_selected().unwrap());
    }

    /// A long walk with every key from many rows. What each key does is worked out here from what a
    /// reader has of the rows before it, and compared with what it has after.
    #[test]
    fn each_key_does_from_each_row_what_the_rows_say() {
        // The level, whether it is open, and what is said of it.
        type Its = (usize, Option<bool>, String);
        let read = |window: &Window| {
            let rows = window.rows();
            let its = rows.iter().map(|row| {
                let node = row.accesskit_node();
                let its = node.data();
                (
                    its.level().unwrap(),
                    its.is_expanded(),
                    node.label().unwrap(),
                )
            });
            let is_selected = |row: &Node<'_>| row.accesskit_node().is_selected() == Some(true);
            (its.collect::<Vec<Its>>(), rows.iter().position(is_selected))
        };
        let keys = [
            Key::ArrowDown,
            Key::ArrowUp,
            Key::PageDown,
            Key::PageUp,
            Key::ArrowRight,
            Key::ArrowLeft,
            Key::Enter,
        ];
        let mut tried = std::collections::BTreeSet::new();
        // With six rows in view a page is four, and with two it is still one.
        let panes = (1..=5).flat_map(|number| [(number, 6.0, 4), (number, 2.0, 1)]);
        for (number, in_view, page) in panes {
            let mut window = window_of(EVERY_KIND, number, vec2(580.0, in_view * HIGH + KEYS));
            window.focuses();
            window.presses(Key::ArrowDown);
            let mut chance = 7_usize;
            for _ in 0..300 {
                chance = chance * 1_103 % 65_537;
                let key = keys[chance % keys.len()];
                let (before, at) = read(&window);
                let at = at.unwrap();
                let (level, is_open, told) = before[at].clone();
                let asked = window.presses(key);
                let (after, now) = read(&window);
                let now = now.unwrap();
                let why = format!("{key:?} at {told} in step {number}");

                let is_there = |to: usize| to.min(before.len() - 1);
                let opens = matches!(key, Key::ArrowRight) && is_open == Some(false);
                let closes = matches!(key, Key::ArrowLeft) && is_open == Some(true);
                let is_group = told.starts_with("package ")
                    || told.contains(", in step ") && {
                        let kinds = ["Code", "Tests", "Documents"];
                        kinds.iter().any(|kind| told.starts_with(kind))
                    };
                let switches = key == Key::Enter && is_group && is_open.is_some();
                if opens || closes || switches {
                    assert_eq!(now, at, "{why}");
                    let is_open = is_open.unwrap();
                    assert_eq!(after[at], (level, Some(!is_open), told.clone()), "{why}");
                    // All else stands as it did, but for what is in it.
                    let below = |rows: &[Its]| {
                        let its = rows[at + 1..].iter().take_while(|its| its.0 > level);
                        its.count()
                    };
                    let (was, is) = (below(&before), below(&after));
                    assert_eq!(before[..at], after[..at], "{why}");
                    assert_eq!(before[at + 1 + was..], after[at + 1 + is..], "{why}");
                    assert!(if is_open { is == 0 } else { is > 0 }, "{why}");
                } else {
                    assert_eq!(before, after, "{why}");
                    let around = (0..at).rev().find(|it| before[*it].0 < level);
                    let expected = match key {
                        Key::ArrowDown => is_there(at + 1),
                        Key::ArrowUp => at.saturating_sub(1),
                        Key::PageDown => is_there(at + page),
                        Key::PageUp => at.saturating_sub(page),
                        Key::ArrowRight if is_open == Some(true) => at + 1,
                        Key::ArrowLeft => around.unwrap_or(at),
                        _ => at,
                    };
                    assert_eq!(now, expected, "{why}");
                }
                let is_asked = key == Key::Enter && !is_group;
                assert_eq!(asked.len(), usize::from(is_asked), "{why}");
                if let Some(asked) = asked.first() {
                    let is_here = told.ends_with(", in this step");
                    let said = (
                        asked.opened.is_some(),
                        asked.selected.is_some(),
                        asked.goes_to.is_some(),
                    );
                    assert_eq!(said, (is_here, !is_here, false), "{why}");
                }
                let place = window.rows()[now].rect();
                let list = window.list().rect();
                assert!(
                    place.min.y >= list.min.y - 0.01 && place.max.y <= list.max.y + 0.01,
                    "{why}"
                );
                tried.insert((number, told, is_open, format!("{key:?}")));
            }
        }
        assert!(tried.len() > 500, "{}", tried.len());
    }

    #[test]
    fn right_goes_in_and_left_goes_out() {
        let mut window = window(EVERY_KIND, 4);
        window.focuses();
        window.presses(Key::ArrowDown);
        let mut walk = |keys: &[Key]| {
            for key in keys {
                assert_eq!(window.presses(*key), []);
            }
            let its = window.selected().unwrap();
            (window.is_open(&its), its)
        };
        let right = [Key::ArrowRight; 3];
        let its = |open, row: &str| (open, row.to_owned());
        let step = "Code";
        assert_eq!(walk(&right[..1]), its(Some(false), step));
        assert_eq!(walk(&right[..1]), its(Some(true), step));
        assert_eq!(walk(&right[..1]), its(Some(false), "file src/a.rs"));
        assert_eq!(walk(&right[..2]), its(None, "function first"));
        assert_eq!(walk(&right[..1]), its(None, "function first"));
        let left = [Key::ArrowLeft; 7];
        assert_eq!(walk(&left[..1]), its(Some(true), "file src/a.rs"));
        assert_eq!(walk(&left[..1]), its(Some(false), "file src/a.rs"));
        assert_eq!(walk(&left[..1]), its(Some(true), step));
        assert_eq!(walk(&left[..2]), its(Some(true), "package core"));
        assert_eq!(walk(&left[..1]), its(Some(false), "package core"));
        assert_eq!(walk(&left[..1]), its(Some(false), "package core"));
    }

    #[test]
    fn return_does_what_a_click_does_and_once_while_it_is_held() {
        let mut window = window(EVERY_KIND, 2);
        window.focuses();
        window.presses(Key::ArrowDown);
        assert_eq!(window.presses(Key::Enter), []);
        assert_eq!(window.is_open("package core"), Some(false));
        window.presses(Key::Enter);
        window.presses(Key::ArrowDown);
        assert_eq!(window.presses(Key::Enter), opened(file(A)));
        window.harness.key_down(Key::Enter);
        window.harness.run();
        assert_eq!(window.asked(), opened(file(A)));
        window.harness.key_down(Key::Enter);
        window.harness.run();
        assert_eq!(window.asked(), []);
        window.harness.key_up(Key::Enter);
        window.harness.run();
        window
            .harness
            .key_press_modifiers(Modifiers::CTRL, Key::Enter);
        window.harness.run();
        assert_eq!(window.asked(), []);
        // In one frame with something else.
        let events = &mut window.harness.input_mut().events;
        events.push(Event::PointerMoved(pos2(1.0, 1.0)));
        events.push(Event::Key {
            key: Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        });
        window.harness.run();
        assert_eq!(window.asked(), opened(file(A)));
    }

    #[test]
    fn tab_reaches_the_button_which_gives_the_focus_back() {
        let mut window = window(EVERY_KIND, 4);
        window.clicks("Code, in step 2");
        window.clicks("file src/b.rs");
        window.presses(Key::Tab);
        assert!(!window.has_focus());
        let button = window.harness.get_by_role(Role::Button);
        assert!(button.accesskit_node().is_focused());
        // Return there isn't one on the row too.
        assert_eq!(window.presses(Key::Enter), goes_to(file(B)));
        assert!(window.has_focus());
        // The arrows select from there too, and with the button gone the list has the focus.
        window.presses(Key::Tab);
        window.presses(Key::ArrowUp);
        assert_eq!(window.selected().unwrap(), "file src/a.rs");
        let button = window.harness.get_by_role(Role::Button);
        assert!(button.accesskit_node().is_focused());
        window.presses(Key::ArrowUp);
        assert!(window.harness.query_by_role(Role::Button).is_none());
        assert!(window.has_focus());
    }

    #[test]
    fn it_takes_the_focus_when_it_is_told_to_and_is_one_stop() {
        let mut window = window(EVERY_KIND, 2);
        assert!(!window.has_focus());
        window.harness.state_mut().has_a_button = true;
        window.harness.run();
        assert!(!window.has_focus());
        window.harness.state_mut().list.take_the_focus();
        window.harness.step();
        // The line around it comes with the next frame, which nobody else asks for.
        let viewports = &window.harness.output().viewport_output;
        assert!(viewports.values().all(|its| its.repaint_delay.is_zero()));
        window.harness.run();
        assert!(window.has_focus());
        window.presses(Key::Tab);
        let button = window.harness.get_by_label("Beside");
        assert!(button.accesskit_node().is_focused());
        window.presses(Key::Tab);
        assert!(window.has_focus());
        window.presses(Key::Tab);
        assert!(!window.has_focus());
    }
}

mod the_step {
    use super::*;

    /// The numbers of D-181: 34 rows each, of which those of Step 7 have two lines of two.
    #[test]
    fn all_rows_of_a_step_of_538_are_in_view() {
        for (number, first, last) in [
            (
                1,
                "package (root)",
                "file infra/roots/staging/terraform.tfvars",
            ),
            (4, "package fermata", "file wrangler.jsonc"),
            (7, "package backup", "file infra/roots/staging/tests"),
        ] {
            let window = window(PULL_REQUEST_538, number);
            let rows = window.rows();
            let label = |row: &Node<'_>| row.accesskit_node().label().unwrap();
            let its: Vec<_> = rows
                .iter()
                .filter(|row| label(row).ends_with("in this step"))
                .collect();
            assert!(label(its[0]).starts_with(first), "{}", label(its[0]));
            let end = its.last().unwrap();
            assert!(label(end).starts_with(last), "{}", label(end));
            let list = window.list().rect();
            assert!(its[0].rect().min.y >= list.min.y);
            assert!(end.rect().max.y <= list.max.y);
            let high = (end.rect().max.y - its[0].rect().min.y) / HIGH;
            assert_eq!(high, if number == 1 { 19.0 } else { 34.0 });
        }
    }

    #[test]
    fn another_step_comes_into_view_with_its_heading_if_there_is_room() {
        // The rows of Step 2 are eight, with the heading nine.
        for (rows, first) in [(9.0, HIGH), (8.5, 0.0), (4.0, 0.0)] {
            let size = vec2(580.0, rows * HIGH + KEYS);
            let mut window = window_of(EVERY_KIND, 5, size);
            window.goes_to(2);
            assert_eq!(window.row("package core").rect().min.y, first, "{rows}");
            // The Package that comes after another one has none right above it.
            window.goes_to(3);
            let is_at_top = window.row("package fresh").rect().min.y == 0.0;
            assert_eq!(is_at_top, rows == 4.0);
            window.goes_to(1);
            assert_eq!(window.row("package tools").rect().min.y, 0.0);
        }
    }

    /// From each Step to each other, in a pane of each height, with nothing selected or some row.
    /// Where the list has to stand is worked out here from where its rows are.
    #[test]
    fn the_step_that_comes_is_as_high_as_it_can_be() {
        for in_view in 2_u8..=16 {
            let height = f32::from(in_view) * HIGH;
            let mut window = window_of(EVERY_KIND, 5, vec2(580.0, height + KEYS));
            let mut chance = usize::from(in_view);
            for number in [
                1, 2, 3, 4, 5, 2, 4, 1, 3, 5, 1, 4, 3, 2, 1, 5, 4, 2, 5, 3, 1,
            ] {
                chance = chance * 1_103 % 65_537;
                let its: Vec<_> = window.rows().iter().map(Node::rect).collect();
                let list = window.list().rect();
                // Some row that is in view is selected, at times.
                let place = its[chance % its.len()];
                if chance % 3 > 0 && list.contains_rect(place) {
                    window.clicks_at(pos2(place.max.x - 2.0, place.center().y));
                }
                window.goes_to(number);

                let rows = window.rows();
                let top = rows[0].rect().min.y;
                let told = |row: &Node<'_>| row.accesskit_node().label().unwrap();
                let of_the_step: Vec<_> = rows
                    .iter()
                    .filter(|row| told(row).ends_with(", in this step"))
                    .map(|row| (row.rect().min.y - top, row.rect().max.y - top))
                    .collect();
                let (first, end) = (of_the_step[0].0, of_the_step.last().unwrap().1);
                let heading = window.harness.get_by_value("crates").rect().min.y - top;
                let is_right_above = (heading + HIGH - first).abs() < 0.01;
                let first = if is_right_above && end - heading <= height + 0.01 {
                    heading
                } else {
                    first
                };
                let most = (rows.last().unwrap().rect().max.y - top - height).max(0.0);
                let mut expected = first.min(most);
                let selected = rows
                    .iter()
                    .find(|row| row.accesskit_node().is_selected() == Some(true));
                if let Some(row) = selected
                    && told(row).ends_with(", in this step")
                {
                    let place = row.rect().translate(vec2(0.0, -top));
                    expected = expected.min(place.min.y).max(place.max.y - height);
                }
                assert!(
                    (-top - expected).abs() < 0.01,
                    "{in_view} rows, step {number}: {top}, {expected}"
                );
            }
        }
    }

    #[test]
    fn what_was_selected_stays_so_and_in_view_or_the_nearest_around_it_is() {
        let text = format!(
            "{}{}",
            "package both a a\n",
            (0..60)
                .map(|at| format!("file 1 code added 1 0 a/{at:02}.rs\n"))
                .collect::<String>()
                + "file 2 tests added 1 0 a/t.rs\npackage both (root) (root)\n"
        );
        let mut window = window_of(&text, 2, vec2(580.0, 10.0 * HIGH + KEYS));
        window.clicks("Code, in step 1");
        window.focuses();
        for _ in 0..50 {
            window.presses(Key::ArrowDown);
        }
        assert_eq!(window.selected().unwrap(), "file 49.rs");
        window.goes_to(1);
        assert_eq!(window.selected().unwrap(), "file 49.rs");
        assert!(window.is_in_view("file 49.rs"));
        // The row of the Step isn't there while it is the current one.
        window.goes_to(2);
        window.presses(Key::Home);
        window.clicks("Code, in step 1");
        window.goes_to(1);
        assert_eq!(window.selected().unwrap(), "package a");
        assert!(window.is_in_view("package a"));
    }

    #[test]
    fn the_same_step_again_changes_nothing() {
        let mut window = window(EVERY_KIND, 2);
        window.clicks("package core");
        window.goes_to(2);
        assert_eq!(window.is_open("package core"), Some(false));
        window.goes_to(4);
        window.goes_to(2);
        assert_eq!(window.is_open("package core"), Some(true));
    }
}

mod led_to_it {
    use super::*;

    #[test]
    fn the_mark_is_on_the_nearest_row_that_is_there() {
        let mut window = window(EVERY_KIND, 2);
        assert_eq!(window.marked(), None);
        for (led_to, row) in [
            (led_to(function(B, "gone"), B), Some("function gone")),
            (led_to(file(A), A), Some("file src/a.rs")),
            // A Function in a File of tests has no row, and that of its File is in a closed one.
            (led_to(function(TEST, "tries"), TEST), Some("package core")),
            (led_to(file("x.rs"), "x.rs"), None),
        ] {
            window.marks(Some(&led_to));
            let its = window.marked();
            let row = if row == Some("package core") {
                assert_eq!(its.as_deref(), Some("Tests"));
                window.clicks("Tests, in step 4");
                assert_eq!(window.marked().as_deref(), Some("file tests/c.rs"));
                window.clicks("package core");
                let its = window.marked();
                window.clicks("package core");
                assert_eq!(its.as_deref(), row);
                continue;
            } else {
                row
            };
            assert_eq!(its.as_deref(), row);
        }
        window.marks(Some(&led_to(function(B, "gone"), B)));
        // You opened the Package yourself, so what it has of that Step is there.
        window.goes_to(3);
        assert_eq!(window.marked().as_deref(), Some("Code"));
        window.marks(None);
        assert_eq!(window.marked(), None);
        assert_eq!(window.selected().unwrap(), "package core");
    }

    #[test]
    fn a_function_beyond_the_limit_is_at_its_file() {
        let functions: String = (0..501)
            .map(|at| format!("function Added 1 0 f{at}\n"))
            .collect();
        let text = format!("package both (root) (root)\nfile 1 code added 501 0 a.rs\n{functions}");
        let mut window = window(&text, 1);
        window.reveals(&led_to(function("a.rs", "f499"), "a.rs"));
        assert_eq!(window.selected().unwrap(), "function f499");
        assert!(window.is_in_view("function f499"));
        let last = led_to(function("a.rs", "f500"), "a.rs");
        window.marks(Some(&last));
        window.reveals(&last);
        assert_eq!(window.selected().unwrap(), "file a.rs");
        assert_eq!(window.marked().unwrap(), "file a.rs");
        assert!(window.is_in_view("file a.rs"));
    }

    /// Every File and Function, from each Step, with rows open and closed in many ways. Which row is
    /// around which is read off the list with all of them open.
    #[test]
    fn the_mark_and_what_is_brought_into_view_are_at_the_nearest_row_from_everywhere() {
        type Its = (usize, Option<bool>, String);
        let read = |window: &Window| -> Vec<Its> {
            let rows = window.rows();
            let its = rows.iter().map(|row| {
                let node = row.accesskit_node();
                let its = node.data();
                (
                    its.level().unwrap(),
                    its.is_expanded(),
                    node.label().unwrap(),
                )
            });
            its.collect()
        };
        let touched = touched(EVERY_KIND);
        let mut all = vec![];
        let packages = touched.folders.iter().flat_map(|folder| &folder.touched);
        for package in packages.chain([&touched.root]) {
            for file in package.steps.iter().flat_map(|its| &its.files) {
                let of = file.id.clone();
                let path = file.path.as_str().to_owned();
                all.push((
                    LedTo {
                        change: of.clone(),
                        file: of.clone(),
                    },
                    true,
                    path,
                ));
                for its in &file.functions {
                    let led_to = LedTo {
                        change: its.id.clone(),
                        file: of.clone(),
                    };
                    all.push((led_to, false, its.change.id().name.as_str().to_owned()));
                }
            }
        }
        assert_eq!(all.len(), 12);
        for number in 1..=5 {
            // So high that all of it is in view.
            let mut window = window_of(EVERY_KIND, number, vec2(580.0, 900.0));
            // Opening one never needs more than there are rows.
            for _ in 0..30 {
                let its = read(&window).into_iter();
                let mut closed = its.filter(|its| its.1 == Some(false));
                if let Some((_, _, told)) = closed.next() {
                    window.asks(&told, Action::Expand);
                }
            }
            let whole = read(&window);
            let mut chance = 11_usize;
            for _ in 0..12 {
                // Three rows change what they are.
                for _ in 0..3 {
                    chance = chance * 1_103 % 65_537;
                    let its = read(&window);
                    let (_, is_open, told) = &its[chance % its.len()];
                    match is_open {
                        Some(true) => drop(window.asks(told, Action::Collapse)),
                        Some(false) => drop(window.asks(told, Action::Expand)),
                        None => {}
                    }
                }
                let before = read(&window);
                for (led_to, is_file, name) in &all {
                    let is_it = |its: &Its| {
                        let its = its.2.split(',').next().unwrap();
                        if *is_file {
                            its.strip_prefix("file ")
                                .is_some_and(|its| name.ends_with(its))
                        } else {
                            its == format!("function {name}")
                        }
                    };
                    let mut at = whole.iter().position(is_it).unwrap();
                    let its = &whole[at];
                    let mut way = vec![its.2.clone()];
                    for around in (0..at).rev() {
                        if whole[around].0 < whole[at].0 {
                            at = around;
                            way.push(whole[at].2.clone());
                        }
                    }
                    let place =
                        |rows: &[Its], told: &str| rows.iter().position(|its| its.2 == told);
                    let nearest = way.iter().find_map(|told| place(&before, told)).unwrap();
                    window.marks(Some(led_to));
                    let mark = window.mark().unwrap();
                    let marked = window.rows()[nearest].rect();
                    assert_eq!(marked.y_range(), mark.y_range(), "{name} in step {number}");
                }
                // Then one of the Step's own, since `Next change` leads to no other.
                let of_the_step: Vec<_> = (all.iter())
                    .filter(|(_, _, name)| {
                        whole.iter().any(|its| {
                            let first = its.2.split(',').next().unwrap();
                            its.2.ends_with(", in this step")
                                && first
                                    .split(' ')
                                    .nth(1)
                                    .is_some_and(|its| name.ends_with(its))
                        })
                    })
                    .collect();
                for (led_to, _, name) in of_the_step {
                    // One that you closed stays so.
                    let is_it = |its: &&Its| {
                        let told = its.2.split(',').next().unwrap();
                        its.1 == Some(true)
                            && told
                                .split(' ')
                                .nth(1)
                                .is_some_and(|its| name.ends_with(its))
                    };
                    if let Some((_, _, told)) = read(&window).iter().find(is_it) {
                        window.asks(told, Action::Collapse);
                    }
                    let before = read(&window);
                    window.reveals(led_to);
                    let after = read(&window);
                    let now = window.selected().unwrap();
                    let short = now.split(' ').nth(1).unwrap();
                    assert!(name.ends_with(short), "{name}: {now}");
                    // What was there is there as it was, but for what is around it, which is open.
                    let at = after
                        .iter()
                        .position(|its| its.2.split(',').next() == Some(&now))
                        .unwrap();
                    let mut level = after[at].0;
                    let mut around = vec![];
                    for its in after[..at].iter().rev() {
                        if its.0 < level {
                            level = its.0;
                            assert_eq!(its.1, Some(true));
                            around.push(its.2.clone());
                        }
                    }
                    for (level, is_open, told) in &before {
                        if !around.contains(told) {
                            let its = (*level, *is_open, told.clone());
                            assert!(after.contains(&its), "{name} in step {number}: {told}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn it_is_brought_into_view_with_what_is_around_it_open_and_takes_no_focus() {
        let mut window = window_of(EVERY_KIND, 2, vec2(580.0, 5.0 * HIGH + KEYS));
        window.clicks("package core");
        window.harness.state_mut().has_a_button = true;
        window.harness.run();
        window.harness.get_by_label("Beside").focus();
        window.harness.run();
        window.reveals(&led_to(function(B, "called"), B));
        assert_eq!(window.selected().unwrap(), "function called");
        assert!(window.is_in_view("function called"));
        assert!(!window.has_focus());
        // It wasn't you who opened it, so it closes when the Step goes.
        window.goes_to(3);
        assert_eq!(window.is_open("package core"), Some(false));
        assert_eq!(window.selected().unwrap(), "package core");
    }

    #[test]
    fn what_has_no_row_changes_nothing() {
        let mut window = window(EVERY_KIND, 2);
        window.clicks("function first");
        window.reveals(&led_to(file("x.rs"), "x.rs"));
        assert_eq!(window.selected().unwrap(), "function first");
    }
}

mod for_a_reader {
    use super::*;

    #[test]
    fn it_is_a_tree_with_every_row_in_view_or_not() {
        let window = window_of(EVERY_KIND, 2, vec2(580.0, 3.0 * HIGH + KEYS));
        let list = window.list();
        let label = list.accesskit_node().label().unwrap();
        assert_eq!(label, "What this pull request touched");
        let row = |node: &Node<'_>| {
            let its = node.accesskit_node();
            let level = its.data().level();
            (its.label().unwrap(), level, its.data().is_expanded())
        };
        let rows: Vec<_> = window.rows().iter().map(row).collect();
        assert_eq!(rows.len(), 13);
        let is = |at: usize, words: &str, level, open| {
            assert_eq!(rows[at], (words.to_owned(), Some(level), open));
        };
        is(
            0,
            "package tools, changed, 1 file, +1 −1, in step 1",
            1,
            Some(false),
        );
        let core = "package core, core-rules, changed, 3 files, +7 −10, in this step";
        is(1, core, 1, Some(true));
        is(2, "file src/a.rs, new, +5 −0, in this step", 2, Some(true));
        is(3, "function first, new, +4 −0, in this step", 3, None);
        is(9, "Tests, in step 4: 1 file, +0 −9", 2, Some(false));
        is(11, "package old, removed, 1 file moved out", 1, None);
        let texts = window.harness.get_all_by_role(Role::Label);
        let texts: Vec<_> = texts.filter_map(|node| node.value()).collect();
        let keys = "↑ ↓ select   → open   ← close   Return see its lines   M open its map";
        assert_eq!(texts, ["crates", "Not touched: git, index", keys]);
    }

    #[test]
    fn nothing_of_it_is_disabled() {
        let mut window = window(EVERY_KIND, 4);
        window.clicks("Code, in step 2");
        window.clicks("file src/a.rs");
        let mut count = 0;
        for role in [Role::Tree, Role::TreeItem, Role::Label, Role::Button] {
            for node in window.harness.get_all_by_role(role) {
                assert!(!node.accesskit_node().is_disabled(), "{node:?}");
                count += 1;
            }
        }
        // The list, its button, three texts and the rows.
        assert_eq!(count, 5 + window.rows().len());
    }

    #[test]
    fn it_opens_closes_and_presses_a_row() {
        let mut window = window(EVERY_KIND, 2);
        assert_eq!(window.asks("file src/a.rs", Action::Collapse), []);
        assert_eq!(window.is_open("file src/a.rs"), Some(false));
        assert_eq!(window.selected().unwrap(), "file src/a.rs");
        // Once more is nothing.
        window.asks("file src/a.rs", Action::Collapse);
        assert_eq!(window.is_open("file src/a.rs"), Some(false));
        assert_eq!(window.asks("file src/a.rs", Action::Expand), []);
        assert_eq!(window.is_open("file src/a.rs"), Some(true));
        assert_eq!(window.asks("file src/a.rs", Action::Click), opened(file(A)));
        assert_eq!(window.is_open("file src/a.rs"), Some(true));
    }

    /// Whoever can't see the list knows of what is left out too.
    #[test]
    fn a_reader_hears_how_many_are_not_there() {
        let file = |name: &str, functions: usize| {
            let its: String = (0..functions)
                .map(|at| format!("function Added 1 0 {name}{at}\n"))
                .collect();
            format!("file 1 code added 1 0 {name}.rs\n{its}")
        };
        let mut text = "package both (root) (root)\n".to_owned();
        text += &file("a", 501);
        text += &["b", "c", "d", "e"].map(|name| file(name, 500)).concat();
        let window = window(&text, 1);
        let told: Vec<_> = window
            .harness
            .query_all_by_role(Role::Label)
            .filter_map(|node| node.value())
            .filter(|value| value.contains("more"))
            .collect();
        assert_eq!(told, ["1 more function", "507 more are not shown"]);
    }

    /// Or it would be an opening of yours, which stays when another Step comes.
    #[test]
    fn asked_to_open_what_is_open_it_does_nothing() {
        let mut window = window(EVERY_KIND, 2);
        for (row, action, is_open) in [
            ("package core", Action::Expand, true),
            ("package tools", Action::Collapse, false),
        ] {
            assert_eq!(window.is_open(row), Some(is_open));
            assert_eq!(window.asks(row, action), []);
            assert_eq!(window.is_open(row), Some(is_open));
            assert_eq!(window.selected(), None);
        }
        assert!(!window.list().accesskit_node().is_focused());
        window.goes_to(1);
        assert_eq!(window.is_open("package core"), Some(false));
        assert_eq!(window.is_open("package tools"), Some(true));
    }

    #[test]
    fn two_things_asked_for_in_one_frame_are_both_done() {
        let mut window = window(EVERY_KIND, 2);
        let rows = ["package fresh", "package tools"];
        for row in rows {
            assert_eq!(window.is_open(row), Some(false), "{row}");
            let (target_node, _) = window.row(row).accesskit_node().locate();
            let request = ActionRequest {
                action: Action::Expand,
                target_tree: TreeId::ROOT,
                target_node,
                data: None,
            };
            let events = &mut window.harness.input_mut().events;
            events.push(Event::AccessKitActionRequest(request));
        }
        window.harness.run();
        for row in rows {
            assert_eq!(window.is_open(row), Some(true), "{row}");
        }
    }

    #[test]
    fn a_row_says_which_of_the_two_it_can_do() {
        let window = window(EVERY_KIND, 2);
        for (row, expands, collapses) in [
            ("package core", false, true),
            ("package fresh", true, false),
            ("function first", false, false),
        ] {
            let node = window.row(row);
            let node = node.accesskit_node();
            let data = node.data();
            assert_eq!(data.supports_action(Action::Expand), expands, "{row}");
            assert_eq!(data.supports_action(Action::Collapse), collapses, "{row}");
        }
    }
}

mod to_the_map {
    use super::*;

    /// The words of the buttons that are drawn in this row, with their places.
    fn buttons(window: &Window, row: &str) -> Vec<(String, Rect)> {
        let place = window.row(row).rect();
        let drawn = window.drawn().into_iter();
        let mut its: Vec<_> = drawn
            .filter(|(text, at)| {
                let words = ["Map", "Open its map", "Step 2", "Go to step 2"];
                words.contains(&&**text) && place.contains(at.center())
            })
            .collect();
        its.sort_by(|(_, a), (_, b)| a.min.x.total_cmp(&b.min.x));
        its
    }

    fn map_of(id: BlockId) -> Vec<Pressed> {
        vec![Pressed {
            map_of: Some(id),
            ..Pressed::default()
        }]
    }

    #[test]
    fn the_button_and_m_ask_for_it_and_nothing_else() {
        let second = function(A, "second");
        for width in [300.0, 580.0] {
            let mut window = window_of(EVERY_KIND, 4, vec2(width, 800.0));
            window.clicks("Code, in step 2");
            window.clicks_the_arrow("file src/a.rs", 3);
            let its = buttons(&window, "function second");
            assert_eq!(its.len(), 1, "{its:?}");
            let pressed = window.clicks_at(its[0].1.center());
            assert_eq!(pressed, map_of(second.clone()));
            assert_eq!(window.selected().unwrap(), "function second");
            window.focuses();
            assert_eq!(window.presses(Key::M), map_of(second.clone()));
            // On a File there is nothing to open.
            window.clicks("file src/a.rs");
            assert_eq!(buttons(&window, "file src/a.rs").len(), 1);
            assert_eq!(window.presses(Key::M), []);
        }
    }

    fn comes_back(window: &mut Window, was: &LedTo) {
        window.harness.state_mut().list.come_back_to(was);
        window.harness.run();
    }

    #[test]
    fn on_the_way_back_the_row_comes_into_view_and_only_what_is_around_it_opens() {
        let functions: String = (0..501)
            .map(|at| format!("function Added 1 0 f{at}\n"))
            .collect();
        let text = format!("package both (root) (root)\nfile 1 code added 501 0 a.rs\n{functions}");
        let mut window = window(&text, 1);
        for row in ["function f400", "function f3,"] {
            let name = row.trim_start_matches("function ").trim_end_matches(',');
            comes_back(&mut window, &led_to(function("a.rs", name), "a.rs"));
            assert!(window.is_in_view(row), "{row}");
            assert!(window.has_focus());
        }
        // Beyond the limit there is only the row of the File.
        window.asks("file a.rs", Action::Collapse);
        comes_back(&mut window, &led_to(function("a.rs", "f500"), "a.rs"));
        assert_eq!(window.selected().unwrap(), "file a.rs");
        window.asks("file a.rs", Action::Collapse);
        comes_back(&mut window, &led_to(function("a.rs", "f3"), "a.rs"));
        assert_eq!(window.selected().unwrap(), "function f3");
        assert_eq!(window.is_open("file a.rs"), Some(true));
    }

    /// What the way back opened is no opening of yours, and a File that you opened yourself is.
    #[test]
    fn what_it_opened_closes_with_the_next_step_unless_you_opened_it() {
        let text = "package both a a\nfile 1 code added 1 0 a/a.rs\nfunction Added 1 0 f\n\
            package both b b\nfile 2 code added 1 0 b/b.rs\n\
            package both (root) (root)\nfile 3 code added 1 0 c.rs\n";
        let was = led_to(function("a/a.rs", "f"), "a/a.rs");
        let go_to = |window: &mut Window, number| {
            window.harness.state_mut().list.go_to(step(number));
            window.harness.run();
        };
        let rows = |window: &Window| {
            let its = window.rows().into_iter();
            its.map(|row| row.accesskit_node().label())
                .collect::<Vec<_>>()
        };
        let mut window = window(text, 1);
        go_to(&mut window, 2);
        let closed = rows(&window);
        comes_back(&mut window, &was);
        assert_eq!(window.selected().unwrap(), "function f");
        // Selecting another row leaves it as it is.
        window.clicks("file b.rs");
        window.row("function f");
        // Another way back keeps what the first one opened.
        comes_back(&mut window, &was);
        go_to(&mut window, 3);
        assert_eq!(window.is_open("package a"), Some(false));
        go_to(&mut window, 2);
        assert_eq!(rows(&window), closed);

        // To reveal what another Step has closes what is around it, as it always did (D-188).
        comes_back(&mut window, &was);
        window.harness.state_mut().list.reveal(&was);
        window.harness.run();
        assert_eq!(rows(&window), closed);

        // You closed it, the way back opened it, and you do so yourself after that.
        for again in [Action::Collapse, Action::Expand] {
            comes_back(&mut window, &was);
            window.asks("package a", Action::Collapse);
            assert_eq!(window.is_open("package a"), Some(false));
            comes_back(&mut window, &was);
            if again == Action::Expand {
                window.asks("package a", Action::Collapse);
                window.asks("package a", Action::Expand);
            }
            go_to(&mut window, 3);
            let is_yours = again == Action::Expand;
            assert_eq!(window.is_open("package a"), Some(is_yours));
            go_to(&mut window, 2);
        }
    }

    #[test]
    fn the_pointer_and_a_reader_get_all_of_its_words_and_of_a_long_name_the_start() {
        let name = "n".repeat(20_000);
        let text = format!(
            "package both (root) (root)\nfile 1 code added 1 0 a.rs\n\
             file 2 code added 1 0 b.rs\nfunction Added 1 0 {name}\n"
        );
        let mut window = window_of(&text, 1, vec2(300.0, 400.0));
        window.clicks("Code, in step 2");
        window.clicks_the_arrow("file b.rs", 2);
        window.clicks("function n");
        let its = buttons(&window, "function n");
        let shown: Vec<_> = its.iter().map(|its| its.0.as_str()).collect();
        assert_eq!(shown, ["Step 2", "Map"]);
        window.harness.get_by_label("Go to step 2");
        let told = window.harness.get_by_label_contains("Open the map of n");
        let told = told.accesskit_node().label().unwrap();
        // The same start as that of every other name from the Repository.
        assert_eq!(told, format!("Open the map of {}…", "n".repeat(10_000)));
        window.harness.hover_at(its[1].1.center());
        window.harness.run_steps(60);
        window.place_of("Open its map (M)");
    }

    /// A name takes what is left of the buttons, also where the one to another Step is there.
    #[test]
    fn a_long_name_ends_before_the_first_button() {
        let name = "a_rather_long_name_".repeat(9);
        let text = format!(
            "package both (root) (root)\nfile 1 code added 1 0 a.rs\n\
             file 2 code added 1 0 b.rs\nfunction Added 1 0 {name}\n"
        );
        for width in [300.0, 479.0, 480.0, 700.0] {
            let mut window = window_of(&text, 1, vec2(width, 400.0));
            window.clicks("Code, in step 2");
            window.clicks_the_arrow("file b.rs", 2);
            let row = format!("function {name}");
            window.clicks(&row);
            let its = buttons(&window, &row);
            assert_eq!(its.len(), 2, "{width}");
            let place = window.row(&row).rect();
            let drawn = window.drawn().into_iter();
            let mut names = drawn.filter(|(text, at)| {
                (text.ends_with("name_") || text == "new") && place.contains(at.center())
            });
            let end = names.by_ref().map(|(_, at)| at.max.x).fold(0.0, f32::max);
            let free = its[0].1.min.x - 10.0 - end;
            assert!((7.0..18.0).contains(&free), "{width}: {free}");
        }
    }

    /// The rows can move while the button is down.
    #[test]
    fn a_press_opens_the_map_of_the_function_that_it_began_on() {
        let mut window = window(EVERY_KIND, 2);
        window.focuses();
        let at = buttons(&window, "function gone")[0].1.center();
        let button = |pressed| Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        window.harness.hover_at(at);
        window.harness.run();
        for is_moved in [false, true] {
            window.harness.event(button(true));
            window.harness.run();
            if is_moved {
                window.asks("file src/a.rs", Action::Collapse);
            }
            let under = |window: &Window, name: &str| {
                let its = buttons(window, name);
                its[0].1.expand(5.0).contains(at)
            };
            assert_eq!(under(&window, "function gone"), !is_moved);
            window.harness.event(button(false));
            window.harness.run();
            assert_eq!(window.asked(), map_of(function(B, "gone")));
        }
    }

    /// Up to each width by itself, and at the longest number that a Step has here.
    #[test]
    fn below_480_the_words_are_short_and_both_stand_beside_each_other() {
        for (width, words) in [
            (280.0, ["Step 2", "Map"]),
            (479.0, ["Step 2", "Map"]),
            (480.0, ["Go to step 2", "Open its map"]),
            (900.0, ["Go to step 2", "Open its map"]),
        ] {
            let mut window = window_of(EVERY_KIND, 4, vec2(width, 800.0));
            window.clicks("Code, in step 2");
            window.clicks_the_arrow("file src/a.rs", 3);
            window.clicks("function second");
            let its = buttons(&window, "function second");
            let texts: Vec<_> = its.iter().map(|(text, _)| &**text).collect();
            assert_eq!(texts, words, "{width}");
            // Each has 10 on both sides of its words, and 8 stand between them.
            let between = its[1].1.min.x - its[0].1.max.x;
            assert!((between - 28.0).abs() < 1.0, "{width}: {between}");
            let end = width - its[1].1.max.x;
            assert!((end - 22.0).abs() < 1.0, "{width}: {end}");
            // A row that isn't selected has the one, and its lines before it.
            let its = buttons(&window, "function first");
            assert_eq!(its.len(), 1, "{width}");
            assert_eq!(its[0].0, words[1]);
        }
    }

    /// It is one stop of its own, whatever the number of Functions.
    #[test]
    fn tab_reaches_that_of_the_selected_function_alone() {
        let mut window = window(EVERY_KIND, 4);
        window.harness.state_mut().has_a_button = true;
        window.clicks("Code, in step 2");
        window.clicks_the_arrow("file src/a.rs", 3);
        window.clicks("function second");
        for told in ["Go to step 2", "Open the map of second", "Beside"] {
            window.presses(Key::Tab);
            let button = window.harness.get_by_label(told);
            assert!(button.accesskit_node().is_focused(), "{told}");
        }
        window.clicks("file src/a.rs");
        for told in ["Go to step 2", "Beside"] {
            window.presses(Key::Tab);
            let button = window.harness.get_by_label(told);
            assert!(button.accesskit_node().is_focused(), "{told}");
        }
    }

    /// It can be scrolled away with its row, and Tab still finds it.
    #[test]
    fn the_keys_get_to_it_out_of_view_and_the_arrows_go_on_from_it() {
        let mut window = window_of(EVERY_KIND, 2, vec2(580.0, 4.0 * HIGH + KEYS));
        window.clicks("package core");
        window.clicks("package core");
        window.focuses();
        while window.selected().as_deref() != Some("function gone") {
            window.presses(Key::ArrowDown);
        }
        window.harness.hover_at(window.list().rect().center());
        window.harness.event(Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(0.0, 2_000.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: Modifiers::NONE,
        });
        window.harness.run_steps(40);
        assert!(!window.is_in_view("function gone"));
        window.presses(Key::Tab);
        let has_it = |window: &Window, name: &str| {
            let told = format!("Open the map of {name}");
            let button = window.harness.query_by_label(&told);
            button.is_some_and(|button| button.accesskit_node().is_focused())
        };
        assert!(has_it(&window, "gone") && window.is_in_view("function gone"));
        window.presses(Key::ArrowDown);
        assert_eq!(window.selected().unwrap(), "function called");
        assert!(window.has_focus());
        window.presses(Key::Tab);
        assert!(has_it(&window, "called"));
        assert_eq!(window.presses(Key::Enter), map_of(function(B, "called")));
    }

    #[test]
    fn the_line_with_the_keys_names_m_in_every_pane() {
        for (width, words) in [
            (280.0, "↑ ↓ → ←   Return lines   M map"),
            (
                580.0,
                "↑ ↓ select   → open   ← close   Return see its lines   M open its map",
            ),
        ] {
            let window = window_of(EVERY_KIND, 2, vec2(width, 400.0));
            assert!(window.place_of(words).max.x <= width - 12.0);
        }
    }
}

mod whole {
    use super::*;

    const DEEP: &str = "package both edge/a-rather-long-folder/of-the-workers/alpha alpha\n\
        file 1 code modified 1 0 edge/a-rather-long-folder/of-the-workers/alpha/x.rs\n\
        package both edge/a-rather-long-folder/of-the-workers/beta beta\n\
        file 1 code added 1 0 edge/a-rather-long-folder/of-the-workers/beta/a-file-with-a-rather-long-name.rs\n\
        other edge/a-rather-long-folder/of-the-workers/a-package-with-a-rather-long-name-too x\n\
        package both (root) (root)\n";
    const FOLDER: &str = "edge/a-rather-long-folder/of-the-workers";
    const LONG: &str = "a-file-with-a-rather-long-name.rs\nnew";
    const OTHERS: &str = "Not touched: a-package-with-a-rather-long-name-too";

    /// The text that stands outside the rows, in letters as large as those of our words.
    fn shown(window: &Window, whole: &str) -> bool {
        window.drawn().iter().any(|(text, _)| text == whole)
    }

    fn hovers_over(window: &mut Window, over: &str) {
        let texts = window.harness.query_all_by_role(Role::Label);
        let mut its = texts.filter(|node| node.value().is_some_and(|it| it.starts_with(over)));
        let at = its.next().unwrap().rect().center();
        drop(its);
        window.harness.hover_at(at);
        window.harness.run_steps(60);
    }

    fn hovers(window: &mut Window, over: &str) -> bool {
        hovers_over(window, over);
        let whole = if over == "edge" { FOLDER } else { OTHERS };
        // In a wide pane it stands in the row, and only once.
        let count = window
            .drawn()
            .iter()
            .filter(|(text, _)| text == whole)
            .count();
        assert!(count < 2);
        count == 1
    }

    #[test]
    fn a_heading_and_what_was_not_touched_are_there_at_the_pointer_if_they_are_cut() {
        for over in ["edge", "Not touched"] {
            let mut narrow = window_of(DEEP, 1, vec2(240.0, 400.0));
            let whole = if over == "edge" { FOLDER } else { OTHERS };
            assert!(!shown(&narrow, whole), "{over}");
            assert!(hovers(&mut narrow, over), "{over}");
            let mut wide = window_of(DEEP, 1, vec2(700.0, 400.0));
            let before = wide.drawn().len();
            hovers(&mut wide, over);
            assert_eq!(wide.drawn().len(), before, "{over}");
        }
    }

    /// At every width, also where only the comma has no room any more.
    #[test]
    fn what_was_not_touched_is_there_at_the_pointer_if_and_only_if_it_is_cut() {
        let text = "package both a a\nfile 1 code modified 1 0 a/x.rs\n\
            other a-package-with-a-rather-long-name x\nother two two\n\
            package both (root) (root)\n";
        let whole = "Not touched: a-package-with-a-rather-long-name, two";
        let mut seen = std::collections::BTreeSet::new();
        for width in 180_u16..=420 {
            let mut window = window_of(text, 1, vec2(f32::from(width), 300.0));
            let is_cut = window
                .drawn()
                .iter()
                .any(|(text, _)| text.contains('…') && text.contains("name"));
            // On one line it stands there itself.
            let is_whole = shown(&window, whole);
            let texts = window.harness.query_all_by_role(Role::Label);
            let mut its = texts.filter(|it| it.value().is_some_and(|it| it.starts_with("Not")));
            let at = its.next().unwrap().rect().center();
            drop(its);
            window.harness.hover_at(at);
            window.harness.run_steps(60);
            let count = window
                .drawn()
                .iter()
                .filter(|(text, _)| text == whole)
                .count();
            assert_eq!(count, usize::from(is_cut || is_whole), "{width}");
            seen.insert(is_cut);
        }
        assert_eq!(seen.len(), 2);
    }

    /// How many more there are is a part of it.
    #[test]
    fn of_very_many_that_were_not_touched_the_number_is_there_too() {
        let mut text = "package both a a\nfile 1 code modified 1 0 a/x.rs\n".to_owned();
        text += &format!("other a{} x\n", "a".repeat(80));
        text.extend((1..53).map(|at| format!("other p{at:02} x\n")));
        text += "package both (root) (root)\n";
        let mut window = window_of(&text, 1, vec2(300.0, 300.0));
        hovers_over(&mut window, "Not touched");
        let drawn = window.drawn();
        let its = drawn
            .iter()
            .find(|(text, _)| text.ends_with("p49 and 3 more"));
        assert!(its.is_some(), "{drawn:?}");
    }

    #[test]
    fn for_the_keys_a_cut_row_stands_beside_itself_while_the_list_has_the_focus() {
        let mut window = window_of(DEEP, 1, vec2(240.0, 400.0));
        let both = format!("{FOLDER}\nbeta\nchanged, 1 file");
        let of_package = format!("{FOLDER}\nalpha\nchanged, 1 file");
        // One that you clicked is only there at the pointer.
        window.clicks("file a-file");
        window.harness.input_mut().events.push(Event::PointerGone);
        window.harness.run_steps(60);
        assert!(!shown(&window, LONG));
        // Out to its Package, whose folder is cut, and in again.
        window.presses(Key::ArrowLeft);
        window.presses(Key::ArrowLeft);
        assert_eq!(window.selected().unwrap(), "package beta");
        assert!(shown(&window, &both), "{:?}", window.drawn());
        window.presses(Key::ArrowRight);
        window.presses(Key::ArrowRight);
        assert_eq!(
            window.selected().unwrap(),
            "file a-file-with-a-rather-long-name.rs"
        );
        assert!(shown(&window, LONG) && !shown(&window, &both));
        // Beside the row, and not over it.
        let row = window.row("file a-file").rect();
        assert!(!row.shrink(1.0).intersects(window.place_of(LONG)));
        // Return doesn't take it away, but a click does, and so does the end of the focus.
        window.presses(Key::Enter);
        assert!(shown(&window, LONG));
        window.clicks("file a-file");
        window.harness.input_mut().events.push(Event::PointerGone);
        window.harness.run_steps(60);
        assert!(!shown(&window, LONG));
        // Return selects nothing.
        window.presses(Key::Enter);
        assert!(!shown(&window, LONG));
        window.presses(Key::ArrowUp);
        window.presses(Key::ArrowDown);
        assert!(shown(&window, LONG));
        window.harness.state_mut().has_a_button = true;
        window.presses(Key::Tab);
        assert!(!window.has_focus());
        assert!(!shown(&window, LONG));
        // A row that isn't cut has nothing.
        for _ in 0..5 {
            window.focuses();
            window.presses(Key::ArrowUp);
        }
        assert_eq!(window.selected().unwrap(), "package alpha");
        assert!(shown(&window, &of_package));
        window.presses(Key::ArrowDown);
        assert_eq!(window.selected().unwrap(), "file x.rs");
        assert!(window.drawn().iter().all(|(text, _)| !text.contains('\n')));
    }

    /// The folder of a Package stands there also if its own row isn't cut, but never beside the one
    /// that stands in no folder.
    #[test]
    fn a_cut_folder_is_there_beside_each_of_its_packages_and_no_other() {
        let text = format!(
            "package both {FOLDER}/p p\nfile 1 code modified 1 0 {FOLDER}/p/x.rs\n\
             package both (root) (root)\nfile 1 code modified 1 0 y.rs\n"
        );
        let mut window = window_of(&text, 1, vec2(260.0, 400.0));
        window.focuses();
        let mut beside = vec![];
        for _ in 0..4 {
            window.presses(Key::ArrowDown);
            let drawn = window.drawn();
            let its = drawn.iter().find(|(text, _)| text.contains(FOLDER));
            beside.push((window.selected().unwrap(), its.map(|its| its.0.clone())));
        }
        println!("{beside:?}");
        for (row, its) in &beside {
            let whole = format!("{FOLDER}\np\nchanged, 1 file");
            let expected = (row == "package p").then_some(whole);
            assert_eq!(its, &expected, "{row}");
        }
        let rows: std::collections::BTreeSet<_> = beside.iter().map(|its| &its.0).collect();
        assert_eq!(rows.len(), 4, "{rows:?}");
    }

    /// The map showed the whole name, and the way back selects the row and no key does.
    #[test]
    fn on_the_way_back_from_the_map_nothing_stands_beside_the_row() {
        let mut window = window_of(DEEP, 1, vec2(240.0, 400.0));
        let its = "edge/a-rather-long-folder/of-the-workers/beta/a-file-with-a-rather-long-name.rs";
        window.clicks("file a-file");
        window.presses(Key::ArrowUp);
        window.presses(Key::ArrowDown);
        assert!(shown(&window, LONG));
        let list = &mut window.harness.state_mut().list;
        list.come_back_to(&led_to(file(its), its));
        window.harness.run();
        window.harness.input_mut().events.push(Event::PointerGone);
        window.harness.run_steps(60);
        assert!(window.has_focus() && !shown(&window, LONG));
    }

    /// As wide as it needs, and not as the one of the row before.
    #[test]
    fn it_has_one_line_for_each_thing_it_says() {
        let mut window = window_of(DEEP, 1, vec2(500.0, 400.0));
        window.harness.state_mut().width = Some(240.0);
        window.harness.run();
        window.clicks("file a-file");
        for (key, lines) in [(Key::ArrowUp, 3), (Key::ArrowDown, 2), (Key::ArrowUp, 3)] {
            window.presses(key);
            let shapes = window.harness.output().shapes.iter();
            let rows = shapes.filter_map(|clipped| match &clipped.shape {
                Shape::Text(its) if its.galley.text().contains('\n') => Some(its.galley.rows.len()),
                _ => None,
            });
            assert_eq!(rows.collect::<Vec<_>>(), [lines]);
        }
    }

    #[test]
    fn it_goes_with_its_row_when_that_is_scrolled_away() {
        let many: String = (0..40)
            .map(|at| {
                format!("file 1 code added 1 0 a/{at:02}-a-file-with-a-rather-long-name.rs\n")
            })
            .collect();
        let text = format!("package both a a\n{many}package both (root) (root)\n");
        let mut window = window_of(&text, 1, vec2(240.0, 200.0));
        let first = "00-a-file-with-a-rather-long-name.rs\nnew";
        window.focuses();
        window.presses(Key::ArrowDown);
        window.presses(Key::ArrowDown);
        assert!(shown(&window, first));
        for (down, is_there) in [(400.0, false), (-400.0, true)] {
            window.harness.hover_at(pos2(20.0, 100.0));
            window.harness.event(Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: vec2(0.0, -down),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
                modifiers: Modifiers::NONE,
            });
            window.harness.input_mut().events.push(Event::PointerGone);
            window.harness.run_steps(60);
            assert_eq!(shown(&window, first), is_there, "{down}");
        }
    }

    /// The window has egui's dark theme, whatever the system has.
    #[test]
    fn what_stands_there_is_light_on_dark() {
        let mut window = window_of(DEEP, 1, vec2(240.0, 400.0));
        window.harness.ctx.set_theme(egui::Theme::Dark);
        window.focuses();
        window.presses(Key::ArrowDown);
        let text = format!("{FOLDER}\nalpha\nchanged, 1 file");
        let at = window.place_of(&text);
        let shapes: Vec<_> = window.harness.output().shapes.iter().collect();
        let light = |color: egui::Color32| egui::Rgba::from(color).intensity();
        let of_text = shapes.iter().find_map(|clipped| match &clipped.shape {
            Shape::Text(its) if its.galley.text() == text => {
                Some(light(its.galley.job.sections[0].format.color))
            }
            _ => None,
        });
        // What is drawn last around it. A frame with a shadow is two shapes in one.
        let all = shapes.iter().flat_map(|clipped| match &clipped.shape {
            Shape::Vec(its) => &its[..],
            its => std::slice::from_ref(its),
        });
        let mut grounds = all.filter_map(|shape| match shape {
            Shape::Rect(its) if its.rect.contains_rect(at) && its.fill.a() == 255 => {
                Some(light(its.fill))
            }
            _ => None,
        });
        let ground = grounds.next_back().unwrap();
        assert!(
            of_text.unwrap() > 0.7 && ground < 0.1,
            "{of_text:?} {ground}"
        );
    }

    #[test]
    fn in_a_wide_pane_the_keys_show_nothing_beside_a_row() {
        let mut window = window_of(DEEP, 1, vec2(700.0, 400.0));
        window.focuses();
        for _ in 0..6 {
            window.presses(Key::ArrowDown);
            assert!(window.drawn().iter().all(|(text, _)| !text.contains('\n')));
        }
    }
}

mod how_it_looks {
    use super::*;

    /// What a button has on each side of its words.
    const AROUND_WORDS: f32 = 10.0;

    fn is_of_a_button(text: &str) -> bool {
        ["Map", "Open its map"].contains(&text)
    }

    /// Names of 1,000 letters in each place that has one.
    fn long() -> String {
        let name = "n".repeat(1_000);
        format!(
            "package both a/{name}A {name}B\nfile 1 code from:old/{name}C 1 0 a/{name}A/{name}D\n\
             function Added 1 0 {name}E\nother a/{name}F x\nother a/g g\n\
             package both (root) (root)\n"
        )
    }

    #[test]
    fn nothing_lies_on_anything_else_whatever_the_width() {
        let many = "package both a/a-long-name x\nfile 1 code added 1234567 7654321 a/a-long-name/x.rs\n\
            package both (root) (root)\n";
        for text in [EVERY_KIND, many, &long(), PULL_REQUEST_538] {
            // The first is that of the smallest window.
            for width in [280.0, 300.0, 340.0, 420.0, 500.0, 580.0, 900.0] {
                let window = window_of(text, 1, vec2(width, 800.0));
                let drawn = window.drawn();
                for (at, (text, place)) in drawn.iter().enumerate() {
                    assert!(place.min.x >= 0.0, "{width}: {text}");
                    for (other, its) in &drawn[at + 1..] {
                        let is_apart = !place.shrink(0.5).intersects(its.shrink(0.5));
                        assert!(is_apart, "{width}: {text:?} {other:?}");
                    }
                }
                let lines = drawn.iter().filter(|(text, _)| text.contains(" −"));
                for (text, place) in lines {
                    // In the row of a Function a button comes after them.
                    let is_beside = |its: &&(String, Rect)| {
                        is_of_a_button(&its.0) && its.1.y_range().contains(place.center().y)
                    };
                    let button = drawn.iter().find(is_beside);
                    let end = button.map_or(width - 12.0, |its| its.1.min.x - AROUND_WORDS - 8.0);
                    assert!((place.max.x - end).abs() < 1.0, "{width}: {text}");
                }
            }
        }
    }

    #[test]
    fn the_rows_of_the_step_have_its_tint_and_no_others() {
        let mut text = "package both a a\nfile 1 code modified 1 0 a/a.rs\n".to_owned();
        for at in 0..501 {
            text += &format!("function Body 1 0 f{at}\n");
        }
        text += "file 2 code added 1 0 a/b.rs\npackage both (root) (root)\n";
        let mut window = window(&text, 1);
        window.harness.run();
        let count = |window: &Window| {
            let shapes = window.harness.output().shapes.iter();
            let tints = shapes.filter(|clipped| {
                matches!(&clipped.shape, Shape::Rect(its) if its.fill == look::CURRENT_STEP)
            });
            tints.count()
        };
        // All that is in view.
        assert_eq!(count(&window), 36);
        window.focuses();
        window.presses(Key::ArrowDown);
        // To the end, where the File of another Step and the root stand.
        for _ in 0..20 {
            window.presses(Key::PageDown);
        }
        let drawn = window.drawn();
        let more = drawn.iter().find(|(text, _)| text == "1 more function");
        assert!(more.is_some(), "{drawn:?}");
        assert_eq!(count(&window), 34);
    }

    #[test]
    fn a_name_that_is_too_long_loses_its_start() {
        let window = window(&long(), 1);
        let drawn = window.drawn();
        for end in ["A", "C", "D", "E", "F,"] {
            let mut its = drawn
                .iter()
                .filter(|(text, _)| text.ends_with(&format!("n{end}")));
            if end == "C" {
                // It gives way to the name.
                assert!(its.next().is_none());
                continue;
            }
            let (text, _) = its.next().unwrap_or_else(|| panic!("{end}: {drawn:?}"));
            assert!(text.starts_with('…'), "{text}");
        }
    }

    #[test]
    fn what_gives_way_in_a_narrow_pane() {
        let row = |width: f32, name: &str| {
            let window = window_of(EVERY_KIND, 2, vec2(width, 400.0));
            let place = window.row(name).rect();
            let drawn = window.drawn();
            let mut its: Vec<_> = drawn
                .into_iter()
                .filter(|(_, its)| place.contains(its.center()))
                .collect();
            its.sort_by(|(_, a), (_, b)| a.min.x.total_cmp(&b.min.x));
            its.into_iter().map(|(text, _)| text).collect::<Vec<_>>()
        };
        let moved = "file src/b.rs";
        assert_eq!(
            row(580.0, moved),
            ["src/b.rs", "moved from", "crates/old/b.rs", "+2 −1"]
        );
        let cut = row(340.0, moved);
        assert_eq!(cut[..2], ["src/b.rs", "moved from"]);
        assert!(
            cut[2].starts_with('…') && cut[2].ends_with("/b.rs"),
            "{cut:?}"
        );
        assert_eq!(row(280.0, moved), ["src/b.rs", "moved", "+2 −1"]);
        assert_eq!(row(220.0, moved), ["src/b.rs", "+2 −1"]);
        let package = "package core";
        let lines = "3 files, +7 −10";
        assert_eq!(
            row(580.0, package),
            ["core", "core-rules", "changed", lines]
        );
        assert_eq!(row(300.0, package), ["core", "changed", lines]);
        assert_eq!(row(240.0, package), ["core", "changed", "+7 −10"]);
        assert_eq!(row(180.0, package), ["core", "+7 −10"]);
        // Each goes only after the one before it, and all that is there is whole but for that.
        let mut before = 4;
        for width in (150_u16..=400).rev().step_by(5) {
            let its = row(f32::from(width), package);
            let has = |text: &str| usize::from(its.iter().any(|its| its.starts_with(text)));
            assert_eq!(its[0], "core");
            let kept = [has("core-") + has("…"), has("3 files"), has("changed"), 1];
            assert!(kept.is_sorted(), "{width}: {its:?}");
            let count = kept.iter().sum();
            assert!(count <= before, "{width}: {its:?}");
            before = count;
        }
        assert_eq!(before, 1);
    }

    /// The old name goes before our words and our words before the new name, and then they are the
    /// short ones: `new` for a copy, since the old one is where it was.
    #[test]
    fn where_a_function_came_from_gives_way_in_a_narrow_pane() {
        for (kind, words, short) in [
            (OriginKind::Moved, "moved from", "moved"),
            (OriginKind::Copied, "most of its code is from", "new"),
        ] {
            let row = |width: f32| {
                let mut window = window_of(EVERY_KIND, 2, vec2(width, 400.0));
                let old = "a_rather_long_old_name";
                let origins = from("crates/core/src/a.rs", "first", old, kind);
                let list = &mut window.harness.state_mut().list;
                list.name_origins(Arc::new(origins));
                window.harness.run();
                let its = in_row(&window, "function first");
                let its = its.into_iter().map(|(text, _)| text);
                let is_ours = |text: &String| !["Open its map", "Map"].contains(&&**text);
                its.filter(is_ours).collect::<Vec<_>>()
            };
            let whole = "a_rather_long_old_name";
            // From 480 on the button is longer, so the name has less room there than just below it.
            let mut seen = BTreeSet::new();
            for widths in [48_u8..=80, 28..=47] {
                let ranks = widths.map(|width| {
                    let its = row(f32::from(width) * 10.0);
                    let its: Vec<_> = its.iter().map(String::as_str).collect();
                    match its[..] {
                        ["first", "+4 −0"] => 0,
                        ["first", ours, "+4 −0"] if ours == short => 1,
                        ["first", ours, old, "+4 −0"] if ours == words && old == whole => 3,
                        ["first", ours, old, "+4 −0"] if ours == words => {
                            assert!(old.starts_with('…') && old.ends_with("ame"), "{old}");
                            2
                        }
                        _ => panic!("{width}: {its:?}"),
                    }
                });
                let ranks: Vec<_> = ranks.collect();
                assert!(ranks.is_sorted(), "{ranks:?}");
                seen.extend(ranks);
            }
            assert_eq!(seen, [0, 1, 2, 3].into());
            assert_eq!(row(800.0), ["first", words, whole, "+4 −0"]);
        }
    }

    /// Our words have a short form only where an old name or path stands after them.
    #[test]
    fn that_files_left_a_package_stays_whole_without_its_other_name() {
        let text = "package both crates/core core-rules\nfile 1 code modified 1 0 crates/core/x.rs\n\
            out crates/core/old.rs\npackage both (root) (root)\n";
        // Its other name goes first, and then the number of Files.
        for (width, lines) in [(380.0, "1 file, +1 −0"), (330.0, "+1 −0")] {
            let window = window_of(text, 1, vec2(width, 400.0));
            let its = in_row(&window, "package core");
            let its: Vec<_> = its.iter().map(|(text, _)| text.as_str()).collect();
            assert_eq!(its, ["core", "changed, 1 file moved out", lines]);
        }
    }

    /// What is drawn in this row, from the left.
    fn in_row(window: &Window, name: &str) -> Vec<(String, Rect)> {
        let place = window.row(name).rect();
        let drawn = window.drawn().into_iter();
        let mut its: Vec<_> = drawn
            .filter(|(_, its)| place.contains(its.center()))
            .collect();
        its.sort_by(|(_, a), (_, b)| a.min.x.total_cmp(&b.min.x));
        its
    }

    /// Point 5 of D-188 at each width, worked out here from how wide each text is where all have
    /// room, and compared with what is drawn and where.
    #[test]
    fn what_gives_way_does_so_at_the_width_decided() {
        let text = "package both crates/a-rather-long-name-of-a-package its-other-name\n\
            file 1 code modified 7 10 crates/a-rather-long-name-of-a-package/x.rs\n\
            package both crates/core core-rules\n\
            file 2 code from:crates/old/b.rs 2 1 crates/core/src/b.rs\n\
            file 2 code from:crates/old/c.rs 2 1 crates/core/src/a-rather-long-name/c.rs\n\
            package both (root) (root)\n";
        let (gap, least_of_name, least_of_other, side) = (8.0, 100.0, 40.0, 12.0);
        for (row, begins) in [
            ("package a-rather", 56.0),
            ("package core", 56.0),
            ("file src/b.rs", 93.0),
            ("file src/a-rather", 93.0),
        ] {
            let mut window = window_of(text, 2, vec2(900.0, 400.0));
            let whole = in_row(&window, row);
            let wide = |start: &str| {
                let its = whole.iter().find(|(text, _)| text.starts_with(start));
                its.unwrap_or_else(|| panic!("{start}: {whole:?}"))
                    .1
                    .width()
            };
            let (name, lines) = (&whole[0], &whole[3]);
            assert!((name.1.min.x - begins).abs() < 0.6, "{row}: {name:?}");
            // Its font has one width for all.
            let one = lines.1.width() / lines.0.chars().count() as f32;
            let is_package = row.starts_with("package");
            let (word, other) = if is_package {
                ("changed", &whole[1])
            } else {
                ("moved from", &whole[2])
            };
            let name_needs = name.1.width().min(least_of_name);
            let mut seen = std::collections::BTreeSet::new();
            for width in (170_u16..=680).rev() {
                let width = f32::from(width);
                window.harness.set_size(vec2(width, 400.0));
                window.harness.run();
                let its = in_row(&window, row);
                let room = width - side - name.1.min.x;

                let shorter = lines.0.split_once(", ").map_or(&*lines.0, |(_, its)| its);
                let has_files = room - lines.1.width() - gap - wide(word) - gap >= name_needs;
                let lines = if has_files { &*lines.0 } else { shorter };
                let room = room - lines.chars().count() as f32 * one - gap;
                let for_other =
                    room - name.1.width() - gap - wide(word) - if is_package { gap } else { 4.0 };
                let said = |start: &str| its.iter().find(|(text, _)| text == start);
                let (last, place) = its.last().unwrap();
                assert_eq!(last, lines, "{row} at {width}: {its:?}");
                assert!((place.max.x - (width - side)).abs() < 1.0);

                let is_there = its[1..].iter().any(|(text, _)| {
                    *text == other.0
                        || text
                            .strip_prefix('…')
                            .is_some_and(|end| other.0.ends_with(end))
                });
                // A letter more or less is how near a cut comes.
                let (letter, off) = (10.0, 5.0);
                if is_there {
                    assert!(
                        for_other > least_of_other - off,
                        "{row} at {width}: {its:?}"
                    );
                    let its = its
                        .iter()
                        .find(|(text, _)| *text == other.0 || text.starts_with('…'));
                    let (text, place) = its.unwrap();
                    assert!(place.width() < for_other + off, "{row} at {width}: {text}");
                    let is_whole = *text == other.0;
                    let is_near = place.width() > for_other - letter - off;
                    assert!(is_whole || is_near, "{row} at {width}: {text}");
                    assert!(is_whole || place.width() >= least_of_other);
                } else {
                    let is_short = for_other < least_of_other + letter + off;
                    assert!(
                        is_short || (is_package && !has_files),
                        "{row} at {width}: {its:?}"
                    );
                }
                let word = if is_there || is_package {
                    word
                } else {
                    "moved"
                };
                let wide_word = if word == "moved" {
                    window_word(&its)
                } else {
                    Some(wide(word))
                };
                let has_word = said(word).is_some();
                if let Some(wide_word) = wide_word {
                    assert_eq!(
                        has_word,
                        room - wide_word - gap >= name_needs,
                        "{row} at {width}: {its:?}"
                    );
                }
                let for_name = room
                    - if has_word {
                        wide_word.unwrap() + gap
                    } else {
                        0.0
                    };
                let (text, place) = &its[0];
                assert!((place.min.x - name.1.min.x).abs() < 0.6);
                let is_whole = *text == name.0;
                // A point over, it stays whole.
                if (name.1.width() - for_name).abs() > 1.5 {
                    assert_eq!(
                        is_whole,
                        name.1.width() < for_name,
                        "{row} at {width}: {its:?}"
                    );
                }
                if !is_whole {
                    assert!(text.starts_with('…'));
                    assert!(
                        place.width() <= for_name + 1.5 && place.width() > for_name - 14.0,
                        "{row} at {width}: {its:?}"
                    );
                }
                for pair in its[..its.len() - 1].windows(2) {
                    let between = pair[1].1.min.x - pair[0].1.max.x;
                    let expected = if pair[0].0 == "moved from" { 4.0 } else { gap };
                    assert!(
                        (between - expected).abs() < 1.0,
                        "{row} at {width}: {its:?}"
                    );
                }
                seen.insert((is_there, has_files, has_word, is_whole));
            }
            assert!(seen.len() >= 4, "{row}: {seen:?}");
        }
    }

    /// The narrowest old path that is there at any width, of many with letters of many widths.
    #[test]
    fn an_old_path_is_there_from_40_on() {
        let mut least = f32::INFINITY;
        for from in ["a/tit.rs", "a/fij.rs", "a/cl.rs"] {
            let text =
                format!("package both (root) (root)\nfile 2 code from:crates/{from} 2 1 b.rs\n");
            let mut window = window_of(&text, 2, vec2(900.0, 200.0));
            for width in (400..800).map(|half| half as f32 / 2.0) {
                window.harness.state_mut().width = Some(width);
                window.harness.run();
                let its = in_row(&window, "file b.rs");
                let cut = its.iter().find(|(text, _)| text.starts_with('…'));
                least = least.min(cut.map_or(f32::INFINITY, |(_, place)| place.width()));
            }
        }
        assert!((40.0..41.0).contains(&least), "{least}");
    }

    /// How wide `moved` is, if it stands there.
    fn window_word(its: &[(String, Rect)]) -> Option<f32> {
        let its = its[1..].iter().find(|(text, _)| text == "moved");
        its.map(|(_, place)| place.width())
    }

    #[test]
    fn in_a_pane_of_another_width_or_on_another_screen_the_rows_fit_anew() {
        // So high that nothing scrolls.
        let size = vec2(360.0, 900.0);
        let mut window = window_of(EVERY_KIND, 2, vec2(580.0, 900.0));
        window.harness.set_size(size);
        window.harness.run();
        assert_eq!(window.drawn(), window_of(EVERY_KIND, 2, size).drawn());

        let mut there = window_of(EVERY_KIND, 2, size);
        there.harness.set_pixels_per_point(1.3);
        there.harness.run();
        // Made while the screen was that already.
        let mut anew = window_of(EVERY_KIND, 1, size);
        anew.harness.set_pixels_per_point(1.3);
        anew.harness.run();
        anew.goes_to(2);
        assert_ne!(there.drawn(), window.drawn());
        assert_eq!(there.drawn(), anew.drawn());

        // Another screen alone, with a room as wide as before. Letters are a little wider or
        // narrower there, which in 200 tells whether `first` is whole.
        let of_step = |number| {
            let mut window = window_of(EVERY_KIND, number, vec2(400.0, 900.0));
            window.harness.state_mut().width = Some(200.0);
            window.harness.run();
            let before = window.drawn();
            // Nothing goes beyond its room, though the window does.
            let beyond = before.iter().find(|(_, place)| place.max.x > 200.0);
            assert_eq!(beyond, None);
            window.harness.set_pixels_per_point(1.3);
            window.harness.run();
            (window, before)
        };
        let (there, before) = of_step(2);
        let (mut anew, _) = of_step(1);
        anew.goes_to(2);
        assert_ne!(there.drawn(), before);
        assert_eq!(there.drawn(), anew.drawn());
    }

    /// It keeps some of how the rows fitted before. So whatever was before, it has to look and sound
    /// as one that never was any other.
    #[test]
    fn after_other_widths_steps_and_rows_it_is_like_a_new_one() {
        let names = |of: &str| -> String {
            let names = (0..30).map(|at| format!("other {of}/n{at} {of}-name-{at}\n"));
            names.collect()
        };
        let text = names("aa") + EVERY_KIND + &names("zz");
        let room = vec2(700.0, 3_000.0);
        let mut window = window_of(&text, 1, room);
        let mut steps_and_rows: Vec<Result<u32, (String, Action)>> = vec![];
        let does = |window: &mut Window, act: &Result<u32, (String, Action)>| match act {
            Ok(number) => window.goes_to(*number),
            Err((row, action)) => drop(window.asks(row, *action)),
        };
        let mut chance = 7_usize;
        for turn in 0..60 {
            chance = chance * 1_103 % 65_537;
            let any = chance / 7;
            match chance % 3 {
                0 => {
                    window.harness.state_mut().width = Some(200.0 + (any % 5) as f32 * 100.0);
                    window.harness.run();
                }
                1 => steps_and_rows.push(Ok(u32::try_from(any % 5).unwrap() + 1)),
                _ => {
                    let rows = window.rows();
                    let its = rows.iter().map(|row| row.accesskit_node());
                    let can = its.filter(|row| row.data().is_expanded().is_some());
                    let can: Vec<_> = can.collect();
                    let row = &can[any % can.len()];
                    let is_open = row.data().is_expanded() == Some(true);
                    let action = [Action::Expand, Action::Collapse][usize::from(is_open)];
                    steps_and_rows.push(Err((row.label().unwrap(), action)));
                }
            }
            if !chance.is_multiple_of(3) {
                does(&mut window, steps_and_rows.last().unwrap());
            }

            // It has never fitted anything in another width.
            let width = window.harness.state().width.unwrap_or(room.x);
            let mut new = window_of(&text, 1, vec2(width, room.y));
            for act in &steps_and_rows {
                does(&mut new, act);
            }
            assert_eq!(window.drawn(), new.drawn(), "turn {turn}");
            assert_eq!(heard(&window), heard(&new), "turn {turn}");
        }
    }

    /// All that a reader has in the list, with its place.
    fn heard(window: &Window) -> Vec<(String, Rect)> {
        let texts = window.harness.query_all_by_role(Role::Label);
        let its = window.rows().into_iter().chain(texts);
        let its = its.map(|node| {
            let words = node.accesskit_node().label().or(node.value());
            (words.unwrap(), node.rect())
        });
        its.collect()
    }

    /// Whatever stands in a row, at many widths: with the pointer on it all of it is there if some of
    /// it isn't in the row, and else nothing is.
    #[test]
    fn the_pointer_shows_a_row_whole_if_and_only_if_it_is_cut() {
        let text = "package both a/a-rather-long-name x\nfile 2 code added 1 0 a/a-rather-long-name/i.rs\n\
            package both a/b b\nfile 2 code from:a/c.rs 1 0 a/b/i.rs\n\
            file 2 code added 1 0 a/b/a-rather-long-name.rs\nfunction Added 1 0 a_rather_long_function\n\
            package both (root) (root)\n";
        let rows = [
            "package a-rather",
            "package b",
            "file i.rs, moved",
            "file a-rather",
            "function a_rather",
        ];
        let whole = window_of(text, 2, vec2(900.0, 400.0));
        for row in rows {
            let all: Vec<_> = in_row(&whole, row)
                .into_iter()
                .map(|its| its.0)
                .filter(|text| !is_of_a_button(text))
                .collect();
            let mut seen = std::collections::BTreeSet::new();
            for width in (200_u16..=560).step_by(30).chain([900]) {
                let mut window = window_of(text, 2, vec2(f32::from(width), 400.0));
                let there: Vec<_> = in_row(&window, row)
                    .into_iter()
                    .map(|its| its.0)
                    .filter(|text| !is_of_a_button(text))
                    .collect();
                let before = window.drawn().len();
                let at = window.row(row).rect().center();
                window.harness.hover_at(at);
                window.harness.run_steps(60);
                let is_shown = window.drawn().len() > before;
                assert_eq!(is_shown, there != all, "{row} at {width}: {there:?}");
                seen.insert(is_shown);
            }
            assert!(seen.contains(&false), "{row}");
        }
    }

    /// Also if it is only the number of Files.
    #[test]
    fn whatever_has_gone_is_there_at_the_pointer() {
        let mut window = window_of(EVERY_KIND, 2, vec2(240.0, 400.0));
        let at = window.row("package tools").rect().center();
        assert!(window.drawn().iter().any(|(text, _)| text == "+1 −1"));
        window.harness.hover_at(at);
        window.harness.run_steps(60);
        let drawn = window.drawn();
        let whole = "tools\nchanged, 1 file";
        assert!(drawn.iter().any(|(text, _)| text == whole), "{drawn:?}");
    }

    /// Only what there is stands there, and a mark in a name by its number.
    #[test]
    fn at_the_pointer_a_mark_is_its_number_and_nothing_is_empty() {
        let text = "package both (root) (root)\nfile 1 code added 1 0 a.rs\n\
            file 2 code from:old\u{202E}er.rs 1 0 a-rather\u{202E}long-name.rs\n";
        let file = "a-rather[U+202E]long-name.rs\nmoved from old[U+202E]er.rs";
        for (number, row, whole) in [
            (2, "file a-rather", file),
            (2, "Code, in step 1", "Code, in step 1: 1 file"),
        ] {
            let mut window = window_of(text, number, vec2(170.0, 200.0));
            let at = window.row(row).rect().center();
            window.harness.hover_at(at);
            window.harness.run_steps(60);
            let drawn = window.drawn();
            assert!(drawn.iter().any(|(text, _)| text == whole), "{drawn:?}");
        }
    }

    /// Or two names in letters that no font of ours has would look alike there (D-95). The row has
    /// lost the first of them.
    #[test]
    fn at_the_pointer_a_letter_that_no_font_has_is_its_number() {
        let text = "package both (root) (root)\nfile 1 code added 1 0 x.rs\n\
            file 2 code from:old/中.rs 1 0 src/中文中文.rs\n";
        let mut window = window_of(text, 2, vec2(260.0, 200.0));
        let place = window.row("file src/").rect();
        let drawn = window.drawn();
        let mut its = drawn.iter().map(|(text, _)| text);
        assert!(its.any(|text| text.starts_with('…') && text.ends_with("[U+6587].rs")));
        window.harness.hover_at(place.center());
        window.harness.run_steps(60);
        let whole = "src/[U+4E2D][U+6587][U+4E2D][U+6587].rs\nmoved from old/[U+4E2D].rs";
        let drawn = window.drawn();
        assert!(drawn.iter().any(|(text, _)| text == whole), "{drawn:?}");
    }

    /// As much as a reader hears of it.
    #[test]
    fn at_the_pointer_a_name_ends_after_10_000_letters() {
        for (letters, end) in [(10_000, ""), (10_001, "…")] {
            let name = "é".repeat(letters);
            let text = format!("package both (root) (root)\nfile 2 code added 1 0 {name}\n");
            let mut window = window_of(&text, 2, vec2(260.0, 200.0));
            let place = window.row("file é").rect();
            window.harness.hover_at(place.center());
            window.harness.run_steps(60);
            let whole = format!("{}{end}\nnew", "é".repeat(10_000));
            assert!(
                window.drawn().iter().any(|(text, _)| *text == whole),
                "{letters}"
            );
        }
    }

    /// `a, b` is two Packages, and one whose name has a comma is one (D-188).
    #[test]
    fn a_comma_in_a_name_that_was_not_touched_stands_as_its_number() {
        let mut its = touched("other a/x x\nother a/y y\npackage both (root) (root)\n");
        its.folders[0].others[0].folder = "core, git".to_owned();
        let mut window = window(EVERY_KIND, 1);
        window.harness.state_mut().list = List::new(Arc::new(its), step(1));
        window.harness.run();
        let drawn = window.drawn();
        let line = drawn.iter().find(|(text, _)| text.contains("core"));
        assert_eq!(line.unwrap().0, "Not touched:core[U+002C] git,y");
    }

    #[test]
    fn no_name_of_what_was_not_touched_is_broken() {
        let names: Vec<_> = (0..40).map(|at| format!("package-{at}")).collect();
        let others: String = names
            .iter()
            .map(|name| format!("other a/{name} {name}\n"))
            .collect();
        let text = format!("{others}package both (root) (root)\nfile 1 code added 1 0 a.rs\n");
        for width in [200.0, 300.0, 580.0] {
            let window = window_of(&text, 1, vec2(width, 1_200.0));
            let node = window.harness.get_by(|node| {
                node.value()
                    .is_some_and(|value| value.starts_with("Not touched"))
            });
            let place = node.rect();
            let mut lines: Vec<_> = window
                .drawn()
                .into_iter()
                .filter(|(_, its)| place.contains(its.center()))
                .collect();
            lines.sort_by(|(_, a), (_, b)| a.min.y.total_cmp(&b.min.y));
            assert_eq!(place.height(), lines.len() as f32 * HIGH);
            assert!(lines.len() > 1);
            let all: Vec<_> = lines.iter().map(|(text, _)| text.as_str()).collect();
            // egui has the blank before a piece as room and not as a letter.
            let all = all.concat().replace("Not touched:", "");
            assert_eq!(all, names.join(","));
            for (line, _) in &lines[..lines.len() - 1] {
                let is_whole = line.ends_with(',') || line == "Not touched:";
                assert!(is_whole, "{line}");
            }
        }
    }

    /// What is only text, at each width: it ends before the edge, and nothing that has room is left
    /// out or put on another line.
    #[test]
    fn text_takes_the_room_there_is() {
        let folder = "edge/packages/for/the/workers";
        let long = "a-name-that-is-longer-than-a-narrow-pane-is-wide";
        let names = [
            "a",
            "counterpoint",
            "more-of-them",
            "one",
            "another",
            long,
            "motif",
            "x",
        ];
        let mut text = names
            .map(|name| format!("other {folder}/{name} {name}\n"))
            .concat();
        text += "package both (root) (root)\n";
        let mut window = window_of(&text, 1, vec2(900.0, 700.0));
        let wide = |font: egui::FontId, c: char| {
            let context = &window.harness.ctx;
            context.fonts_mut(|fonts| fonts.glyph_width(&font, c))
        };
        let words = look::text(12.5);
        let (blank, comma) = (wide(words.clone(), ' '), wide(words, ','));
        let one = wide(look::code(12.0), 'a');
        let length = |name: &str| name.chars().count() as f32 * one;
        for width in 170_u16..=620 {
            let width = f32::from(width);
            window.harness.set_size(vec2(width, 700.0));
            window.harness.run();
            let mut drawn = window.drawn();
            drawn.sort_by(|(_, a), (_, b)| a.min.y.total_cmp(&b.min.y));
            let (heading, place) = &drawn[0];
            assert!((place.min.x - 12.0).abs() < 0.6, "{width}: {heading}");
            let room = width - 24.0;
            if length(folder) < room - 1.0 {
                assert_eq!(heading, folder);
            } else if length(folder) > room + 1.0 {
                let is_near = place.width() <= room + 1.0 && place.width() > room - one - 1.0;
                assert!(is_near, "{width}: {heading} {place}");
            }

            // The line of names, one step in and beside where the pictures are. egui gives a line up
            // to a point more than its letters have, and 4 are kept free for that.
            let edge = width - 12.0;
            let end = drawn.iter().position(|(text, _)| text == "(root)").unwrap();
            let mut left = names.iter().peekable();
            for (at, (line, place)) in drawn[1..end].iter().enumerate() {
                assert!((place.min.x - 56.0).abs() < 0.6, "{width}: {line}");
                let line = line.strip_prefix("Not touched:").unwrap_or(line);
                let its: Vec<_> = line.split(',').filter(|name| !name.is_empty()).collect();
                for name in &its {
                    let expected = left.next().unwrap();
                    let is_cut = its.len() == 1 && name.starts_with('…');
                    assert!(is_cut || name == expected, "{width}: {drawn:?}");
                    if is_cut {
                        assert!(expected.ends_with(name.trim_start_matches('…')));
                        let is_near = place.max.x > edge - one - 1.5;
                        assert!(is_near, "{width}: {line} {place}");
                    }
                }
                let is_whole = !line.starts_with('…');
                let most = if its.len() > 1 {
                    edge - 3.0
                } else {
                    edge + 1.0
                };
                assert!(place.max.x <= most, "{width}: {line} {place}");
                if let Some(next) = left.peek().copied() {
                    assert!(
                        line.ends_with(',') || (at == 0 && its.is_empty()),
                        "{width}: {line}"
                    );
                    let is_last = left.len() == 1;
                    let after = if is_last { 0.0 } else { comma };
                    // The first of a line is counted with a blank before it, too.
                    let with_next = place.max.x + 2.0 * blank + length(next) + after;
                    assert!(
                        !is_whole || with_next > edge - 4.0 - 1.5,
                        "{width}: {drawn:?}"
                    );
                } else {
                    assert!(!line.ends_with(','), "{width}: {line}");
                }
            }
            assert!(left.next().is_none(), "{width}: {drawn:?}");
        }
    }

    #[test]
    fn what_counts_functions_ends_before_the_edge() {
        let mut text = "package both a/a a\nfile 1 code added 501 0 a/a/a.rs\n".to_owned();
        for at in 0..501 {
            text += &format!("function Added 1 0 f{at}\n");
        }
        text += "package both (root) (root)\n";
        let mut window = window_of(&text, 1, vec2(400.0, 700.0));
        window.focuses();
        window.presses(Key::ArrowDown);
        for _ in 0..20 {
            window.presses(Key::PageDown);
        }
        let whole = window.place_of("1 more function").width();
        for width in 170_u16..=300 {
            let width = f32::from(width);
            window.harness.set_size(vec2(width, 700.0));
            window.harness.run();
            let drawn = window.drawn();
            let (text, place) = drawn
                .iter()
                .find(|(text, _)| text.starts_with("1 more"))
                .unwrap_or_else(|| panic!("{width}: {drawn:?}"));
            // Three steps in, beside where the pictures are.
            assert!((place.min.x - 88.0).abs() < 0.6, "{width}: {place}");
            let room = width - 12.0 - 88.0;
            assert!(
                place.width() <= room.min(whole) + 1.0,
                "{width}: {text} {place}"
            );
            let is_near = place.width() > room - 12.0;
            assert!(
                is_near || place.width() > whole - 1.0,
                "{width}: {text} {place}"
            );
        }
    }

    /// To its right a click is on the File, which asks for its lines.
    #[test]
    fn the_arrow_ends_a_little_beside_itself() {
        let of_root = "package both (root) (root)\nfile 2 code added 1 0 src/a.rs\n\
            function Added 1 0 first\n";
        for (text, depth, id) in [(of_root, 1.0, "src/a.rs"), (EVERY_KIND, 2.0, A)] {
            let mut window = window(text, 2);
            let row = window.row("file src/a.rs").rect();
            // The edge, a step for each it stands in, the arrow, and as much as a hand is off.
            let end = 12.0 + 16.0 * depth + 8.0 + 4.0;
            let right = window.clicks_at(pos2(end + 0.5, row.center().y));
            assert_eq!(right, opened(file(id)));
            assert_eq!(window.is_open("file src/a.rs"), Some(true));
            assert_eq!(window.clicks_at(pos2(end - 0.5, row.center().y)), []);
            assert_eq!(window.is_open("file src/a.rs"), Some(false));
        }
    }

    #[test]
    fn every_kind_of_row_matches_the_stored_image() {
        let (mut window, is_the_gates_driver) =
            window_with_a_picture(EVERY_KIND, 4, vec2(580.0, 420.0));
        for row in ["package (root)", "Code, in step 2"] {
            window.clicks(row);
        }
        window.clicks_the_arrow("file src/b.rs", 3);
        window.clicks("function told");
        window.marks(Some(&led_to(function(TEST, "tries"), TEST)));
        window.harness.input_mut().events.push(Event::PointerGone);
        window.harness.run();
        let drawn = window.picture();
        assert_matches_stored(&drawn, is_the_gates_driver, "list");
    }

    /// With a button in a row, a folder and names that are cut, and the line that counts Functions.
    #[test]
    fn a_narrow_pane_at_its_end_matches_the_stored_image() {
        let mut text = "package both edge/packages/for/the/workers/a a\n\
            file 1 code modified 1 0 edge/packages/for/the/workers/a/a.rs\n"
            .to_owned();
        for at in 0..501 {
            text += &format!("function Body 1 0 f{at}\n");
        }
        text += "file 2 tests added 1 0 edge/packages/for/the/workers/a/tests/it_goes_there.rs\n\
            package both edge/packages/for/the/workers-of-others/b counterpoint\n\
            file 3 code from:b/old.rs 1 0 edge/packages/for/the/workers-of-others/b/new.rs\n\
            other edge/packages/for/the/workers-of-others/one one\n\
            other edge/packages/for/the/workers-of-others/another-of-them another-of-them\n\
            other edge/packages/for/the/workers-of-others/two two\n\
            package both (root) (root)\n";
        let (mut window, is_the_gates_driver) = window_with_a_picture(&text, 1, vec2(260.0, 300.0));
        window.focuses();
        window.presses(Key::ArrowDown);
        for _ in 0..80 {
            window.presses(Key::PageDown);
        }
        for row in ["Tests, in step 2", "file tests/it"] {
            window.clicks(row);
        }
        for row in ["package b", "Code, in step 3"] {
            window.clicks(row);
        }
        window.clicks("file tests/it");
        window.harness.input_mut().events.push(Event::PointerGone);
        window.harness.run();
        let drawn = window.picture();
        assert_matches_stored(&drawn, is_the_gates_driver, "narrow");
    }
}

/// Compares every pixel with the stored image, like the tests of the panes do. What was drawn is
/// left in the folder for that, since the gate can't write into the checkout.
fn assert_matches_stored(drawn: &RgbaImage, is_the_gates_driver: bool, name: &str) {
    let left = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("touched-{name}.png"));
    drawn.save(&left).unwrap();
    if !is_the_gates_driver {
        assert!(
            std::env::var_os("ORRERY_IN_GATE").is_none(),
            "the gate has another driver, so {name} can't be compared"
        );
        println!("{name}: not compared, since this is not the gate's driver");
        return;
    }
    let stored: PathBuf = Path::new("tests/snapshots/touched").join(format!("{name}.png"));
    let stored = image::open(&stored)
        .expect("there is a stored image")
        .to_rgba8();
    assert_eq!(drawn.dimensions(), stored.dimensions(), "{name}");
    let pairs = drawn.pixels().zip(stored.pixels());
    let off = pairs.filter(|(a, b)| a != b).count();
    assert_eq!(off, 0, "{name}: pixels differ. Drawn: {}", left.display());
}
