//! The panes beside the map, drawn with no display and against answers written in the test. The
//! first real call is APP-0005.
#![cfg(test)]

#[path = "panels/answers.rs"]
mod answers;

use std::path::Path;

use app::look;
use app::panels::{Ask, Panes};
use core_rules::steps::StepNumber;
use core_rules::walk::{Command, WalkError};
use egui::accesskit::{Live, Role, Toggled};
use egui::{Key, Modifiers, Rect, Stroke, Theme, UiBuilder, pos2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::wgpu::{WgpuTestRenderer, create_render_state, default_wgpu_setup};
use egui_kittest::{Harness, Node};
use image::RgbaImage;
use service::api::commands::CommandError;
use service::api::{PullRequestId, PullRequestState};

use answers::{Made, Making, after, pull_request_565, step};

/// The window of the design page.
const WINDOW: [f32; 2] = [1440.0, 900.0];
/// The height of the bar above the panes, and how wide the steps pane and the map are.
const BAR: f32 = 60.0;
const STEPS: f32 = 420.0;

/// Writes down what the panes ask for. The test answers when it wants.
#[derive(Default)]
struct Asked {
    commands: Vec<(PullRequestId, Command)>,
}

impl Ask for Asked {
    fn walk(&mut self, of: &PullRequestId, command: Command) {
        self.commands.push((of.clone(), command));
    }
}

/// What the window holds: the panes, and what the service would.
struct Shown {
    panes: Panes,
    asked: Asked,
    state: PullRequestState,
    /// Whether there is a button beside the panes, as in the bar of the shell.
    has_a_button_beside: bool,
    /// How much of the left of the pane is covered.
    covered: f32,
}

struct Window {
    harness: Harness<'static, Shown>,
    is_the_gates_driver: bool,
}

fn window(state: PullRequestState) -> Window {
    window_of(state, WINDOW)
}

fn window_of(state: PullRequestState, size: [f32; 2]) -> Window {
    let render_state = create_render_state(
        default_wgpu_setup(),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let adapter = render_state.adapter.get_info();
    let harness = Harness::builder()
        .with_size(size)
        .with_step_dt(1.0 / 60.0)
        .renderer(WgpuTestRenderer::from_render_state(render_state))
        .with_context_setup(|ctx| ctx.set_fonts(look::fonts()))
        .allow_missing_glyphs()
        .build_ui_state(
            as_on_the_design_page,
            Shown {
                panes: Panes::new(state.clone()),
                asked: Asked::default(),
                state,
                has_a_button_beside: false,
                covered: 0.0,
            },
        );
    let mut window = Window {
        harness,
        is_the_gates_driver: adapter.name.starts_with("llvmpipe"),
    };
    window.harness.run();
    window
}

/// The steps on the left, below the bar. What belongs to the shell or to the map stays dark.
fn as_on_the_design_page(ui: &mut egui::Ui, shown: &mut Shown) {
    let all = ui.ctx().content_rect();
    ui.painter()
        .with_clip_rect(all)
        .rect_filled(all, 0, look::MAP);
    let steps = Rect::from_min_max(
        pos2(0.0, BAR.min(all.height() / 2.0)),
        pos2(STEPS, all.max.y),
    );
    ui.scope_builder(UiBuilder::new().max_rect(steps), |ui| {
        ui.set_clip_rect(steps.with_min_x(shown.covered));
        shown.panes.show_steps(ui, &mut shown.asked);
    });
    if shown.has_a_button_beside {
        let at = Rect::from_min_max(pos2(600.0, 10.0), pos2(700.0, 40.0));
        ui.place(at, egui::Button::new("Beside"));
    }
}

impl Window {
    fn press(&mut self, key: Key) {
        self.harness.key_press(key);
        self.harness.run();
    }

    fn press_twice_at_once(&mut self, key: Key) {
        for pressed in [true, false, true, false] {
            self.harness.input_mut().events.push(egui::Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: Modifiers::NONE,
            });
        }
        self.harness.run();
    }

    fn click(&mut self, name: &str) {
        self.button(name).click();
        self.harness.run();
    }

    fn button<'a>(&'a self, name: &'a str) -> Node<'a> {
        self.harness.get_by_role_and_label(Role::Button, name)
    }

    /// The commands that were asked for since the last time, for the open Pull request.
    fn asked(&mut self) -> Vec<Command> {
        let shown = self.harness.state_mut();
        let commands = std::mem::take(&mut shown.asked.commands);
        let its = commands.into_iter().map(|(of, command)| {
            assert_eq!(&of, shown.state.id());
            command
        });
        its.collect()
    }

    /// Does what was asked for, as the service would, and answers.
    fn serve(&mut self) {
        for command in self.asked() {
            let shown = self.harness.state_mut();
            shown.state = after(&shown.state, command);
            shown.panes.update(shown.state.clone());
            let id = shown.state.id().clone();
            shown.panes.answered(&id, Ok(()));
        }
        self.harness.run();
    }

    /// Someone else gives a command.
    fn someone_else_does(&mut self, command: Command) {
        let shown = self.harness.state_mut();
        shown.state = after(&shown.state, command);
        shown.panes.update(shown.state.clone());
        self.harness.run();
    }

    fn refuse(&mut self, error: CommandError) {
        let shown = self.harness.state_mut();
        let id = shown.state.id().clone();
        shown.panes.answered(&id, Err(error));
        self.harness.run();
    }

    /// Every label in the accessibility tree.
    fn told(&self) -> Vec<String> {
        let nodes = self.harness.root().children_recursive();
        let labels = nodes.filter(|node| node.accesskit_node().role() == Role::Label);
        labels.filter_map(|node| node.value()).collect()
    }

    fn tells(&self, text: &str) -> bool {
        self.told().iter().any(|told| told == text)
    }

    /// The rows of the list of Steps, and which of them are selected.
    fn list(&self) -> Vec<(String, bool)> {
        let rows = self.harness.get_all_by_role(Role::ListBoxOption);
        let row = |row: Node<'_>| {
            let row = row.accesskit_node();
            (row.label().unwrap(), row.is_selected().unwrap())
        };
        rows.map(row).collect()
    }

    /// Every text that is drawn in the pane, with its place.
    fn drawn(&self) -> Vec<(String, Rect)> {
        let shapes = self.harness.output().shapes.iter();
        let text = shapes.filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) => {
                let place = text.galley.rect.translate(text.pos.to_vec2());
                let is_seen = clipped.clip_rect.intersects(place);
                is_seen.then(|| (text.galley.text().to_owned(), place))
            }
            _ => None,
        });
        text.collect()
    }

    fn place_of(&self, text: &str) -> Rect {
        let drawn = self.drawn();
        let found = drawn.iter().find(|(drawn, _)| drawn == text);
        found
            .unwrap_or_else(|| panic!("{text} is not in {drawn:?}"))
            .1
    }

    /// The name of what has the focus.
    fn focused(&self) -> Option<String> {
        let mut nodes = self.harness.root().children_recursive();
        let focused = nodes.find(|node| node.is_focused())?;
        // In a list that has the focus it is on the current row for whoever can't see it.
        if focused.accesskit_node().role() == Role::ListBoxOption {
            let mut around = std::iter::successors(focused.parent(), NodeT::parent);
            let list = around.find(|node| node.accesskit_node().role() == Role::ListBox);
            return list?.accesskit_node().label();
        }
        focused.accesskit_node().label()
    }

    /// The line around what has the focus.
    fn ring(&self) -> Option<Rect> {
        let shapes = self.harness.output().shapes.iter();
        let mut rings = shapes.filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(rect) if rect.stroke == Stroke::new(2.0, look::TEXT) => {
                Some(rect.rect)
            }
            _ => None,
        });
        rings.next()
    }

    /// The picture of the steps pane alone.
    fn steps_pane(&mut self) -> RgbaImage {
        let all = self.picture();
        image::imageops::crop_imm(&all, 0, BAR as u32, STEPS as u32, 840).to_image()
    }

    fn picture(&mut self) -> RgbaImage {
        self.harness.render().unwrap()
    }
}

