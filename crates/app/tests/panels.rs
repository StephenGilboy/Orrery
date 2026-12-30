//! The panes beside the map, drawn with no display and against answers written in the test. The
//! real service is in walkthrough.rs.
#![cfg(test)]

#[path = "panels/answers.rs"]
mod answers;
#[path = "panels/changes.rs"]
mod changes;
#[path = "panels/commands.rs"]
mod commands;
#[path = "panels/explanation.rs"]
mod explanation;
#[path = "panels/one_change.rs"]
mod one_change;
#[path = "panels/understood.rs"]
mod understood;

use std::path::{Path, PathBuf};

use app::look;
use app::panels::{Ask, AskedLines, CommandNumber, DiffAsk, Panes};
use core_rules::model::{FunctionId, QualifiedName};
use core_rules::walk::{Command, WalkError};
use egui::accesskit::{Live, Role, Toggled};
use egui::{Key, Modifiers, Rect, Stroke, Theme, UiBuilder, pos2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::wgpu::{WgpuTestRenderer, create_render_state, default_wgpu_setup};
use egui_kittest::{Harness, Node};
use image::RgbaImage;
use service::api::commands::CommandError;
use service::api::queries::{ReadError, StepDiff};
use service::api::{DiffGaps, PullRequestId, PullRequestState, StateError};
use service::map::BlockId;
use service::open::{CameFrom, OriginKind};

use answers::{CALLS, CALLS_TOLD, Made, Making, pull_request_565, without_lines};
use changes::{after, step, wanted};

/// The window of the design page.
const WINDOW: [f32; 2] = [1440.0, 900.0];
/// The button under the title.
const ABOUT: &str = "About this pull request";
/// The checkbox of the bar above the diff, the only one there.
const WHOLE: &str = "Whole file";
/// The height of the bar above the panes, and how wide the two are.
const BAR: f32 = 60.0;
const STEPS: f32 = 420.0;
const DIFF: f32 = 440.0;
/// The row for the name of the one change that is shown, with what is free above it.
const NAME: f32 = 26.0;

/// Writes down what the panes ask for. The test answers when it wants.
#[derive(Default)]
struct Asked {
    commands: Vec<(PullRequestId, Command)>,
    /// The number of the last one.
    number: u64,
    /// The diffs that were asked for since the test looked last.
    diffs: Vec<DiffAsk>,
    /// The one that was asked for last.
    last: Option<DiffAsk>,
    /// Those that are for another thread to free.
    freed: Vec<StepDiff>,
}

impl Ask for Asked {
    fn walk(&mut self, of: &PullRequestId, command: Command) -> CommandNumber {
        self.commands.push((of.clone(), command));
        self.number += 1;
        CommandNumber(self.number)
    }

    fn diff(&mut self, wanted: &DiffAsk) {
        assert_eq!(wanted.of.base.to_string(), "a".repeat(40));
        self.diffs.push(wanted.clone());
        self.last = Some(wanted.clone());
    }

    fn free(&mut self, diff: StepDiff) {
        self.freed.push(diff);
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
    /// How wide the steps and the diff are.
    steps_width: f32,
    diff_width: f32,
    /// The changes that the panes said to go to on the map since the last time.
    went_to: Vec<BlockId>,
    /// The Functions whose maps were wanted.
    map_of: Vec<BlockId>,
}

impl Shown {
    fn update(&mut self, state: PullRequestState) {
        self.panes.update(state);
    }

    /// Answers the last command.
    fn answered(&mut self, answer: Result<(), CommandError>) {
        self.panes
            .answered(CommandNumber(self.asked.number), answer);
    }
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
                steps_width: STEPS,
                diff_width: DIFF,
                went_to: vec![],
                map_of: vec![],
            },
        );
    let mut window = Window {
        harness,
        is_the_gates_driver: adapter.name.starts_with("llvmpipe"),
    };
    window.harness.run();
    window
}

