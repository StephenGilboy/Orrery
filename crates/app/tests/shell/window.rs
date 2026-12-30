//! The window with no display, and what it asks for. The test answers when it wants.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use app::look;
use app::panels::{CommandNumber, DiffAsk};
use app::shell::{AskShell, Asked, SaidNumber, Shell, SourceNumber};
use core_rules::model::CommitId;
use egui::accesskit::Role;
use egui::{Color32, Key, Modifiers, Rect, Stroke};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::wgpu::{WgpuTestRenderer, create_render_state, default_wgpu_setup};
use egui_kittest::{Harness, Node};
use image::RgbaImage;
use service::api::commands::{OpenPullRequestError, OpenRepositoryError};
use service::api::inside::SaidOfFunction;
use service::api::queries::{CommitsError, Side, StepDiff};
use service::api::{Command, FunctionId, HistoryEntry, Message, PullRequestId, PullRequestState};
use service::world::BlockId;

use super::answers::without_lines;

/// The window of the design page.
pub const WINDOW: [f32; 2] = [1440.0, 900.0];

/// What the words of a row of the diff end with if the diff was last led to it.
pub const SHOWN: &str = ", the one you went to";

/// What stands above the field.
pub const FIELD: &str =
    "Type a commit's id, or # and a pull request's number, or pick one of the newest";

/// What the window asked for, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ask {
    Folder,
    Repository(Asked, PathBuf),
    History(Asked),
    Find(Asked, String),
    PullRequest(Asked, CommitId),
    LastRun(Asked),
    CallOff,
    Inside(PullRequestId, BlockId),
}

/// What its panes asked for.
#[derive(Debug, Clone, PartialEq)]
pub enum PaneAsk {
    Walk(PullRequestId, Command),
    Diff(PullRequestId, u32),
    /// With some changes folded.
    Part(DiffAsk),
}

/// An ask for what is said of a Function now, as it stands in this state.
#[derive(Debug, Clone, PartialEq)]
pub struct SaidAsk {
    pub number: SaidNumber,
    pub function: BlockId,
    pub old: Arc<SaidOfFunction>,
    pub now: PullRequestState,
}

/// An ask for the code of a Function.
#[derive(Debug, Clone, PartialEq)]
pub struct SourceAsk {
    pub number: SourceNumber,
    pub of: PullRequestId,
    pub side: Side,
    pub function: FunctionId,
}

/// Writes down what is asked for.
pub struct Notes {
    asks: Vec<Ask>,
    of_panes: Vec<PaneAsk>,
    /// Whose map it said is open, each time.
    maps: Vec<Option<(PullRequestId, BlockId)>>,
    /// What it asked for of what is said, each time.
    saids: Vec<SaidAsk>,
    /// How often it did.
    said_count: u64,
    /// The code that it asked for, each time.
    sources: Vec<SourceAsk>,
    source_count: u64,
    /// How many commands there were.
    commands: u64,
    /// What the computer says about motion. A map that doesn't move is where it goes at once.
    is_motion_reduced: bool,
}

impl Notes {
    /// How often it said whose map is open, and what it said last, since the last time.
    pub fn maps(&self) -> &[Option<(PullRequestId, BlockId)>] {
        &self.maps
    }

    /// The number of the last command.
    pub fn last(&self) -> CommandNumber {
        CommandNumber(self.commands)
    }
}

impl app::panels::Ask for Notes {
    fn walk(&mut self, of: &PullRequestId, command: Command) -> CommandNumber {
        self.of_panes.push(PaneAsk::Walk(of.clone(), command));
        self.commands += 1;
        self.last()
    }

    fn diff(&mut self, wanted: &DiffAsk) {
        let whole = super::changes::wanted(&wanted.of, wanted.step.get());
        self.of_panes.push(if *wanted == whole {
            PaneAsk::Diff(wanted.of.clone(), wanted.step.get())
        } else {
            PaneAsk::Part(wanted.clone())
        });
    }

    fn free(&mut self, _: StepDiff) {}
}

impl AskShell for Notes {
    fn choose_folder(&mut self) {
        self.asks.push(Ask::Folder);
    }

    fn open_repository(&mut self, asked: Asked, checkout: &Path) {
        self.asks.push(Ask::Repository(asked, checkout.to_owned()));
    }

    fn history(&mut self, asked: Asked) {
        self.asks.push(Ask::History(asked));
    }

    fn find(&mut self, asked: Asked, text: &str) {
        self.asks.push(Ask::Find(asked, text.to_owned()));
    }

    fn open_pull_request(&mut self, asked: Asked, head: &CommitId) {
        self.asks.push(Ask::PullRequest(asked, head.clone()));
    }

    fn last_run(&mut self, asked: Asked) {
        self.asks.push(Ask::LastRun(asked));
    }

    fn call_off(&mut self) {
        self.asks.push(Ask::CallOff);
    }

    fn inside(&mut self, of: &PullRequestId, function: &BlockId) {
        self.asks.push(Ask::Inside(of.clone(), function.clone()));
    }