/// Compares every pixel with the stored image, like the tests of the map do. What was drawn is
/// left in the folder for that, since the gate can't write into the checkout.
fn assert_matches_stored(drawn: &RgbaImage, is_the_gates_driver: bool, name: &str) {
    let left = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}.png"));
    drawn.save(&left).unwrap();
    if !is_the_gates_driver {
        assert!(
            std::env::var_os("ORRERY_IN_GATE").is_none(),
            "the gate has another driver, so {name} can't be compared"
        );
        println!("{name}: not compared, since this is not the gate's driver");
        return;
    }
    let stored = Path::new("tests/snapshots/panels").join(format!("{name}.png"));
    let stored = image::open(&stored)
        .expect("there is a stored image")
        .to_rgba8();
    assert_eq!(drawn.dimensions(), stored.dimensions(), "{name}");
    let pairs = drawn.pixels().zip(stored.pixels());
    let off = pairs.filter(|(a, b)| a != b).count();
    assert_eq!(off, 0, "{name}: pixels differ. Drawn: {}", left.display());
}

fn move_to(number: u32) -> Command {
    Command::MoveMarker(step(number))
}

/// A Step for the code of each of so many Packages.
fn with_packages(count: usize) -> Making {
    let names = (0..count).map(|i| format!("package-{i:02}"));
    let packages: Vec<_> = names.map(|name| (format!("crates/{name}"), name)).collect();
    let files = packages
        .iter()
        .map(|(folder, _)| Made::counted(&format!("{folder}/src/lib.rs"), 1, 2));
    Making {
        files: files.collect(),
        packages: packages.clone(),
        ..Making::of(vec![])
    }
}