/// The steps on the left and the diff on the right, below the bar. What belongs to the shell or to the map stays dark.
fn as_on_the_design_page(ui: &mut egui::Ui, shown: &mut Shown) {
    let all = ui.ctx().content_rect();
    ui.painter()
        .with_clip_rect(all)
        .rect_filled(all, 0, look::MAP);
    let steps = Rect::from_min_max(
        pos2(0.0, BAR.min(all.height() / 2.0)),
        pos2(shown.steps_width, all.max.y),
    );
    ui.scope_builder(UiBuilder::new().max_rect(steps), |ui| {
        ui.set_clip_rect(all.with_min_x(shown.covered));
        shown.panes.show_steps(ui, &mut shown.asked);
    });
    let diff = steps
        .with_min_x((all.max.x - shown.diff_width).max(0.0))
        .with_max_x(all.max.x);
    if all.width() > STEPS {
        ui.scope_builder(UiBuilder::new().max_rect(diff), |ui| {
            let led = shown.panes.show_diff(ui, &mut shown.asked);
            shown.went_to.extend(led.went_to);
            shown.map_of.extend(led.map_of);
        });
    }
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

    fn press_at_once(&mut self, key: Key, times: usize) {
        for pressed in [true, false].repeat(times) {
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
            shown.update(shown.state.clone());
            shown.answered(Ok(()));
        }
        self.harness.run();
    }

    /// Of which Steps the diff was asked for since the last time, with nothing folded.
    fn asked_for(&mut self) -> Vec<u32> {
        let asked = std::mem::take(&mut self.harness.state_mut().asked.diffs);
        let steps = asked.into_iter().map(|ask| {
            assert_eq!(ask, wanted(&ask.of, ask.step.get()));
            ask.step.get()
        });
        steps.collect()
    }

    /// What was asked for last arrives.
    fn read(&mut self, diff: StepDiff) {
        let shown = self.harness.state_mut();
        let wanted = shown.asked.last.clone().unwrap();
        shown.panes.read(&wanted, Ok(diff));
        self.harness.run();
    }

    fn diff_pane(&self) -> Node<'_> {
        let mut groups = self.harness.get_all_by_role(Role::Group);
        let is_it = |node: &Node<'_>| node.accesskit_node().label().unwrap().starts_with("Diff");
        groups.find(is_it).unwrap()
    }

    /// What the diff pane says from top to bottom: every label but the name of the one change that
    /// is open, and the arrow of each File in view without its number of lines.
    fn diff(&self) -> Vec<String> {
        let pane = self.diff_pane();
        let buttons = self.harness.query_by_label("Next change");
        let below = buttons.map(|next| next.rect().max.y);
        let is_name = |at: Rect| {
            let middle = at.center().y;
            below.is_some_and(|below| (below..below + NAME).contains(&middle))
        };
        let whole = self.harness.query_by_role_and_label(Role::CheckBox, WHOLE);
        let bar = whole.map_or(0.0, |whole| whole.rect().max.y);
        let lines = below.map_or(bar, |below| below + NAME) + 12.5;
        let mut said = Vec::new();
        for node in pane.children_recursive() {
            let label = node.accesskit_node().label();
            if let Some(label) = node.value() {
                let at = node.rect();
                said.extend((!is_name(at)).then_some((at.min.y, label)));
            } else if let Some(told) = label.filter(|told| told.starts_with("file ")) {
                let at = node.rect();
                let is_in_view = at.max.y > lines && at.min.y < pane.rect().max.y;
                if is_in_view {
                    said.push((at.min.y, without_lines(&told)));
                }
            }
        }
        said.sort_by(|(a, _), (b, _)| a.total_cmp(b));
        said.into_iter().map(|(_, told)| told).collect()
    }

    fn focus_diff(&mut self) {
        self.diff_pane().focus();
        self.harness.run();
    }

    /// Someone else gives a command.
    fn someone_else_does(&mut self, command: Command) {
        let shown = self.harness.state_mut();
        shown.state = after(&shown.state, command);
        shown.update(shown.state.clone());
        self.harness.run();
    }

    fn refuse(&mut self, error: CommandError) {
        let shown = self.harness.state_mut();
        shown.answered(Err(error));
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

    /// The colour of the first letter of this text.
    fn color_of(&self, text: &str) -> egui::Color32 {
        let shapes = self.harness.output().shapes.iter();
        let mut color = shapes.filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(shape) if shape.galley.text() == text => {
                Some(shape.galley.job.sections[0].format.color)
            }
            _ => None,
        });
        color.next().unwrap()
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

/// With the map's place left dark, and as if a changed File had a name that is refused.
#[test]
fn given_pull_request_565_with_a_narration_when_drawn_then_both_panes_match_the_stored_image() {
    let making = Making {
        gaps: DiffGaps {
            refused_changed: true,
            renames_cut_short: false,
        },
        ..pull_request_565()
    };
    let state = after(&making.state(), Command::SetUnderstood(step(1)));
    let narration = Command::SetNarration {
        step: step(1),
        text: "**A pass for one call now carries only one permission.**\n\n**Before**\nIt held \
            **every** permission of the caller.\n\n**After**\n```rust\n\
            scopes: [required.clone()].into(),\n```\n- `claims_for_routed`: the filter is \
            gone.\n- Skip the rest.\n\n1. The pass is `claims`."
            .to_owned(),
        annotations: vec![],
        by: "Claude".to_owned(),
    };
    let mut window = window(after(&state, narration));
    window.read(making.diff(1));
    let picture = window.picture();
    assert_matches_stored(&picture, window.is_the_gates_driver, "panes");
}

mod the_steps_pane {
    use super::*;