    fn show_map(&mut self, map: Option<(&PullRequestId, &BlockId)>) {
        let map = map.map(|(of, function)| (of.clone(), function.clone()));
        self.maps.push(map);
    }

    fn said(
        &mut self,
        function: &BlockId,
        old: &Arc<SaidOfFunction>,
        now: &PullRequestState,
    ) -> SaidNumber {
        self.said_count += 1;
        let number = SaidNumber(self.said_count);
        self.saids.push(SaidAsk {
            number,
            function: function.clone(),
            old: old.clone(),
            now: now.clone(),
        });
        number
    }

    fn source(&mut self, of: &PullRequestId, side: Side, function: &FunctionId) -> SourceNumber {
        self.source_count += 1;
        let number = SourceNumber(self.source_count);
        self.sources.push(SourceAsk {
            number,
            of: of.clone(),
            side,
            function: function.clone(),
        });
        number
    }

    fn wants_less_motion(&self) -> bool {
        self.is_motion_reduced
    }
}

struct Shown {
    shell: Shell,
    notes: Notes,
}

pub struct Window {
    harness: Harness<'static, Shown>,
    is_the_gates_driver: bool,
}

pub fn window() -> Window {
    window_of(WINDOW)
}

pub fn window_of(size: [f32; 2]) -> Window {
    let render_state = create_render_state(
        default_wgpu_setup(),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let adapter = render_state.adapter.get_info();
    let harness = Harness::builder()
        .with_size(size)
        .with_step_dt(1.0 / 60.0)
        .renderer(WgpuTestRenderer::from_render_state(render_state))
        .with_context_setup(app::wire::set_up)
        .allow_missing_glyphs()
        .build_ui_state(
            |ui, shown: &mut Shown| {
                let all = ui.ctx().content_rect();
                ui.scope_builder(egui::UiBuilder::new().max_rect(all), |ui| {
                    ui.set_clip_rect(all);
                    shown.shell.show(ui, &mut shown.notes);
                });
            },
            Shown {
                shell: Shell::new(),
                notes: Notes {
                    asks: vec![],
                    of_panes: vec![],
                    maps: vec![],
                    saids: vec![],
                    said_count: 0,
                    sources: vec![],
                    source_count: 0,
                    commands: 0,
                    is_motion_reduced: true,
                },
            },
        );
    let mut window = Window {
        harness,
        is_the_gates_driver: adapter.name.starts_with("llvmpipe"),
    };
    window.harness.run();
    window
}

/// So many Commits, the newest first, such as `#130 Change 130`.
pub fn commits(count: u64) -> Vec<HistoryEntry> {
    let numbers = (100..100 + count).rev();
    numbers
        .map(|number| commit(number, &format!("Change {number} (#{number})")))
        .collect()
}

/// One whose id is made of this number.
pub fn commit(id: u64, subject: &str) -> HistoryEntry {
    let message = Message::read(subject.as_bytes());
    HistoryEntry {
        id: CommitId::new(&format!("{id:07}{}", "e".repeat(33))).unwrap(),
        title: message.title,
        number: message.number,
    }
}

/// A key that isn't up again would count as held down.
fn down_and_up(key: Key) -> [egui::Event; 2] {
    [true, false].map(|pressed| egui::Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    })
}

/// How it is called: a label by its text, anything else by its name.
fn name_of(node: &Node<'_>) -> Option<String> {
    node.accesskit_node().label().or(node.value())
}

impl Window {
    /// Answers with this on the Shell, and draws until all is still.
    pub fn answer(&mut self, answer: impl FnOnce(&mut Shell, &mut Notes)) {
        let shown = self.harness.state_mut();
        answer(&mut shown.shell, &mut shown.notes);
        self.harness.run();
    }

    /// What was asked for since the last time.
    pub fn asked(&mut self) -> Vec<Ask> {
        std::mem::take(&mut self.harness.state_mut().notes.asks)
    }

    /// Whose map it said is open since the last time.
    pub fn maps_told(&mut self) -> Vec<Option<(PullRequestId, BlockId)>> {
        std::mem::take(&mut self.harness.state_mut().notes.maps)
    }

    /// What it asked for of what is said since the last time.
    pub fn saids_asked(&mut self) -> Vec<SaidAsk> {
        std::mem::take(&mut self.harness.state_mut().notes.saids)
    }

    /// The code that it asked for since the last time.
    pub fn sources_asked(&mut self) -> Vec<SourceAsk> {
        std::mem::take(&mut self.harness.state_mut().notes.sources)
    }

    /// What the window has of what is said of the Function on the open map.
    pub fn said_on_map(&self) -> Option<Arc<SaidOfFunction>> {
        self.harness.state().shell.said_on_map().cloned()
    }

    /// What the panes asked for since the last time.
    pub fn panes_asked(&mut self) -> Vec<PaneAsk> {
        std::mem::take(&mut self.harness.state_mut().notes.of_panes)
    }

    /// Whether the Pull request of this name is on screen, with the focus on its Steps.
    pub fn is_on(&self, name: &str) -> bool {
        self.tells(&format!("PR {name}")) && self.focused().as_deref() == Some("Steps")
    }