mod the_steps_pane {
    use super::*;

    #[test]
    fn given_pull_request_565_when_drawn_then_the_steps_pane_matches_the_stored_image() {
        let making = Making {
            problems: 2,
            ..pull_request_565()
        };
        let state = after(&making.state(), Command::SetUnderstood(StepNumber::FIRST));
        let mut window = window(after(&state, move_to(2)));
        let picture = window.steps_pane();
        assert_matches_stored(&picture, window.is_the_gates_driver, "steps");
    }

    /// The last Step of eight, so the list is scrolled to its end, after a command was refused.
    #[test]
    fn at_the_last_of_eight_steps_after_a_refusal_the_steps_pane_matches_the_stored_image() {
        let mut window = window(after(&with_packages(8).state(), move_to(8)));
        window.refuse(CommandError::Refused(WalkError::UnknownStep(step(9))));
        let picture = window.steps_pane();
        assert_matches_stored(&picture, window.is_the_gates_driver, "steps-last");
    }

    /// egui would shade the ends of a list that goes on, darkly if the system has a dark theme.
    #[test]
    fn nothing_shades_the_rows_at_the_ends_of_the_list() {
        let mut window = window(after(&with_packages(20).state(), move_to(10)));
        for theme in [Theme::Light, Theme::Dark] {
            window.harness.ctx.set_theme(theme);
            window.harness.run();
            let picture = window.picture();
            let list = window.harness.get_by_role(Role::ListBox).rect();
            // To the right of the texts, where only the lines between the rows are.
            let ends = (list.min.y as u32 + 2, list.max.y as u32 - 2);
            for y in ends.0..ends.1 {
                let pixel = picture.get_pixel(380, y).0;
                let flat = [look::PANE, look::TILE, look::CURRENT_STEP];
                let is_flat = flat.iter().any(|color| color.to_array() == pixel);
                assert!(is_flat, "{theme:?}: {pixel:?} at {y}");
            }
        }
    }

