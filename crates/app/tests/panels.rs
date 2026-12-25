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
use egui::accesskit::{Role, Toggled};
use egui::{Key, Modifiers, Rect, UiBuilder, pos2};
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
        ui.set_clip_rect(steps);
        shown.panes.show_steps(ui, &mut shown.asked);
    });
}

impl Window {
    fn press(&mut self, key: Key) {
        self.harness.key_press(key);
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
        let picture = window.picture();
        let steps = image::imageops::crop_imm(&picture, 0, BAR as u32, STEPS as u32, 840);
        assert_matches_stored(&steps.to_image(), window.is_the_gates_driver, "steps");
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
    fn what_does_not_fit_in_a_row_is_cut_from_the_name_and_never_from_the_counts() {
        let mut making = with_packages(1);
        making.packages[0].1 = "a-name-that-goes-on-".repeat(10);
        let window = window(making.state());
        let counts = window.place_of("1 file, +2 −1");
        assert!(counts.max.x <= STEPS - 24.0, "{counts}");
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
        let three = height(&"many words ".repeat(12));
        assert!(three > one + 40.0, "{one} and {three}");
        assert_eq!(height(&"many words ".repeat(80)), three);
    }

    /// egui draws nothing outside the room it has, so a pane without room draws nothing.
    #[test]
    fn it_can_be_drawn_in_a_window_of_any_size() {
        for size in [[1.0, 1.0], [40.0, 900.0], [1440.0, 120.0], [200.0, 200.0]] {
            let mut window = window_of(pull_request_565().state(), size);
            window.press(Key::PageDown);
            window.press(Key::ArrowRight);
            assert_eq!(window.asked(), [move_to(2)], "{size:?}");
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
        assert!(!window.list()[1].0.ends_with(", understood"));

        window.click("Understood");
        assert_eq!(window.asked(), [Command::ClearUnderstood(step(1))]);
        window.someone_else_does(Command::ClearUnderstood(step(1)));
        assert!(window.tells("Understood 0 of 3"));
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
        for pressed in [true, false, true, false] {
            window.harness.input_mut().events.push(egui::Event::Key {
                key: Key::ArrowRight,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: Modifiers::NONE,
            });
        }
        window.harness.run();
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
        window.click("Next step");
        assert!(window.tells(&reason));
        window.serve();
        assert!(!window.tells(&reason));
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

    #[test]
    fn up_down_and_the_page_keys_scroll_a_pane_that_is_too_low_and_another_step_starts_at_the_top()
    {
        let mut window = window_of(pull_request_565().state(), [1440.0, 420.0]);
        let top = |window: &Window| {
            let nodes = window.harness.root().children_recursive();
            let mut labels = nodes.filter(|node| node.value().is_some());
            let title = labels
                .find(|node| node.value().as_deref() == Some("Signed claims are for one call"));
            title.unwrap().rect().min.y
        };
        let first = top(&window);
        window.press(Key::ArrowUp);
        assert_eq!(top(&window), first);
        window.press(Key::ArrowDown);
        assert_eq!(top(&window), first - 54.0);
        window.press(Key::ArrowUp);
        assert_eq!(top(&window), first);
        window.press(Key::PageDown);
        let page = first - top(&window);
        assert!(page > 60.0, "{page}");
        window.press(Key::PageDown);
        window.press(Key::PageDown);
        window.press(Key::PageDown);
        let end = top(&window);
        window.press(Key::ArrowDown);
        assert_eq!(top(&window), end);
        window.press(Key::PageUp);
        assert!(top(&window) > end);

        window.press(Key::PageDown);
        window.press(Key::ArrowRight);
        window.serve();
        assert_eq!(top(&window), first);
        // A mark is no reason to move.
        window.press(Key::ArrowDown);
        window.someone_else_does(Command::SetUnderstood(step(2)));
        assert_eq!(top(&window), first - 54.0);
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