    /// Where this part of the window is.
    pub fn part(&self, role: Role, name: &str) -> Rect {
        self.harness.get_by_role_and_label(role, name).rect()
    }

    /// Whether what this arrow of the diff stands for is open, whether or not the diff was led to it.
    pub fn is_open(&self, name: &str) -> bool {
        let mut buttons = self.harness.get_all_by_role(Role::Button);
        let is_it = |label: String| label.strip_suffix(SHOWN).unwrap_or(&label) == name;
        let arrow = buttons.find(|node| node.accesskit_node().label().is_some_and(is_it));
        arrow
            .unwrap()
            .accesskit_node()
            .data()
            .is_expanded()
            .unwrap()
    }

    pub fn is_whole_file(&self) -> bool {
        let name = "Whole file";
        let whole = self.harness.get_by_role_and_label(Role::CheckBox, name);
        whole.accesskit_node().toggled() == Some(egui::accesskit::Toggled::True)
    }

    /// Whether this is written anywhere in view.
    pub fn draws(&self, text: &str) -> bool {
        self.drawn().iter().any(|(drawn, ..)| drawn == text)
    }

    /// What the computer says about motion from now on.
    pub fn moves_less(&mut self, is_reduced: bool) {
        self.harness.state_mut().notes.is_motion_reduced = is_reduced;
    }

    /// The name of the thing whose floor the map says you are on.
    pub fn here(&self) -> String {
        let map = self.harness.get_by_role_and_label(Role::ListBox, "Map");
        let mut its = map.children_recursive();
        let told = its.find_map(|node| node.value()).unwrap();
        let last = told.rsplit(" › ").next().unwrap();
        last.trim_start_matches("You are in ").to_owned()
    }

    /// What is on that floor, in words.
    pub fn things(&self) -> Vec<String> {
        let map = self.harness.get_by_role_and_label(Role::ListBox, "Map");
        let its = map.children_recursive();
        its.filter_map(|node| node.accesskit_node().label())
            .collect()
    }

    /// What is written below the map, but for what the keys do.
    pub fn below(&self) -> Option<String> {
        let map = self.part(Role::ListBox, "Map");
        let nodes = self.harness.root().children_recursive();
        let mut labels = nodes.filter(|node| {
            let is_text = node.accesskit_node().role() == Role::Label;
            let at = is_text.then(|| node.rect().center());
            at.is_some_and(|at| map.x_range().contains(at.x) && at.y > map.max.y)
        });
        labels.next()?.value()
    }