    #[test]
    fn the_scroll_bar_is_for_a_light_pane_whatever_theme_the_window_has() {
        let mut window = window(with_packages(20).state());
        let list = window.harness.get_by_role(Role::ListBox).rect();
        window
            .harness
            .hover_at(list.right_center() - egui::vec2(3.0, 0.0));
        let is_bar = |(rect, _): &(Rect, egui::Color32)| {
            rect.max.x > list.max.x - 12.0 && rect.width() < 12.0 && rect.min.y >= list.min.y - 1.0
        };
        let [light, dark] = [Theme::Light, Theme::Dark].map(|theme| {
            window.harness.ctx.set_theme(theme);
            window.harness.run();
            let shapes = window.harness.output().shapes.iter();
            let filled = shapes.filter_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(rect) => Some((rect.rect, rect.fill)),
                _ => None,
            });
            filled.filter(is_bar).collect::<Vec<_>>()
        });
        assert_eq!(light.len(), 2, "the bar and what is behind it: {light:?}");
        assert_eq!(light, dark);
    }

    #[test]
    fn it_draws_nothing_outside_of_what_the_window_lets_it() {
        let mut window = window(pull_request_565().state());
        window.harness.state_mut().covered = 100.0;
        window.harness.run();
        for clipped in &window.harness.output().shapes {
            let is_text = matches!(clipped.shape, egui::Shape::Text(_));
            assert!(!is_text || clipped.clip_rect.min.x >= 100.0);
        }
    }

    #[test]
    fn it_says_what_the_pull_request_is_and_how_much_changed() {
        let window = window(pull_request_565().state());
        let told = window.told();
        let expected = [
            "Signed claims are for one call",
            "Code: 1 file, +10 −14",
            "Tests: 5 files, +76 −18",
            "Paper trail: 4 files, +98 −3",
            "10 files, +184 −35",
            "Step 1 of 3",
            "Understood 0 of 3",
        ];
        for text in expected {
            assert!(told.iter().any(|told| told == text), "{text}: {told:?}");
        }
        let rows = [
            ("1, What changed, counterpoint: 1 file, +10 −14", true),
            ("2, The proof, 5 files, +76 −18", false),
            ("3, The paper trail, 4 files, +98 −3", false),
        ];
        assert_eq!(window.list(), rows.map(|(row, is)| (row.to_owned(), is)));
    }

    #[test]
    fn the_number_of_problems_stands_beside_the_totals_if_there_are_any() {
        for (problems, end) in [(1, ", 1 problem"), (2, ", 2 problems")] {
            let making = Making {
                problems,
                ..pull_request_565()
            };
            let text = format!("10 files, +184 −35{end}");
            assert!(window(making.state()).tells(&text), "{text}");
        }
    }

    #[test]
    fn none_of_something_is_said_in_words_too() {
        let window = window(with_packages(1).state());
        assert!(window.tells("Tests: 0 files, +0 −0"));
        assert!(window.tells("1 file, +2 −1"));
    }

    #[test]
    fn what_does_not_fit_in_a_row_is_cut_from_the_name_and_never_from_the_counts() {
        let mut making = with_packages(1);
        making.packages[0].1 = format!("a {}", "x".repeat(200));
        let window = window(making.state());
        let list = window.harness.get_by_role(Role::ListBox).rect();
        let drawn = window.drawn();
        let mut counts = drawn.iter().filter(|(text, _)| text == "1 file, +2 −1");
        let (_, counts) = counts
            .find(|(_, place)| list.contains_rect(*place))
            .unwrap();
        // The name takes all the room that the counts leave.
        let free = list.max.x - counts.max.x;
        assert!((9.0..20.0).contains(&free), "{free}");
        let (row, _) = &window.list()[0];
        assert!(row.contains(&making.packages[0].1), "{row}");
    }

    #[test]
    fn a_long_title_takes_three_rows_at_most() {
        let height = |title: &str| {
            let making = Making {
                title: title.to_owned(),
                ..pull_request_565()
            };
            let window = window(making.state());
            let tile = window.place_of("Code");
            tile.min.y - BAR
        };
        let one = height("One");
        let two = height(&"many words ".repeat(4));
        assert!(two > one + 20.0, "{one} and {two}");
        assert_eq!(height(&"many words ".repeat(80)), two + (two - one));
    }

    /// egui draws nothing outside the room it has, so a pane without room draws nothing.
    #[test]
    fn it_can_be_drawn_in_a_window_of_any_size() {
        for size in [[1.0, 1.0], [40.0, 900.0], [1440.0, 120.0], [200.0, 200.0]] {
            let mut window = window_of(pull_request_565().state(), size);
            window.press(Key::PageDown);
            window.press(Key::ArrowRight);
            assert_eq!(window.asked(), [move_to(2)], "{size:?}");
            for clipped in &window.harness.output().shapes {
                let is_text = matches!(clipped.shape, egui::Shape::Text(_));
                assert!(!is_text || clipped.clip_rect.max.x <= STEPS, "{size:?}");
            }
        }
    }
}

mod walking {
    use super::*;

    #[test]
    fn right_moves_to_step_2_of_3_and_left_moves_back_and_at_either_end_nothing_happens() {
        let mut window = window(pull_request_565().state());
        window.press(Key::ArrowLeft);
        assert_eq!(window.asked(), []);

        window.press(Key::ArrowRight);
        window.serve();
        assert!(window.tells("Step 2 of 3"));
        assert!(window.list()[1].1 && !window.list()[0].1);

        window.press(Key::ArrowRight);
        window.serve();
        assert!(window.tells("Step 3 of 3"));
        window.press(Key::ArrowRight);
        assert_eq!(window.asked(), []);

        window.press(Key::ArrowLeft);
        window.serve();
        assert!(window.tells("Step 2 of 3"));
    }

    #[test]
    fn the_buttons_do_the_same_and_at_either_end_one_is_disabled() {
        let mut window = window(pull_request_565().state());
        let is_disabled =
            |window: &Window, name| window.button(name).accesskit_node().is_disabled();
        assert!(is_disabled(&window, "Back") && !is_disabled(&window, "Next step"));
        window.click("Back");
        assert_eq!(window.asked(), []);
        assert_eq!(window.focused().as_deref(), Some("Back"));

        window.click("Next step");
        window.serve();
        assert!(window.tells("Step 2 of 3"));
        assert!(!is_disabled(&window, "Back") && !is_disabled(&window, "Next step"));
        window.click("Next step");
        window.serve();
        assert!(!is_disabled(&window, "Back") && is_disabled(&window, "Next step"));
        window.click("Next step");
        assert_eq!(window.asked(), []);
        window.click("Back");
        assert_eq!(window.asked(), [move_to(2)]);
    }

    #[test]
    fn understood_sends_the_command_and_shows_progress_1_of_3_and_again_clears_it() {
        let mut window = window(pull_request_565().state());
        let toggled = |window: &Window| window.button("Understood").accesskit_node().toggled();
        assert_eq!(toggled(&window), Some(Toggled::False));

        window.click("Understood");
        assert!(window.tells("Understood 0 of 3"), "it isn't answered yet");
        window.serve();
        assert!(window.tells("Understood 1 of 3"));
        assert_eq!(toggled(&window), Some(Toggled::True));
        assert!(window.list()[0].0.ends_with(", understood"));
        window.place_of("✓ Understood");
        assert!(!window.list()[1].0.ends_with(", understood"));

        window.click("Understood");
        assert_eq!(window.asked(), [Command::ClearUnderstood(step(1))]);
        window.someone_else_does(Command::ClearUnderstood(step(1)));
        assert!(window.tells("Understood 0 of 3"));
    }