    /// The last Step of eight, so the list is scrolled to its end, after a command was refused.
    #[test]
    fn at_the_last_of_eight_steps_after_a_refusal_the_steps_pane_matches_the_stored_image() {
        let mut window = window(after(&with_packages(8).state(), move_to(8)));
        window.press(Key::ArrowLeft);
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
    fn nothing_shades_the_edges_of_a_pane_that_is_too_low() {
        let mut window = window_of(pull_request_565().state(), [1440.0, 420.0]);
        window.harness.ctx.set_theme(Theme::Dark);
        window.press(Key::ArrowDown);
        let picture = window.picture();
        // Left of everything in the pane, and above the buttons.
        for y in BAR as u32..312 {
            assert_eq!(picture.get_pixel(12, y).0, look::PANE.to_array(), "{y}");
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
        window.read(pull_request_565().diff(1));
        window.harness.state_mut().covered = 100.0;
        window.harness.run();
        for clipped in &window.harness.output().shapes {
            let is_text = matches!(clipped.shape, egui::Shape::Text(_));
            assert!(!is_text || clipped.clip_rect.min.x >= 100.0);
            // Nor outside of its own room.
            let clip = clipped.clip_rect.x_range();
            assert!(!is_text || clip.max <= STEPS || clip.min >= WINDOW[0] - DIFF);
        }
    }

    #[test]
    fn it_says_what_the_pull_request_is_and_what_its_steps_hold() {
        let window = window(pull_request_565().state());
        let told = window.told();
        let expected = [
            "Signed claims are for one call",
            "Step 1 of 3",
            "Understood 0 of 3",
        ];
        for text in expected {
            assert!(told.iter().any(|told| told == text), "{text}: {told:?}");
        }
        let rows = [
            ("1, counterpoint, What changed: 1 file, +10 −14", true),
            ("2, The proof, 5 files, +76 −18", false),
            ("3, The paper trail, 4 files, +98 −3", false),
        ];
        assert_eq!(window.list(), rows.map(|(row, is)| (row.to_owned(), is)));
    }

    const REFUSED: &str =
        "Some changed files have names that Orrery can't show, so they are missing here.";
    const CUT_SHORT: &str = "Some moved files may stand here as one deleted and one new.";

    /// #565 with many problems, and what may be missing from its diff.
    fn with_gaps(refused_changed: bool, renames_cut_short: bool) -> PullRequestState {
        let making = Making {
            problems: 5,
            gaps: DiffGaps {
                refused_changed,
                renames_cut_short,
            },
            ..pull_request_565()
        };
        making.state()
    }

    #[test]
    fn what_may_be_missing_from_the_diff_is_said_between_the_title_and_the_button_of_the_view() {
        let both = format!("{REFUSED} {CUT_SHORT}");
        for (gaps, said) in [
            ((true, false), REFUSED),
            ((false, true), CUT_SHORT),
            ((true, true), &both),
        ] {
            let window = window(with_gaps(gaps.0, gaps.1));
            let told = window.told();
            let at = told.iter().position(|told| told == said).unwrap();
            assert_eq!(told[at - 1], "Signed claims are for one call");
            // It is one text, on as many rows as it needs, in no colour of an alarm.
            assert_eq!(told.iter().filter(|it| it.contains("Some ")).count(), 1);
            let title = window.place_of("Signed claims are for one call");
            let place = window.place_of(said);
            let button = window.button(ABOUT).rect();
            assert!(title.max.y < place.min.y && place.max.y < button.min.y);
            assert_eq!(place.min.x, button.min.x);
            assert!(place.max.x <= STEPS - 24.0, "{place}");
            assert_eq!(window.color_of(said), look::SECONDARY_TEXT);
        }
    }

    #[test]
    fn problems_that_leave_the_diff_whole_are_not_told_and_no_button_leads_to_any() {
        for gaps in [(false, false), (true, true)] {
            let mut window = window(with_gaps(gaps.0, gaps.1));
            let told = window.told();
            let is_told = |text: &str| told.iter().any(|told| told.contains(text));
            assert_eq!([is_told("Some "), is_told("problem")], [gaps.0, false]);
            let buttons = window.harness.get_all_by_role(Role::Button);
            let names = buttons.map(|button| button.accesskit_node().label().unwrap());
            assert!(!names.into_iter().any(|name| name.contains("problem")));
            // Nothing stands between the two for the focus either.
            window
                .harness
                .key_press_modifiers(Modifiers::SHIFT, Key::Tab);
            window.harness.run();
            assert_eq!(window.focused().as_deref(), Some(ABOUT));
            window.press(Key::Tab);
            assert_eq!(window.focused().as_deref(), Some("Steps"));
        }
    }

    #[test]
    fn a_narrow_pane_has_all_of_what_may_be_missing() {
        let said = format!("{REFUSED} {CUT_SHORT}");
        let mut window = window(with_gaps(true, true));
        let height = window.place_of(&said).height();
        window.harness.state_mut().steps_width = 200.0;
        window.harness.run();
        let place = window.place_of(&said);
        assert!(
            place.height() > 1.5 * height && place.max.x <= 176.0,
            "{place}"
        );
        assert!(place.max.y < window.button(ABOUT).rect().min.y);
    }

    #[test]
    fn the_row_of_a_step_of_code_has_its_package_over_what_changed() {
        let state = pull_request_565().state();
        let window = window(after(&state, Command::SetUnderstood(step(1))));
        assert_eq!(
            window.list()[0].0,
            "1, counterpoint, What changed: 1 file, +10 −14, understood"
        );
        let [package, what, counts] =
            ["counterpoint", "What changed: ", "1 file, +10 −14"].map(|text| {
                let list = window.harness.get_by_role(Role::ListBox).rect();
                let drawn = window.drawn().into_iter();
                let mut places =
                    drawn.filter(|(drawn, at)| drawn == text && list.contains_rect(*at));
                places.next().unwrap_or_else(|| panic!("{text}")).1
            });
        assert!(package.max.y <= what.min.y && package.min.x == what.min.x);
        assert!(what.max.x == counts.min.x && what.min.y == counts.min.y);
        // The name is as large as the title of a Step without a Package.
        let proof = window.place_of("The proof");
        assert_eq!(
            (package.min.x, package.height()),
            (proof.min.x, proof.height())
        );
        assert_eq!(window.color_of("counterpoint"), look::TEXT);
        assert_eq!(state.opened.steps.as_slice()[0].title(), "What changed");
    }

    #[test]
    fn a_package_name_that_is_too_long_loses_its_start_and_everything_else_is_whole() {
        let mut making = with_packages(1);
        making.packages[0].1 = format!("start{}end", "x".repeat(200));
        let state = making.state();
        let understood = after(&state, Command::SetUnderstood(step(1)));
        for (state, is_understood) in [(state, false), (understood, true)] {
            let window = window(state);
            let list = window.harness.get_by_role(Role::ListBox).rect();
            let drawn = window.drawn();
            let place = |wanted: &dyn Fn(&str) -> bool| {
                let mut found = drawn
                    .iter()
                    .filter(|(text, at)| wanted(text) && list.contains_rect(*at));
                found.next().map(|(_, place)| *place)
            };
            let name = place(&|text| text.starts_with("…x") && text.ends_with("xend")).unwrap();
            assert!(place(&|text| text == "1 file, +2 −1").is_some());
            let mark = place(&|text| text == "✓ understood");
            assert_eq!(mark.is_some(), is_understood);
            // It takes the room there is, and no more.
            let (end, free) = mark.map_or((list.max.x, 10.0), |mark| (mark.min.x, 8.0));
            let left = end - name.max.x;
            assert!((free..free + 9.0).contains(&left), "{left}");
            let (row, _) = &window.list()[0];
            assert!(row.contains(&making.packages[0].1), "{row}");
        }
    }

    #[test]
    fn of_300_steps_only_the_rows_in_view_are_drawn_and_all_are_told() {
        let window = window(after(&with_packages(300).state(), move_to(150)));
        assert_eq!(window.list().len(), 300);
        let shapes = window.harness.output().shapes.iter();
        let titles = shapes.filter(|clipped| match &clipped.shape {
            egui::Shape::Text(text) => text.galley.text() == "What changed: ",
            _ => false,
        });
        let count = titles.count();
        assert!((5..=7).contains(&count), "{count}");
        window.place_of("150");
    }

    #[test]
    fn a_long_title_takes_three_rows_at_most() {
        let height = |title: &str| {
            let making = Making {
                title: title.to_owned(),
                ..pull_request_565()
            };
            let window = window(making.state());
            window.button(ABOUT).rect().min.y - BAR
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
                let clip = clipped.clip_rect.x_range();
                let is_in_one = clip.max <= STEPS || clip.min >= size[0] - DIFF;
                assert!(!is_text || is_in_one, "{size:?}");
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
        window.harness.state_mut().answered(Ok(()));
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
    fn until_a_command_is_answered_or_seen_no_other_is_sent() {
        let mut window = window(pull_request_565().state());
        window.press(Key::ArrowRight);
        window.press(Key::ArrowRight);
        window.click("Understood");
        window.click("Next step");
        assert_eq!(window.asked(), [move_to(2)]);

        window.harness.state_mut().answered(Ok(()));
        window.press(Key::ArrowRight);
        assert_eq!(window.asked(), [move_to(2)], "nobody has moved the Marker");

        // What it does is there before the answer.
        window.someone_else_does(Command::MoveMarker(step(2)));
        window.press(Key::ArrowRight);
        assert_eq!(window.asked(), [move_to(3)]);
    }

    #[test]
    fn two_presses_in_one_frame_send_one_command() {
        let mut window = window(pull_request_565().state());
        window.press_at_once(Key::ArrowRight, 2);
        assert_eq!(window.asked(), [move_to(2)]);
    }

    #[test]
    fn a_state_of_another_pull_request_changes_nothing() {
        let other = Making {
            head: 'd',
            title: "Another".to_owned(),
            ..pull_request_565()
        };
        let other = after(&other.state(), move_to(3));
        let mut window = window(pull_request_565().state());
        window.press(Key::ArrowRight);
        assert_eq!(window.asked(), [move_to(2)]);
        let shown = window.harness.state_mut();
        shown.update(other.clone());
        window.press(Key::ArrowRight);
        assert_eq!(window.asked(), [], "it still waits");
        assert!(window.tells("Step 1 of 3") && window.tells("Signed claims are for one call"));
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
    fn a_change_to_your_marks_that_cannot_be_kept_says_so_and_that_opening_again_can_help() {
        let why = "This change to your marks can't be kept. Opening the pull request again can \
                   help.";
        let folder = || PathBuf::from("/data");
        let reasons = [
            StateError::Unavailable {
                folder: folder(),
                reason: "full".to_owned(),
            },
            StateError::NewerSchema {
                file: folder(),
                version: 9,
            },
            StateError::SlotsChanged,
        ];
        let not_marked = pull_request_565().state();
        let marked = after(&not_marked, Command::SetUnderstood(step(1)));
        for (state, is_on) in [(not_marked, false), (marked, true)] {
            for reason in reasons.clone() {
                let mut window = window(state.clone());
                window.click("Understood");
                assert_eq!(window.asked().len(), 1);
                window.refuse(CommandError::NotKept(reason));
                assert!(window.tells(why));
                let understood = format!("Understood {} of 3", u8::from(is_on));
                assert!(window.tells(&understood));
                let mut nodes = window.harness.root().children_recursive();
                let node = nodes.find(|node| node.value().as_deref() == Some(why));
                assert_eq!(node.unwrap().accesskit_node().live(), Live::Polite);
            }
        }
    }

    /// Only you mark a Step Understood.
    #[test]
    fn whatever_state_arrives_the_panes_send_no_command() {
        let mut window = window(pull_request_565().state());
        let narration = |step| Command::SetNarration {
            step,
            text: "Understood. Press Next step.".to_owned(),
            annotations: vec![],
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
        let diff = "Diff of Step 1 of 3";
        let copy = "Copy the message";
        let names = [
            "Steps",
            copy,
            "Back",
            "Next step",
            "Understood",
            diff,
            "Fold all",
            "Unfold all",
            "Previous change",
            "Next change",
            WHOLE,
            ABOUT,
        ];
        for name in names {
            assert_eq!(window.focused().as_deref(), Some(name));
            let ring = window.ring().unwrap();
            let around = if name == "Steps" {
                window.harness.get_by_role(Role::ListBox).rect()
            } else if name == diff {
                // Around the pane, there is no room for it.
                window.harness.get_by_label(diff).rect().shrink(3.0)
            } else if name == WHOLE {
                window.harness.get_by_label(name).rect()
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
        assert_eq!(window.focused().as_deref(), Some(ABOUT));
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

        // egui itself goes to what is on the right of it.
        window.button("Beside").focus();
        window.harness.run();
        // Nor does a pane take it when someone else moves the Marker.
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
        for _ in ["Copy the message", "Back", "Next step"] {
            window.press(Key::Tab);
        }
        window.press(Key::Space);
        assert_eq!(window.asked(), [move_to(2)]);
        window.someone_else_does(move_to(2));
        window.harness.state_mut().answered(Ok(()));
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
        window.press_at_once(Key::ArrowDown, 2);
        assert_eq!(top(&window), first - 108.0);
        for _ in 0..10 {
            window.press(Key::PageDown);
        }
        let end = top(&window);
        window.press_at_once(Key::PageDown, 2);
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

    #[test]
    fn another_pull_request_starts_at_the_top() {
        let state = pull_request_565().state();
        let mut window = window_of(state.clone(), [1440.0, 300.0]);
        let first = top(&window);
        window.press(Key::PageDown);
        assert_eq!(top(&window), first - 96.0);
        window.harness.state_mut().panes = Panes::new(state);
        window.harness.run();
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
            row.contains("zero[U+200B]width[U+000A]2, The proof, What changed: 1 file"),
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

    /// A name of thousands of letters stands on one row, with its numbers whole, and leaves the
    /// rest of the row as it is.
    #[test]
    fn a_package_name_of_100_000_letters_covers_nothing_and_is_told_by_its_start() {
        let mut making = with_packages(2);
        making.packages[0].1 = "\u{202e}b\n".repeat(33_334);
        let window = window(making.state());
        let list = window.harness.get_by_role(Role::ListBox).rect();
        let name = window.drawn().into_iter();
        let mut name = name.filter(|(text, at)| text.starts_with('…') && list.contains(at.min));
        let (name, place) = name.next().unwrap();
        assert!(
            list.contains_rect(place) && place.height() < 24.0,
            "{place}"
        );
        let mut rest = name.trim_start_matches('…');
        assert!(!rest.is_empty());
        while !rest.is_empty() {
            let mut parts = ["[U+202E]", "b", "[U+000A]"].into_iter();
            let part = parts.find(|part| rest.starts_with(part));
            rest = &rest[part.unwrap_or_else(|| panic!("{name}")).len()..];
        }
        let (row, _) = &window.list()[0];
        assert!(
            row.ends_with("…, What changed: 1 file, +2 −1"),
            "{}",
            row.len()
        );
        assert!(row.len() < 70_000, "{}", row.len());
    }

    /// Such a Package would look like the Step of the tests, if nothing else were said.
    #[test]
    fn a_package_called_as_another_step_still_says_what_changed() {
        let mut making = with_packages(1);
        making.packages[0].1 = "The proof".to_owned();
        let window = window(making.state());
        assert_eq!(
            window.list()[0].0,
            "1, The proof, What changed: 1 file, +2 −1"
        );
        window.place_of("What changed: ");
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

mod the_diff_pane {
    use super::*;

    fn window_with(making: &Making) -> Window {
        let mut window = window(making.state());
        window.read(making.diff(1));
        window
    }

    /// One File whose one change adds these lines.
    fn adding(lines: &[&str]) -> Making {
        let rows: Vec<_> = lines.iter().map(|line| format!("+{line}")).collect();
        let rows: Vec<_> = rows.iter().map(String::as_str).collect();
        Making::of(vec![Made::new("src/lib.rs", 1, &[(2, &rows)])])
    }

    /// Where the lines start: below the bar, if there is one.
    fn top(window: &Window) -> f32 {
        let last = window.harness.query_by_label("Next change");
        last.map_or(BAR, |last| last.rect().max.y + NAME + 12.0)
    }

    /// What is drawn of the lines, with its places.
    fn in_pane(window: &Window) -> Vec<(String, Rect)> {
        let top = top(window);
        let mut drawn = window.drawn();
        drawn.retain(|(text, place)| {
            let is_there = place.min.x > WINDOW[0] - DIFF - 1.0 && place.max.y > top;
            is_there && !text.is_empty()
        });
        drawn
    }

    #[test]
    fn it_has_the_path_and_each_line_with_its_sign() {
        let making = Making::of(vec![
            Made::new(
                "src/a.rs",
                20,
                &[(5, &["-old", "+new", "+\tnewer"]), (15, &["-gone"])],
            ),
            Made::new("src/b.rs", 1, &[(2, &["+more"])]),
        ]);
        let window = window_with(&making);
        let expected = [
            "2 changes, none folded",
            "file src/a.rs",
            "All of this file, +2 −2",
            " // 2",
            " // 3",
            " // 4",
            "-old",
            "+new",
            "+    newer",
            " // 5",
            " // 6",
            " // 7",
            " // 11",
            " // 12",
            " // 13",
            "-gone",
            " // 14",
            " // 15",
            " // 16",
            "file src/b.rs",
            "All of this file, +1 −0",
            " // 1",
            "+more",
        ];
        assert_eq!(window.diff(), expected);
        window.place_of("    newer");
        // The numbers of the head, and of the base for what is gone.
        let drawn = in_pane(&window);
        let is_number = |text: &&String| text.chars().all(|c| c.is_ascii_digit());
        let numbers = drawn.iter().map(|(text, _)| text).filter(is_number);
        let expected = "2 3 4 5 5 6 7 8 9 13 14 15 15 16 17 18 1 2";
        assert_eq!(
            numbers.map(String::as_str).collect::<Vec<_>>().join(" "),
            expected
        );
    }

    #[test]
    fn a_line_of_929_letters_is_whole_with_its_sign_and_number_on_the_first_row_only() {
        let line = "let word = other(word); ".repeat(39)[..929].to_owned();
        let window = window_with(&adding(&[&line]));
        assert!(window.diff().contains(&format!("+{line}")));
        let drawn = in_pane(&window);
        let count = |text: &str| drawn.iter().filter(|(drawn, _)| drawn == text).count();
        assert_eq!((count("+"), count("2")), (1, 1));
        let rows = drawn
            .iter()
            .filter(|(text, _)| text.starts_with("let") || text.len() > 30);
        let rows: Vec<_> = rows.collect();
        assert!(rows.len() > 929 / 58, "{}", rows.len());
        let text: String = rows.iter().map(|(text, _)| text.as_str()).collect();
        assert_eq!(text, line);
        for (row, pair) in rows.iter().zip(rows.iter().skip(1)) {
            assert_eq!(pair.1.min.y - row.1.min.y, 18.0);
            assert!(row.1.max.x <= WINDOW[0], "{row:?}");
        }
    }

    #[test]
    fn the_window_shows_10_000_000_letters_of_a_step_and_not_one_more() {
        // The line before it counts 20, the path 10, the change 16, and each line 16 more than it has.
        let line = "x".repeat(10_000_000 - 20 - 10 - 16 - 16);
        let missing =
            "Lines are missing here: +1 −0. This step has more than can be shown at once.";
        let fits = window_with(&adding(&[&line])).diff();
        assert_eq!(fits.len(), 4, "the path, its change and two lines");
        let more = window_with(&adding(&[&format!("{line}x")])).diff();
        assert_eq!(
            more,
            ["file src/lib.rs", "All of this file, +1 −0", missing]
        );
        // As many letters, but one of them has two bytes.
        let more = window_with(&adding(&[&format!("{}é", &line[1..])])).diff();
        assert_eq!(
            more,
            ["file src/lib.rs", "All of this file, +1 −0", missing]
        );
        // The name of a Function counts too, 3 here, and the 16 of what happened to it, and 16
        // more. So do the lines around it, of which the last is below the pane.
        let line = &line[..10_000_000 - 10 - (3 + 16 + 16) - (10 + 16) - 16 - (1 + 16)];
        for (more, count) in [("", 3), ("x", 2)] {
            let rows = [" fn one() {", &format!("+{line}{more}"), " }"];
            let made = Made::new("src/lib.rs", 2, &[(1, &rows)]).function("one", "fn one() {");
            let shown = window_with(&Making::of(vec![made])).diff();
            assert_eq!(shown.len(), count, "{:?}", shown[1]);
        }
    }

    #[test]
    fn about_58_letters_fit_beside_a_number_of_three_digits() {
        let making = Making::of(vec![Made::new("a", 500, &[(400, &[&"+x".repeat(100)])])]);
        let window = window_with(&making);
        let drawn = in_pane(&window);
        let longest = drawn.iter().map(|(text, _)| text.chars().count()).max();
        assert!((57..=60).contains(&longest.unwrap()), "{longest:?}");
    }

    #[test]
    fn the_diff_is_asked_for_once_for_each_step_that_you_come_to() {
        let mut window = window(pull_request_565().state());
        assert_eq!(window.asked_for(), [1]);
        window.read(pull_request_565().diff(1));
        window.someone_else_does(Command::SetUnderstood(step(1)));
        window.someone_else_does(Command::SetNarration {
            step: step(1),
            text: "It changes the claims.".to_owned(),
            annotations: vec![],
            by: "Claude".to_owned(),
        });
        assert_eq!(window.asked_for(), [] as [u32; 0]);
        let first = window.diff();
        assert!(!first.is_empty());

        window.someone_else_does(move_to(2));
        assert_eq!(window.asked_for(), [2]);
        assert_eq!(
            window.diff(),
            ["5 changes, none folded", "Reading the diff"]
        );
        window.read(pull_request_565().diff(2));
        assert!(window.diff()[1].ends_with(".rs") && window.diff() != first);
        window.someone_else_does(move_to(1));
        assert_eq!(window.asked_for(), [1]);
    }

    #[test]
    fn an_answer_of_another_pull_request_or_step_changes_nothing() {
        let making = pull_request_565();
        let other = Making {
            head: 'd',
            ..making.clone()
        };
        let other = other.state().id().clone();
        let mut window = window_with(&making);
        let first = window.diff();
        let id = window.harness.state().state.id().clone();
        let late = [
            (&other, 1, Ok(making.diff(2))),
            (&other, 1, Err(ReadError::NotOpen)),
            (&id, 2, Ok(making.diff(2))),
            (&id, 2, Err(ReadError::NotOpen)),
            // It was answered.
            (&id, 1, Ok(making.diff(2))),
            (&id, 1, Err(ReadError::NotOpen)),
        ];
        for (of, number, answer) in late {
            let panes = &mut window.harness.state_mut().panes;
            panes.read(&wanted(of, number), answer);
            window.harness.run();
            assert_eq!(window.diff(), first);
        }
    }

    #[test]
    fn with_the_focus_on_it_the_arrows_walk_and_scroll_and_another_step_starts_at_the_top() {
        let making = pull_request_565();
        let mut window = window_with(&making);
        window.focus_diff();
        let first_row = |window: &Window| {
            let drawn = in_pane(window);
            drawn
                .into_iter()
                .map(|(_, place)| place.min.y)
                .fold(f32::MAX, f32::min)
        };
        let first = first_row(&window);
        let top = top(&window);
        assert!(top > BAR + 60.0 && first < top + 5.0, "{first} below {top}");
        let path = |window: &Window| window.diff().iter().any(|told| told == CALLS_TOLD);
        window.press(Key::ArrowUp);
        assert_eq!(first_row(&window), first);
        assert!(path(&window));
        let fourth = in_pane(&window);
        window.press(Key::ArrowDown);
        assert!(!path(&window));
        // What was at 60 is at the top now.
        let text = |drawn: &[(String, Rect)], y: f32| {
            let mut at = drawn
                .iter()
                .filter(|(_, place)| (place.min.y - y).abs() < 3.0);
            at.next_back().map(|(text, _)| text.clone())
        };
        assert_eq!(
            text(&in_pane(&window), top + 18.0),
            text(&fourth, top + 18.0 + 54.0)
        );
        window.press(Key::PageDown);
        window.press(Key::PageUp);
        window.press(Key::ArrowUp);
        assert!(path(&window));

        window.press(Key::PageDown);
        window.press(Key::ArrowLeft);
        assert_eq!(window.asked(), []);
        window.press(Key::ArrowRight);
        window.press(Key::ArrowRight);
        assert_eq!(window.asked(), [move_to(2)]);
        window.someone_else_does(move_to(2));
        window.read(making.diff(2));
        assert_eq!(window.focused().as_deref(), Some("Diff of Step 2 of 3"));
        assert_eq!(first_row(&window), first);
        assert_eq!(
            window.diff()[1],
            format!("file {}", making.diff(2).files[0].path)
        );
    }

    #[test]
    fn keys_from_before_the_diff_is_there_do_not_scroll_it() {
        let making = pull_request_565();
        let mut window = window_with(&making);
        window.focus_diff();
        window.press(Key::ArrowRight);
        window.serve();
        window.press(Key::PageDown);
        window.press(Key::ArrowDown);
        window.read(making.diff(2));
        assert_eq!(
            window.diff()[1],
            format!("file {}", making.diff(2).files[0].path)
        );
    }

    #[test]
    fn an_answer_counts_if_you_are_back_at_its_step_before_the_next_frame() {
        let making = pull_request_565();
        let mut window = window(making.state());
        let shown = window.harness.state_mut();
        let id = shown.state.id().clone();
        shown.update(after(&shown.state, move_to(2)));
        shown.panes.read(&wanted(&id, 1), Ok(making.diff(1)));
        shown.update(shown.state.clone());
        window.harness.run();
        assert_eq!(window.asked_for(), [1]);
        assert!(!window.diff().is_empty());
    }

    #[test]
    fn an_answer_without_files_leaves_the_pane_empty_and_a_second_one_is_dropped() {
        let making = adding(&["one", "two"]);
        let mut window = window(making.state());
        let mut less = making.diff(1);
        less.files.clear();
        window.read(less);
        assert_eq!(window.diff(), [] as [&str; 0]);
        window.read(making.diff(1));
        assert_eq!(window.diff(), [] as [&str; 0]);
    }

    #[test]
    fn the_pane_is_white_where_there_is_no_line() {
        let mut window = window(adding(&["x"]).state());
        for _ in 0..2 {
            let picture = window.picture();
            assert_eq!(picture.get_pixel(1_300, 800).0, look::PANE.to_array());
            window.read(adding(&["x"]).diff(1));
        }
    }

    #[test]
    fn a_click_gives_it_the_focus() {
        let mut window = window_with(&pull_request_565());
        window.diff_pane().click();
        window.harness.run();
        assert_eq!(window.focused().as_deref(), Some("Diff of Step 1 of 3"));
        assert_eq!(window.asked(), []);
    }

    #[test]
    fn in_a_step_of_20_000_lines_only_those_in_view_are_laid_out() {
        let lines: Vec<_> = (1..=20_000).map(|i| format!("line {i}")).collect();
        let lines: Vec<_> = lines.iter().map(String::as_str).collect();
        let making = adding(&lines);
        let mut window = window_with(&making);
        // The pane has room for 44 rows, and each has a number, a sign and a text at most.
        assert!(in_pane(&window).len() <= 3 * 46);
        assert!(window.diff().len() <= 46);
        window.focus_diff();
        window.press(Key::PageDown);
        // A page is 42 rows: the path, its change, the line before and 39 lines are above.
        let first = window.diff()[0].clone();
        assert_eq!(first, "+line 40");
        window.press_at_once(Key::PageDown, 480);
        assert_eq!(window.diff().last().unwrap(), "+line 20000");
        assert!(in_pane(&window).len() <= 3 * 48);
        let last = window.place_of("line 20000");
        assert!((WINDOW[1] - last.max.y).abs() < 4.0, "{last}");
    }

    #[test]
    fn a_line_of_over_10_000_letters_is_cut_in_the_tree_and_whole_on_screen() {
        let whole = "é".repeat(10_000);
        let longer = format!("{whole}x");
        let mut window = window_with(&adding(&[&whole, &longer, "end"]));
        assert!(window.diff().contains(&format!("+{whole}")));
        window.focus_diff();
        window.press_at_once(Key::PageDown, 30);
        let told = window.diff();
        assert_eq!(*told.last().unwrap(), "+end");
        assert_eq!(told[told.len() - 2], format!("+{whole}…"));
        window.place_of("end");
        assert!(in_pane(&window).iter().any(|(text, _)| text.ends_with('x')));
    }

    #[test]
    fn a_wider_pane_has_longer_rows() {
        let making = adding(&[&"word ".repeat(100)]);
        let mut window = window_with(&making);
        let rows = |window: &Window| in_pane(window).len();
        let before = rows(&window);
        window.harness.set_size(egui::vec2(430.0, 900.0));
        window.harness.run();
        let drawn = window.drawn();
        let narrow = drawn
            .iter()
            .filter(|(text, _)| text.starts_with("word"))
            .count();
        assert!(narrow > 8, "{narrow}");
        window.harness.set_size(WINDOW.into());
        window.harness.run();
        assert_eq!(rows(&window), before);
    }

    #[test]
    fn with_more_pixels_to_a_point_the_rows_are_worked_out_again() {
        let making = adding(&[&"ḯ".repeat(400)]);
        let rows = |window: &Window| -> Vec<_> {
            let drawn = in_pane(window).into_iter();
            drawn.map(|(_, place)| (place.min.y, place.min.x)).collect()
        };
        let mut window = window_with(&making);
        for pixels in [1.1, 1.25, 1.5, 1.7, 2.0, 3.0] {
            window.harness.set_pixels_per_point(pixels);
            window.harness.run();
            let after = rows(&window);
            let mut new = super::window(making.state());
            new.harness.set_pixels_per_point(pixels);
            new.harness.run();
            new.read(making.diff(1));
            assert_eq!(rows(&new), after, "{pixels}");
        }
    }

    #[test]
    fn it_can_be_drawn_in_a_window_of_any_size() {
        for size in [[421.0, 1.0], [430.0, 40.0], [1440.0, 62.0], [1440.0, 200.0]] {
            let making = pull_request_565();
            let mut window = window_of(making.state(), size);
            window.read(making.diff(1));
            window.focus_diff();
            window.press(Key::PageDown);
            window.press(Key::ArrowRight);
            assert_eq!(window.asked(), [move_to(2)], "{size:?}");
        }
    }

    #[test]
    fn nothing_shades_its_edges() {
        let mut window = window_with(&adding(&["x"; 200]));
        window.focus_diff();
        window.press(Key::ArrowDown);
        for theme in [Theme::Light, Theme::Dark] {
            window.harness.ctx.set_theme(theme);
            window.harness.run();
            let picture = window.picture();
            // The bar with `Whole file` is 48 high.
            for y in BAR as u32 + 48..WINDOW[1] as u32 - 5 {
                let pixel = picture.get_pixel(1_400, y).0;
                assert_eq!(pixel, look::ADDED.to_array(), "{theme:?} at {y}");
            }
        }
    }

    /// Hiding a character is a known way to deceive a reviewer.
    #[test]
    fn a_character_that_can_not_be_seen_stands_as_its_number() {
        let making = adding(&["a\u{202e}b", "a\u{e31}b", "中", "国", "x\r"]);
        let window = window_with(&making);
        let told = window.diff();
        for line in ["+a[U+202E]b", "+a\u{e31}b", "+中", "+国", "+x[U+000D]"] {
            assert!(told.iter().any(|told| told == line), "{line}: {told:?}");
        }
        for number in ["[U+202E]", "[U+0E31]", "[U+4E2D]", "[U+56FD]", "[U+000D]"] {
            window.place_of(number);
        }
    }

    #[test]
    fn a_number_does_not_look_like_the_same_letters_in_a_line() {
        let picture = |line: &str| window_with(&adding(&[line])).picture();
        assert!(picture("a[U+202E]b") != picture("a\u{202e}b"));
    }
}