    /// The thing on the floor you are on of which this is said.
    fn thing(&self, words: &str) -> Node<'_> {
        let map = self.harness.get_by_role_and_label(Role::ListBox, "Map");
        let mut its = map.children_recursive();
        let is_it = |label: String| label.contains(words);
        let found = its.find(|node| node.accesskit_node().label().is_some_and(is_it));
        found.unwrap_or_else(|| panic!("no {words} in {:?}", self.things()))
    }

    /// The middle of it.
    pub fn at_thing(&self, words: &str) -> egui::Pos2 {
        self.thing(words).rect().center()
    }

    /// Clicks on this thing of the floor you are on. Gives where that was.
    pub fn go_into(&mut self, words: &str) -> egui::Pos2 {
        let at = self.at_thing(words);
        self.click_at(at);
        self.wait();
        at
    }

    /// Goes with the arrows towards this thing of the floor until it is selected.
    pub fn select(&mut self, words: &str) {
        self.tab_to("Map");
        for _ in 0..12 {
            let Some(selected) = self.on_map() else {
                self.press(Key::ArrowDown);
                continue;
            };
            if selected.contains(words) {
                return;
            }
            let way = self.at_thing(words) - self.at_thing(&selected);
            // To the row first, and then along it.
            let across = [Key::ArrowLeft, Key::ArrowRight][usize::from(way.x > 0.0)];
            let along = [Key::ArrowUp, Key::ArrowDown][usize::from(way.y > 0.0)];
            let (first, second) = if way.y.abs() < 40.0 {
                (across, along)
            } else {
                (along, across)
            };
            self.press(first);
            if self.on_map() == Some(selected) {
                self.press(second);
            }
        }
        panic!("no arrow leads to {words}: {:?}", self.things());
    }

    /// What is written on the map, and where.
    pub fn written_on_map(&self) -> Vec<(String, Rect)> {
        let map = self.part(Role::ListBox, "Map");
        let drawn = self.drawn().into_iter();
        let its = drawn.map(|(text, at, _)| (text, at));
        its.filter(|(_, at)| map.contains(at.center())).collect()
    }

    /// Long enough for the next click not to be the second of a double click.
    pub fn wait(&mut self) {
        self.harness.run_steps(40);
    }

    /// Long enough for all that nothing moves for, and no longer: many presses in a row.
    pub fn settle(&mut self) {
        self.harness.run_steps(4);
    }

    /// Clicks here with the mouse, in one frame. Two in a row are a double click.
    pub fn click_at(&mut self, at: egui::Pos2) {
        let button = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let events = [egui::Event::PointerMoved(at), button(true), button(false)];
        self.harness.input_mut().events.extend(events);
        self.harness.step();
    }

    /// What the diff was last led to, by the words of its rows before that.
    pub fn marked(&self) -> Vec<String> {
        let nodes = self.harness.root().children_recursive();
        let names = nodes.filter_map(|node| node.accesskit_node().label().or(node.value()));
        let its = names.filter_map(|name| Some(name.strip_suffix(SHOWN)?.to_owned()));
        let mut its: Vec<_> = its.map(|name| without_lines(&name)).collect();
        its.dedup();
        its
    }

    /// The text at the top of what is scrolled in the diff, without the number of a line.
    pub fn at_the_top(&self) -> String {
        self.rows_at_the_top(1).swap_remove(0)
    }

    /// Where the list or the map ends, whichever is there.
    fn edge_of_the_diff(&self) -> f32 {
        let list = self.harness.query_by_role(Role::Tree);
        list.map_or_else(|| self.part(Role::ListBox, "Map"), |list| list.rect())
            .max
            .x
    }

    /// What the row under the buttons of the bar above the diff names, as drawn.
    pub fn named(&self) -> Option<String> {
        let buttons = self.button("Next change").rect();
        let left = self.edge_of_the_diff();
        let row = buttons.max.y + 4.0..buttons.max.y + 26.0;
        let mut drawn = self.drawn().into_iter();
        let is_it = |at: &Rect| at.min.x >= left && row.contains(&at.center().y);
        drawn.find(|(_, at, _)| is_it(at)).map(|(text, _, _)| text)
    }

    /// Where that is.
    pub fn top_of_the_diff(&self) -> f32 {
        let name = "Whole file";
        let whole = self.harness.get_by_role_and_label(Role::CheckBox, name);
        whole.rect().max.y + 26.0 + 12.0
    }

    /// All the texts of so many rows there. A line of code is in several of them.
    pub fn rows_at_the_top(&self, count: u8) -> Vec<String> {
        let below = self.top_of_the_diff();
        let left = self.edge_of_the_diff();
        let row_of = |at: &Rect| ((at.center().y - below) / 18.0).floor();
        let drawn = self.drawn();
        let its = drawn.iter().filter(|(text, at, _)| {
            let is_text = text.parse::<u32>().is_err() && !["", "-", "+"].contains(&text.as_str());
            is_text && at.min.x >= left && row_of(at) < f32::from(count) && row_of(at) >= 0.0
        });
        let mut its: Vec<_> = its.collect();
        its.sort_by(|(_, a, _), (_, b, _)| {
            let rows = row_of(a).total_cmp(&row_of(b));
            rows.then(a.min.x.total_cmp(&b.min.x))
        });
        its.into_iter().map(|(text, _, _)| text.clone()).collect()
    }

    /// Whether there is one with this role and name.
    pub fn has(&self, role: Role, name: &str) -> bool {
        !self.places(role, name).is_empty()
    }

    /// Where those with this role and name are.
    pub fn places(&self, role: Role, name: &str) -> Vec<Rect> {
        let nodes = self.harness.query_all_by_role(role);
        let is_it = |node: &Node<'_>| name_of(node).as_deref() == Some(name);
        nodes.filter(is_it).map(|node| node.rect()).collect()
    }

    /// The names of those with this role.
    pub fn names(&self, role: Role) -> Vec<String> {
        let nodes = self.harness.query_all_by_role(role);
        nodes.filter_map(|node| name_of(&node)).collect()
    }

    /// Whether the button is on, if it is one that can be.
    pub fn toggled(&self, button: &str) -> Option<egui::accesskit::Toggled> {
        self.button(button).accesskit_node().toggled()
    }

    /// Whether what folds is open, if it is something that folds.
    pub fn expanded(&self, button: &str) -> Option<bool> {
        let button = self.button(button);
        button.accesskit_node().data().is_expanded()
    }

    pub fn is_disabled(&self, button: &str) -> bool {
        self.button(button).accesskit_node().is_disabled()
    }

    /// Whether a reader hears of the text of this name that it is dimmed.
    pub fn is_dimmed(&self, text: &str) -> bool {
        let node = self.harness.get_by_role_and_label(Role::Label, text);
        node.accesskit_node().is_disabled()
    }

    /// Gives the first button of this name the focus.
    pub fn focus(&mut self, button: &str) {
        let mut its = self.harness.query_all_by_role(Role::Button);
        let button = its.find(|node| name_of(node).as_deref() == Some(button));
        button.unwrap().focus();
        drop(its);
        self.harness.run();
    }

    /// Gives the view of the description the focus.
    pub fn focus_view(&mut self) {
        let view = self
            .harness
            .get_by_role_and_label(Role::Group, "About this pull request");
        view.focus();
        self.harness.run();
    }

    /// What has the focus, with its role.
    pub fn focused_role(&self) -> Option<(Role, String)> {
        let mut nodes = self.harness.root().children_recursive();
        let focused = nodes.find(|node| node.is_focused())?;
        Some((focused.accesskit_node().role(), name_of(&focused)?))
    }

    /// The colour of the shape that fills this place.
    pub fn fill_at(&self, place: Rect) -> Option<Color32> {
        let shapes = self.harness.output().shapes.iter();
        let mut fills = shapes.filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(rect) if rect.rect == place => Some(rect.fill),
            _ => None,
        });
        fills.next()
    }

    /// Where this is drawn, whole or without its end, and whether that is missing.
    pub fn drawn_with(&self, text: &str) -> Vec<(Rect, bool)> {
        let its = self
            .galleys()
            .into_iter()
            .filter(|(_, galley)| galley.text() == text);
        its.map(|(place, galley)| (place, galley.elided)).collect()
    }

    pub fn shapes(&self) -> Vec<egui::Shape> {
        let shapes = self.harness.output().shapes.iter();
        shapes.map(|clipped| clipped.shape.clone()).collect()
    }

    /// How much is drawn, in view or not.
    pub fn count_shapes(&self) -> usize {
        self.harness.output().shapes.len()
    }

    /// Every text that is drawn, as egui has it laid out.
    pub fn galleys(&self) -> Vec<(Rect, std::sync::Arc<egui::Galley>)> {
        let shapes = self.harness.output().shapes.iter();
        let text = shapes.filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) => {
                let place = text.galley.rect.translate(text.pos.to_vec2());
                Some((place, text.galley.clone()))
            }
            _ => None,
        });
        text.collect()
    }

    /// One frame with these.
    pub fn frame(&mut self, events: impl IntoIterator<Item = egui::Event>) {
        self.harness.input_mut().events.extend(events);
        self.harness.step();
    }

    /// Draws until all is still.
    pub fn run(&mut self) {
        self.harness.run();
    }

    /// Answers with this on the Shell, and draws nothing yet.
    pub fn answer_undrawn(&mut self, answer: impl FnOnce(&mut Shell, &mut Notes)) {
        let shown = self.harness.state_mut();
        answer(&mut shown.shell, &mut shown.notes);
    }

    /// The thing that is selected on the map.
    pub fn on_map(&self) -> Option<String> {
        let map = self.harness.get_by_role_and_label(Role::ListBox, "Map");
        let mut items = map.children_recursive();
        let is_selected = |node: &Node<'_>| node.accesskit_node().is_selected() == Some(true);
        items.find(is_selected)?.accesskit_node().label()
    }

    /// The same, if it is one thing.
    pub fn asked_one(&mut self) -> Ask {
        let mut asked = self.asked();
        let one = asked.pop().unwrap();
        assert_eq!(asked, []);
        one
    }

    /// Chooses this folder, which is then being opened.
    pub fn choose(&mut self, folder: &str) -> Asked {
        self.answer(|shell, ask| shell.chosen(Ok(Some(folder.into())), ask));
        let Ask::Repository(asked, path) = self.asked_one() else {
            panic!("it is not opened");
        };
        assert_eq!(path, Path::new(folder));
        asked
    }

    /// The same on a screen from which it leads to the list, which is read again.
    pub fn choose_while_there(&mut self, folder: &str) -> Asked {
        self.answer(|shell, ask| shell.chosen(Ok(Some(folder.into())), ask));
        match self.asked().pop() {
            Some(Ask::Repository(asked, _)) => asked,
            other => panic!("{other:?}"),
        }
    }

    /// Presses Tab until this has the focus.
    pub fn tab_to(&mut self, name: &str) {
        for _ in 0..30 {
            if self.focused().as_deref() == Some(name) {
                return;
            }
            self.press(Key::Tab);
        }
        panic!("{name} never has the focus");
    }

    /// It has opened, or not.
    pub fn repository(&mut self, asked: Asked, folder: &str, how: Result<(), OpenRepositoryError>) {
        self.answer(|shell, ask| shell.repository_opened(asked, Path::new(folder), how, ask));
    }

    /// The number of the one list that was asked for.
    pub fn list_asked(&mut self) -> Asked {
        match self.asked_one() {
            Ask::History(asked) => asked,
            other => panic!("{other:?}"),
        }
    }

    pub fn list(&mut self, asked: Asked, commits: Result<Vec<HistoryEntry>, CommitsError>) {
        self.answer(|shell, _| shell.listed(asked, commits));
    }

    /// Opens the selected Commit, which is then being opened.
    pub fn open_row(&mut self, name: &str) -> Asked {
        self.click_row(name);
        self.is_opening()
    }

    /// The number of the Pull request that was asked for last.
    pub fn is_opening(&mut self) -> Asked {
        match self.asked().pop() {
            Some(Ask::PullRequest(asked, _)) => asked,
            other => panic!("{other:?}"),
        }
    }

    /// The Pull request has opened, or not.
    pub fn pull_request(
        &mut self,
        asked: Asked,
        how: Result<PullRequestState, OpenPullRequestError>,
    ) {
        self.answer(|shell, ask| shell.pull_request_opened(asked, how, ask));
    }

    /// Types this in the field, in place of what is there, and presses Return.
    pub fn find(&mut self, text: &str) -> Asked {
        self.type_in(text);
        self.press(Key::Enter);
        match self.asked().pop() {
            Some(Ask::Find(asked, _)) => asked,
            other => panic!("{other:?}"),
        }
    }

    pub fn type_in(&mut self, text: &str) {
        self.field().focus();
        self.harness.run();
        self.press_with(Modifiers::COMMAND, Key::A);
        self.press(Key::Backspace);
        self.field().type_text(text);
        self.harness.run();
    }

    pub fn field(&self) -> Node<'_> {
        self.harness.get_by_role(Role::TextInput)
    }

    /// What is in the field.
    pub fn typed(&self) -> String {
        self.field().value().unwrap()
    }

    /// The Commit was found, or not.
    pub fn found(&mut self, asked: Asked, how: Result<CommitId, CommitsError>) {
        self.answer(|shell, ask| shell.found(asked, how, ask));
    }

    /// A window with this list of `/code/polyphony`.
    pub fn with(commits: Vec<HistoryEntry>) -> Self {
        let mut window = window();
        window.open_with(commits);
        window
    }

    pub fn open_with(&mut self, commits: Vec<HistoryEntry>) {
        let asked = self.choose("/code/polyphony");
        self.repository(asked, "/code/polyphony", Ok(()));
        let asked = self.list_asked();
        self.list(asked, Ok(commits));
    }

    pub fn press(&mut self, key: Key) {
        self.harness.key_press(key);
        self.harness.run();
    }

    /// Presses it in one frame, with more to come.
    pub fn press_without_waiting(&mut self, key: Key) {
        self.frame(down_and_up(key));
    }

    /// Whether the next frame comes by itself, without anything that you do.
    pub fn is_drawn_again(&self) -> bool {
        let viewports = &self.harness.output().viewport_output;
        viewports.values().all(|its| its.repaint_delay.is_zero())
    }

    /// Presses these in one frame, as in a window that is slow.
    pub fn press_at_once(&mut self, keys: &[Key]) {
        let events = keys.iter().flat_map(|key| down_and_up(*key));
        self.harness.input_mut().events.extend(events);
        self.harness.run();
    }

    /// Holds this key down for so many frames after the first.
    pub fn hold(&mut self, key: Key, frames: usize) {
        for frame in 0..=frames {
            self.harness.input_mut().events.push(egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: frame > 0,
                modifiers: Modifiers::NONE,
            });
            self.harness.step();
        }
        self.harness.key_up(key);
        self.harness.run();
    }

    pub fn press_with(&mut self, modifiers: Modifiers, key: Key) {
        self.harness.key_press_modifiers(modifiers, key);
        self.harness.run();
    }

    pub fn click(&mut self, name: &str) {
        self.button(name).click();
        self.harness.run();
    }

    /// Where the button for the map of this Function is, in its row of the list and of the diff, as
    /// far as they are there.
    pub fn map_buttons(&self, name: &str) -> Vec<Rect> {
        let mut places = self.places(Role::Button, &format!("Open the map of {name}"));
        places.sort_by(|a, b| a.min.x.total_cmp(&b.min.x));
        places
    }

    /// Presses the one in the list.
    pub fn open_map(&mut self, name: &str) {
        let list = self.part(Role::Tree, super::open::LIST);
        let its = self.map_buttons(name).into_iter();
        let mut its = its.filter(|at| list.contains_rect(*at));
        let at = its.next().unwrap_or_else(|| panic!("no button for {name}"));
        self.press_at(at.center());
    }

    /// Presses the one in the diff.
    pub fn open_map_in_diff(&mut self, name: &str) {
        let diff = self.edge_of_the_diff();
        let mut its = self.map_buttons(name).into_iter();
        let at = its.find(|at| at.min.x >= diff);
        self.press_at(
            at.unwrap_or_else(|| panic!("no button for {name}"))
                .center(),
        );
    }

    /// Presses the last one as a reader does, in view or not.
    pub fn press_map_button(&mut self, name: &str) {
        let name = format!("Open the map of {name}");
        let its = self.harness.get_all_by_role_and_label(Role::Button, &name);
        its.last().unwrap().click_accesskit();
        self.harness.run();
    }

    /// Clicks here, not as the second click of any.
    pub fn press_at(&mut self, at: egui::Pos2) {
        self.wait();
        self.click_at(at);
        self.wait();
    }

    pub fn button<'a>(&'a self, name: &'a str) -> Node<'a> {
        self.harness.get_by_role_and_label(Role::Button, name)
    }

    /// The names of all buttons.
    pub fn buttons(&self) -> Vec<String> {
        let buttons = self.harness.query_all_by_role(Role::Button);
        buttons
            .map(|node| node.accesskit_node().label().unwrap())
            .collect()
    }

    /// How much larger everything is than it would be.
    pub fn zoom(&self) -> f32 {
        self.harness.ctx.zoom_factor()
    }

    /// Every button is in the window, with none over another. Gives how many there are.
    pub fn assert_buttons_whole(&self) -> usize {
        let buttons = self.harness.query_all_by_role(Role::Button);
        // This one is at the end of what scrolls.
        let is_fixed = |button: &Node<'_>| {
            button.accesskit_node().label().as_deref() != Some("Copy the message")
        };
        let places = buttons.filter(is_fixed).map(|button| button.rect());
        let places: Vec<_> = places.collect();
        let window = self.harness.ctx.content_rect();
        for (at, place) in places.iter().enumerate() {
            assert!(
                window.contains_rect(*place),
                "{place} of {:?}",
                self.buttons()
            );
            let mut others = places[at + 1..].iter();
            assert!(!others.any(|other| other.intersects(*place)), "{place}");
        }
        places.len()
    }

    /// Clicks a row of the list.
    pub fn click_row(&mut self, name: &str) {
        self.harness
            .get_by_role_and_label(Role::ListBoxOption, name)
            .click();
        self.harness.run();
    }

    /// The list of the problems, if it is there.
    pub fn problems(&self) -> Vec<String> {
        let rows = self.harness.query_all_by_role(Role::ListItem);
        rows.map(|row| row.accesskit_node().label().unwrap())
            .collect()
    }

    /// The rows of the list, all of them.
    pub fn rows(&self) -> Vec<String> {
        let rows = self.harness.query_all_by_role(Role::ListBoxOption);
        rows.map(|row| row.accesskit_node().label().unwrap())
            .collect()
    }

    fn touched(&self) -> Vec<Node<'_>> {
        self.harness.get_all_by_role(Role::TreeItem).collect()
    }

    /// The rows of the list of what was touched, as a reader hears them.
    pub fn touched_rows(&self) -> Vec<String> {
        let rows = self.touched().into_iter();
        rows.map(|row| row.accesskit_node().label().unwrap())
            .collect()
    }

    /// Presses the first row of that list that is told so at its start, with the pointer.
    pub fn press_touched(&mut self, start: &str) {
        let is_it = |row: &Node<'_>| row.accesskit_node().label().unwrap().starts_with(start);
        let row = self.touched().into_iter().find(is_it);
        let at = row.unwrap_or_else(|| panic!("no {start}")).rect().center();
        self.wait();
        self.click_at(at);
        self.run();
    }

    /// The row that is selected in that list.
    pub fn touched_selected(&self) -> Option<String> {
        let is_selected = |row: &Node<'_>| row.accesskit_node().is_selected() == Some(true);
        let row = self.touched().into_iter().find(is_selected)?;
        row.accesskit_node().label()
    }

    /// The row that has the mark in that list.
    pub fn touched_marked(&self) -> Option<String> {
        let list = self.harness.query_by_role(Role::Tree)?.rect();
        let shapes = self.harness.output().shapes.iter();
        let mut bars = shapes.filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(rect) if rect.rect.width() == 3.0 => Some(rect.rect),
            _ => None,
        });
        let bar = bars.find(|bar| list.x_range().contains(bar.min.x))?;
        let mut rows = self.touched().into_iter();
        let row = rows.find(|row| row.rect().y_range().contains(bar.center().y))?;
        row.accesskit_node().label()
    }

    /// The one that is selected, and whether all of it is in view.
    pub fn selected(&self) -> (String, bool) {
        let rows = self.harness.get_all_by_role(Role::ListBoxOption);
        let is_selected = |row: &Node<'_>| row.accesskit_node().is_selected() == Some(true);
        let selected: Vec<_> = rows.filter(is_selected).collect();
        assert_eq!(selected.len(), 1);
        let list = self.harness.get_by_role(Role::ListBox).rect().expand(0.5);
        let name = selected[0].accesskit_node().label().unwrap();
        (name, list.contains_rect(selected[0].rect()))
    }

    /// Every label in the accessibility tree, but for rows and buttons.
    pub fn told(&self) -> Vec<String> {
        let nodes = self.harness.root().children_recursive();
        let labels = nodes.filter(|node| node.accesskit_node().role() == Role::Label);
        labels.filter_map(|node| node.value()).collect()
    }

    /// How many texts there are for a screen reader that say nothing.
    pub fn count_silent(&self) -> usize {
        let nodes = self.harness.root().children_recursive();
        let labels = nodes.filter(|node| node.accesskit_node().role() == Role::Label);
        labels.filter(|node| name_of(node).is_none()).count()
    }

    pub fn tells(&self, text: &str) -> bool {
        self.told().iter().any(|told| told == text)
    }

    /// Whether a screen reader says this by itself.
    pub fn is_said_aloud(&self, text: &str) -> bool {
        let mut nodes = self.harness.root().children_recursive();
        let node = nodes.find(|node| node.value().as_deref() == Some(text));
        node.unwrap().accesskit_node().live() == egui::accesskit::Live::Polite
    }

    /// Every text that is drawn, with its place and the part of the window it can be seen in.
    pub fn drawn(&self) -> Vec<(String, Rect, Rect)> {
        let shapes = self.harness.output().shapes.iter();
        let text = shapes.filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) => {
                let place = text.galley.rect.translate(text.pos.to_vec2());
                Some((text.galley.text().to_owned(), place, clipped.clip_rect))
            }
            _ => None,
        });
        text.collect()
    }

    /// Where this is drawn.
    pub fn place_of(&self, text: &str) -> Rect {
        let drawn = self.drawn();
        let found = drawn.iter().find(|(drawn, ..)| drawn == text);
        found
            .unwrap_or_else(|| panic!("{text} is not in {drawn:?}"))
            .1
    }

    /// Whether the text that starts so is drawn without its end.
    pub fn is_cut(&self, start: &str) -> bool {
        let shapes = self.harness.output().shapes.iter();
        let mut cut = shapes.filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(drawn) if drawn.galley.text().starts_with(start) => {
                Some(drawn.galley.elided)
            }
            _ => None,
        });
        cut.next().unwrap()
    }

    /// The colour it is drawn in.
    pub fn color_of(&self, text: &str) -> Color32 {
        let shapes = self.harness.output().shapes.iter();
        let mut colors = shapes.filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(drawn) if drawn.galley.text() == text => {
                Some(drawn.galley.job.sections[0].format.color)
            }
            _ => None,
        });
        colors.next().unwrap()
    }

    /// Turns the wheel over the rows, so that they go up by this.
    pub fn scroll_rows(&mut self, by: f32) {
        let at = self.harness.get_by_role(Role::ListBox).rect().center();
        self.wheel(at, by);
    }

    /// Turns the wheel here, so that what is there goes up by this.
    pub fn wheel(&mut self, at: egui::Pos2, by: f32) {
        self.harness.hover_at(at);
        self.harness.run();
        self.harness.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -by),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: Modifiers::NONE,
        });
        // egui spreads the wheel over some frames.
        self.harness.run_steps(30);
    }

    /// Makes the window this large.
    pub fn resize(&mut self, size: [f32; 2]) {
        self.harness.set_size(size.into());
        self.harness.run();
    }

    /// The name of what has the focus.
    pub fn focused(&self) -> Option<String> {
        let mut nodes = self.harness.root().children_recursive();
        let focused = nodes.find(|node| node.is_focused())?;
        // In a list that has the focus it is on the current row for whoever can't see it, or on the text
        // that says where you are on the map.
        let role = focused.accesskit_node().role();
        if role == Role::TreeItem {
            let mut around = std::iter::successors(focused.parent(), NodeT::parent);
            let list = around.find(|node| node.accesskit_node().role() == Role::Tree);
            return list?.accesskit_node().label();
        }
        if matches!(role, Role::ListBoxOption | Role::Label) {
            let mut around = std::iter::successors(focused.parent(), NodeT::parent);
            let list = around.find(|node| node.accesskit_node().role() == Role::ListBox);
            return list?.accesskit_node().label();
        }
        if focused.accesskit_node().role() == Role::TextInput {
            return Some(FIELD.to_owned());
        }
        focused.accesskit_node().label()
    }

    /// The row that a screen reader is told of while the list has the focus.
    pub fn focused_row(&self) -> Option<String> {
        let mut nodes = self.harness.root().children_recursive();
        let focused = nodes.find(|node| node.is_focused())?;
        let focused = focused.accesskit_node();
        (focused.role() == Role::ListBoxOption).then(|| focused.label())?
    }

    /// Whether the line around what has the focus is drawn, all of it in the window.
    pub fn has_a_ring(&self) -> bool {
        let shapes = self.harness.output().shapes.iter();
        let mut rings = shapes.filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(rect) if rect.stroke == Stroke::new(2.0, look::TEXT) => {
                Some(clipped.clip_rect.contains_rect(rect.rect.expand(2.0)))
            }
            _ => None,
        });
        rings.next() == Some(true) && rings.next().is_none()
    }

    /// Compares every pixel with the stored image, like the tests of the map do. What was drawn
    /// is left in the folder for that, since the gate can't write into the checkout.
    pub fn assert_matches_stored(&mut self, name: &str) {
        self.harness.remove_cursor();
        self.harness.run();
        let drawn = self.picture();
        let left = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("shell-{name}.png"));
        drawn.save(&left).unwrap();
        if !self.is_the_gates_driver {
            assert!(
                std::env::var_os("ORRERY_IN_GATE").is_none(),
                "the gate has another driver, so {name} can't be compared"
            );
            println!("{name}: not compared, since this is not the gate's driver");
            return;
        }
        let stored = Path::new("tests/snapshots/shell").join(format!("{name}.png"));
        let stored = image::open(&stored)
            .expect("there is a stored image")
            .to_rgba8();
        assert_eq!(drawn.dimensions(), stored.dimensions(), "{name}");
        let pairs = drawn.pixels().zip(stored.pixels());
        let off = pairs.filter(|(a, b)| a != b).count();
        assert_eq!(off, 0, "{name}: pixels differ. Drawn: {}", left.display());
    }

    fn picture(&mut self) -> RgbaImage {
        self.harness.render().unwrap()
    }
}