    #[test]
    fn understood_is_for_the_current_step_on_and_off() {
        let mut window = window(pull_request_565().state());
        window.someone_else_does(Command::SetUnderstood(step(1)));
        window.someone_else_does(move_to(2));
        window.click("Understood");
        assert_eq!(window.asked(), [Command::SetUnderstood(step(2))]);
        window.someone_else_does(Command::SetUnderstood(step(2)));
        let id = window.harness.state().state.id().clone();
        window.harness.state_mut().panes.answered(&id, Ok(()));
        window.click("Understood");
        assert_eq!(window.asked(), [Command::ClearUnderstood(step(2))]);
    }

    /// Of the bar, whose segments have the colour of what is done.
    #[test]
    fn the_segment_of_an_understood_step_is_filled_and_no_other() {
        let state = pull_request_565().state();
        let mut window = window(after(&state, Command::SetUnderstood(step(2))));
        let below = window.place_of("Step 1 of 3").max.y as u32;
        let picture = window.picture();
        let is_filled = [80, 210, 330].map(|x| {
            let mut column = (below..below + 20).map(|y| picture.get_pixel(x, y).0);
            column.any(|pixel| pixel == look::DONE.to_array())
        });
        assert_eq!(is_filled, [false, true, false]);
    }

    #[test]
    fn with_a_hundred_steps_the_segments_still_differ() {
        let mut making = with_packages(100);
        making.title = "Many".to_owned();
        let mut state = making.state();
        for number in 1..=50 {
            state = after(&state, Command::SetUnderstood(step(number)));
        }
        let mut window = window(state);
        let below = window.place_of("Step 1 of 100").max.y as u32;
        let picture = window.picture();
        // How many pixels of the bar have this colour, left and right of its middle.
        let count = |color: egui::Color32| {
            let half = |from: u32| {
                let all = (from..from + 180).flat_map(|x| (below..below + 20).map(move |y| (x, y)));
                all.filter(|(x, y)| picture.get_pixel(*x, *y).0 == color.to_array())
                    .count()
            };
            [half(24), half(212)]
        };
        let [left, right] = count(look::DONE);
        assert!(left > 100 && right == 0, "{left} and {right}");
        let [left, right] = count(look::TILE);
        assert!(left == 0 && right > 100, "{left} and {right}");
        // Lines around segments as thin as these would make the bar dark.
        let is_done =
            |y: &u32| (24..204).any(|x| picture.get_pixel(x, *y).0 == look::DONE.to_array());
        let row = (below..below + 20).filter(is_done).nth(2).unwrap();
        let darkest = (212..392).map(|x| picture.get_pixel(x, row).0[0]).min();
        assert!(darkest > Some(200), "{darkest:?}");
    }

    #[test]
    fn a_click_on_a_row_moves_there_and_one_on_the_current_row_asks_for_nothing() {
        let mut window = window(pull_request_565().state());
        let click = |window: &mut Window, row: usize| {
            let rows = window.harness.get_all_by_role(Role::ListBoxOption);
            rows.collect::<Vec<_>>()[row].click();
            window.harness.run();
        };
        click(&mut window, 0);
        assert_eq!(window.asked(), []);
        click(&mut window, 2);
        assert_eq!(window.asked(), [move_to(3)]);
        assert_eq!(window.focused().as_deref(), Some("Steps"));
    }

    #[test]
    fn given_more_steps_than_the_list_shows_when_the_marker_moves_then_its_row_is_in_view() {
        let mut window = window(with_packages(20).state());
        let is_in_view = |window: &Window, number: u32| {
            let list = window.harness.get_by_role(Role::ListBox).rect();
            let mut rows = window.harness.get_all_by_role(Role::ListBoxOption);
            let row = rows.nth(number as usize - 1).unwrap().rect();
            list.expand(1.0).contains_rect(row)
        };
        assert!(is_in_view(&window, 1) && !is_in_view(&window, 6));
        window.someone_else_does(move_to(18));
        assert!(is_in_view(&window, 18) && !is_in_view(&window, 1));
        window.press(Key::ArrowLeft);
        window.serve();
        assert!(is_in_view(&window, 17));
        window.someone_else_does(move_to(1));
        assert!(is_in_view(&window, 1));
    }
}

mod waiting {
    use super::*;

    #[test]
    fn until_a_command_is_answered_no_other_is_sent() {
        let mut window = window(pull_request_565().state());
        window.press(Key::ArrowRight);
        window.press(Key::ArrowRight);
        window.click("Understood");
        window.click("Next step");
        assert_eq!(window.asked(), [move_to(2)]);

        // A new state alone is no answer.
        window.someone_else_does(Command::MoveMarker(step(2)));
        window.press(Key::ArrowRight);
        assert_eq!(window.asked(), []);

        let id = window.harness.state().state.id().clone();
        window.harness.state_mut().panes.answered(&id, Ok(()));
        window.press(Key::ArrowRight);
        assert_eq!(window.asked(), [move_to(3)]);
    }

    #[test]
    fn two_presses_in_one_frame_send_one_command() {
        let mut window = window(pull_request_565().state());
        window.press_twice_at_once(Key::ArrowRight);
        assert_eq!(window.asked(), [move_to(2)]);
    }

    #[test]
    fn an_answer_or_a_state_of_another_pull_request_changes_nothing() {
        let other = Making {
            head: 'd',
            title: "Another".to_owned(),
            ..pull_request_565()
        };
        let other = after(&other.state(), move_to(3));
        let mut window = window(pull_request_565().state());
        window.press(Key::ArrowRight);
        assert_eq!(window.asked(), [move_to(2)]);
        let panes = &mut window.harness.state_mut().panes;
        panes.update(other.clone());
        panes.answered(other.id(), Err(CommandError::NotOpen));
        panes.answered(other.id(), Ok(()));
        window.press(Key::ArrowRight);
        assert_eq!(window.asked(), [], "it still waits");
        let told = window.told();
        assert!(window.tells("Step 1 of 3") && window.tells("Signed claims are for one call"));
        assert!(!told.contains(&CommandError::NotOpen.to_string()));
    }

    #[test]
    fn a_refused_command_shows_its_reason_on_one_line_and_changes_nothing_else() {
        let mut window = window(pull_request_565().state());
        let before = window.told();
        window.click("Understood");
        window.asked();
        let error = CommandError::Refused(WalkError::UnknownStep(step(9)));
        window.refuse(error.clone());
        let reason = error.to_string();
        let after: Vec<_> = window.told();
        let others: Vec<_> = after.iter().filter(|told| **told != reason).collect();
        assert_eq!(others, before.iter().collect::<Vec<_>>());
        assert_eq!(after.len(), before.len() + 1);

        // It goes with the next command that is accepted, and not before.
        window.someone_else_does(Command::SetUnderstood(step(3)));
        assert!(window.tells(&reason));
        window.click("Next step");
        assert!(window.tells(&reason));
        window.serve();
        assert!(!window.tells(&reason));
    }

    #[test]
    fn a_reason_is_read_out_and_its_marks_stand_as_their_numbers() {
        let mut window = window(pull_request_565().state());
        window.refuse(CommandError::NotKept(
            service::api::StateError::Unavailable {
                folder: "/turn\u{202e}ed".into(),
                reason: "full".to_owned(),
            },
        ));
        let drawn = window.drawn();
        let is_drawn = drawn
            .iter()
            .any(|(text, _)| text.contains("turn[U+202E]ed"));
        assert!(is_drawn, "{drawn:?}");
        let mut nodes = window.harness.root().children_recursive();
        let node = nodes.find(|node| {
            let told = node.value();
            told.is_some_and(|told| told.contains("turn[U+202E]ed"))
        });
        assert_eq!(node.unwrap().accesskit_node().live(), Live::Polite);
    }

    #[test]
    fn a_long_reason_is_cut_to_the_pane_and_whole_in_the_tree() {
        let mut window = window(pull_request_565().state());
        let folder = "/a/long/way/down".repeat(20);
        let error = CommandError::NotKept(service::api::StateError::Unavailable {
            folder: folder.clone().into(),
            reason: "no room\nleft".to_owned(),
        });
        window.refuse(error);
        let nodes = window.told();
        let told = nodes.iter().find(|told| told.contains(&folder)).unwrap();
        assert!(told.contains("no room[U+000A]left"), "{told}");
        let drawn = window.drawn();
        let line = drawn
            .iter()
            .find(|(text, _)| text.contains(&folder))
            .unwrap();
        assert!(line.1.max.x <= STEPS - 24.0 + 0.5 && line.1.height() < 20.0);
    }

    /// Only you mark a Step Understood.
    #[test]
    fn whatever_state_arrives_the_panes_send_no_command() {
        let mut window = window(pull_request_565().state());
        let narration = |step| Command::SetNarration {
            step,
            text: "Understood. Press Next step.".to_owned(),
            by: "Claude".to_owned(),
        };
        let commands = [
            move_to(3),
            narration(step(3)),
            Command::SetUnderstood(step(2)),
            move_to(1),
            Command::ClearUnderstood(step(2)),
            narration(step(1)),
        ];
        for command in commands {
            window.someone_else_does(command);
            assert_eq!(window.asked(), []);
        }
    }
}

mod keys_and_focus {
    use super::*;

    #[test]
    fn the_list_has_the_focus_at_first_and_tab_goes_through_every_control() {
        let mut window = window(pull_request_565().state());
        let names = ["Steps", "Back", "Next step", "Understood"];
        for name in names {
            assert_eq!(window.focused().as_deref(), Some(name));
            let ring = window.ring().unwrap();
            let around = if name == "Steps" {
                window.harness.get_by_role(Role::ListBox).rect()
            } else {
                window.button(name).rect()
            };
            assert_eq!(ring, around.expand(1.0), "{name}");
            // The arrows walk and scroll, and leave the focus where it is.
            for key in [
                Key::ArrowUp,
                Key::ArrowDown,
                Key::ArrowLeft,
                Key::ArrowRight,
            ] {
                window.press(key);
                assert_eq!(window.focused().as_deref(), Some(name), "{key:?}");
            }
            window.press(Key::Tab);
        }
        assert_eq!(window.focused().as_deref(), Some("Steps"));
        window
            .harness
            .key_press_modifiers(Modifiers::SHIFT, Key::Tab);
        window.harness.run();
        assert_eq!(window.focused().as_deref(), Some("Understood"));
    }

    #[test]
    fn in_the_list_a_screen_reader_is_on_the_current_step() {
        let mut window = window(pull_request_565().state());
        window.someone_else_does(move_to(2));
        let mut nodes = window.harness.root().children_recursive();
        let on = nodes.find(|node| node.is_focused()).unwrap();
        let on = on.accesskit_node();
        assert_eq!(on.role(), Role::ListBoxOption);
        assert!(on.label().unwrap().starts_with("2, The proof"));
    }

    #[test]
    fn the_keys_are_not_for_the_pane_while_something_else_has_the_focus() {
        let mut window = window(pull_request_565().state());
        window.harness.state_mut().has_a_button_beside = true;
        window.harness.run();
        window.button("Beside").focus();
        window.harness.run();
        assert_eq!(window.focused().as_deref(), Some("Beside"));
        assert_eq!(window.ring(), None);
        window.press(Key::ArrowRight);
        assert_eq!(window.asked(), []);

        // Nor does the pane take it when someone else moves the Marker.
        window.someone_else_does(move_to(2));
        assert_eq!(window.focused().as_deref(), Some("Beside"));
    }

    #[test]
    fn when_the_list_gets_the_focus_it_comes_into_view() {
        let mut window = window_of(pull_request_565().state(), [1440.0, 420.0]);
        let list = |window: &Window| window.harness.get_by_role(Role::ListBox).rect();
        let first = list(&window);
        window
            .harness
            .key_press_modifiers(Modifiers::SHIFT, Key::Tab);
        window.harness.run();
        window.press(Key::PageUp);
        window.press(Key::PageUp);
        let far = list(&window);
        assert!(far.min.y >= first.min.y && far.max.y > 312.0, "{far}");
        window.press(Key::Tab);
        assert_eq!(window.focused().as_deref(), Some("Steps"));
        assert!(list(&window).max.y <= 313.0, "{}", list(&window));
    }

    #[test]
    fn space_and_return_press_the_button_that_has_the_focus() {
        let mut window = window(pull_request_565().state());
        window.press(Key::Tab);
        window.press(Key::Tab);
        window.press(Key::Space);
        assert_eq!(window.asked(), [move_to(2)]);
        window.someone_else_does(move_to(2));
        let id = window.harness.state().state.id().clone();
        window.harness.state_mut().panes.answered(&id, Ok(()));
        window.press(Key::Tab);
        window.press(Key::Enter);
        assert_eq!(window.asked(), [Command::SetUnderstood(step(2))]);
    }

    /// At the last Step the button has nothing to do, and would lose the focus if it went away.
    #[test]
    fn a_button_keeps_the_focus_where_it_has_nothing_to_do_and_the_arrows_still_work() {
        let mut window = window(pull_request_565().state());
        window.someone_else_does(move_to(2));
        window.click("Next step");
        window.serve();
        assert!(window.tells("Step 3 of 3"));
        assert_eq!(window.focused().as_deref(), Some("Next step"));
        window.press(Key::ArrowLeft);
        assert_eq!(window.asked(), [move_to(2)]);
        assert_eq!(window.focused().as_deref(), Some("Next step"));
    }

    #[test]
    fn a_click_anywhere_in_the_pane_gives_it_the_focus() {
        let mut window = window(pull_request_565().state());
        window.press(Key::Escape);
        assert_eq!(window.focused(), None);
        window.press(Key::ArrowRight);
        assert_eq!(window.asked(), []);
        let at = pos2(200.0, 700.0);
        window.harness.hover_at(at);
        window.harness.drag_at(at);
        window.harness.drop_at(at);
        window.harness.run();
        assert_eq!(window.focused().as_deref(), Some("Steps"));
        window.press(Key::ArrowRight);
        assert_eq!(window.asked(), [move_to(2)]);
    }

    #[test]
    fn a_key_with_another_one_held_down_does_nothing() {
        let mut window = window(pull_request_565().state());
        for held in [
            Modifiers::CTRL,
            Modifiers::ALT,
            Modifiers::COMMAND,
            Modifiers::SHIFT,
        ] {
            window.harness.key_press_modifiers(held, Key::ArrowRight);
            window.harness.run();
            assert_eq!(window.asked(), [], "{held:?}");
        }
    }

    /// Where the title is, which moves with what is scrolled.
    fn top(window: &Window) -> f32 {
        let nodes = window.harness.root().children_recursive();
        let mut titles =
            nodes.filter(|node| node.value().as_deref() == Some("Signed claims are for one call"));
        titles.next().unwrap().rect().min.y
    }

    /// The part of the pane that scrolls ends 108 above the end of the window.
    #[test]
    fn up_and_down_scroll_three_rows_and_the_page_keys_a_page_without_two() {
        for (height, page) in [(300.0, 96.0), (200.0, 18.0)] {
            let mut window = window_of(pull_request_565().state(), [1440.0, height]);
            let first = top(&window);
            window.press(Key::ArrowUp);
            assert_eq!(top(&window), first);
            window.press(Key::ArrowDown);
            assert_eq!(top(&window), first - 54.0);
            window.press(Key::ArrowUp);
            assert_eq!(top(&window), first);
            window.press(Key::PageDown);
            assert_eq!(top(&window), first - page);
            window.press(Key::ArrowDown);
            window.press(Key::PageUp);
            assert_eq!(top(&window), first - 54.0);
        }
    }

    #[test]
    fn two_presses_in_one_frame_scroll_twice_and_never_past_the_end() {
        let mut window = window_of(pull_request_565().state(), [1440.0, 300.0]);
        let first = top(&window);
        window.press_twice_at_once(Key::ArrowDown);
        assert_eq!(top(&window), first - 108.0);
        for _ in 0..10 {
            window.press(Key::PageDown);
        }
        let end = top(&window);
        window.press_twice_at_once(Key::PageDown);
        assert_eq!(top(&window), end);
        window.press(Key::ArrowUp);
        assert_eq!(top(&window), end + 54.0);
    }

    #[test]
    fn another_step_starts_at_the_top_and_a_mark_moves_nothing() {
        let mut window = window_of(pull_request_565().state(), [1440.0, 300.0]);
        let first = top(&window);
        window.press(Key::PageDown);
        window.someone_else_does(Command::SetUnderstood(step(2)));
        assert_eq!(top(&window), first - 96.0);
        window.press(Key::ArrowRight);
        assert_eq!(top(&window), first - 96.0, "it isn't answered yet");
        window.serve();
        assert_eq!(top(&window), first);
    }
}

mod security {
    use super::*;

    /// The names come from the Repository, and could change what stands around them.
    #[test]
    fn a_mark_or_a_letter_that_can_not_be_drawn_stands_as_its_number_in_titles_and_names() {
        let mut making = with_packages(1);
        making.title = "turn\u{202e}ed \u{4e2d} a\u{a0}b".to_owned();
        making.packages[0].1 = "zero\u{200b}width\n2, The proof".to_owned();
        let window = window(making.state());
        assert!(window.tells("turn[U+202E]ed \u{4e2d} a[U+00A0]b"));
        let (row, _) = &window.list()[0];
        assert!(
            row.contains("zero[U+200B]width[U+000A]2, The proof: 1 file"),
            "{row}"
        );
        assert_eq!(window.list().len(), 1);

        let drawn: Vec<_> = window.drawn().into_iter().map(|(text, _)| text).collect();
        for text in [
            "turn[U+202E]ed [U+4E2D] a[U+00A0]b",
            "zero[U+200B]width[U+000A]2, The proof",
        ] {
            assert!(drawn.iter().any(|drawn| drawn == text), "{text}: {drawn:?}");
        }
    }

    #[test]
    fn a_number_does_not_look_like_the_same_letters_in_the_text() {
        let picture = |title: &str| {
            let making = Making {
                title: title.to_owned(),
                ..pull_request_565()
            };
            window(making.state()).picture()
        };
        assert!(picture("a[U+202E]b") != picture("a\u{202e}b"));
    }
}
