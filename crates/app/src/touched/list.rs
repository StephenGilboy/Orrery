//! The list as it is used: what is selected, where it is scrolled, and its keys and clicks.

use std::sync::Arc;

use egui::accesskit::{Action, Role};
use egui::{
    EventFilter, Id, Key as Pressable, Rect, Response, Sense, Tooltip, Ui, UiBuilder, WidgetInfo,
};
use service::steps::StepNumber;
use service::touched::{BlockId, Touched};

use super::draw::{self, Fitted, Fonts, HIGH};
use super::opened::Opened;
use super::rows::{Key, Row, Rows, Thing, rows, way_to};
use super::words;
use crate::look;
use crate::panels::draw::{focus_ring_at, is_typed};
use crate::panels::keys;
use crate::panels::scroll::Scroll;

/// What the diff was led to: a change or a File, and that File. The change can be a Function that
/// has no row, such as one in a File of tests.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LedTo {
    /// The change, or the File.
    pub change: BlockId,
    /// The File that it is in.
    pub file: BlockId,
}

/// What was asked for in the list. Each is a File or a Function.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Pressed {
    /// One of another Step was pressed, which leads nowhere yet.
    pub selected: Option<BlockId>,
    /// One of the current Step was pressed: its lines are wanted, open.
    pub opened: Option<BlockId>,
    /// The Step of this one is wanted, and its lines.
    pub goes_to: Option<BlockId>,
    /// The map of this Function is wanted.
    pub map_of: Option<BlockId>,
}

/// The list of what one Pull request touched.
pub struct List {
    touched: Arc<Touched>,
    step: StepNumber,
    opened: Opened,
    /// What there is now with that open.
    rows: Rows,
    selected: Option<Key>,
    led_to: Option<LedTo>,
    /// The place of the row of that, or of the nearest one around it.
    marked: Option<usize>,
    scroll: Scroll,
    /// Whether the rows of the Step are to come into view.
    is_step_due: bool,
    /// Whether the selected row is, after that.
    is_selected_due: bool,
    takes_focus: bool,
    /// The buttons in the selected row that were there in the last frame.
    buttons: Vec<Id>,
    /// Whether one of them had the focus in the last frame.
    is_on_button: bool,
    /// Whether a key selected the row, and the focus stayed since.
    is_by_key: bool,
    /// Whether Escape is still down that led here.
    is_escape_down: bool,
    fonts: Fonts,
    /// How the rows fit, or how those before them did.
    fitted: Option<Fitted>,
    /// Whether there are other rows since that was made.
    are_new: bool,
}

/// What a hand did in one frame.
enum Act {
    Press(Key),
    Set(Key, bool),
    GoTo(BlockId),
    Map(BlockId),
}

impl List {
    /// The list with the rows of this Step open, and nothing selected.
    pub fn new(touched: Arc<Touched>, step: StepNumber) -> Self {
        let opened = Opened::default();
        Self {
            rows: rows(&touched, step, &opened),
            touched,
            step,
            opened,
            selected: None,
            led_to: None,
            marked: None,
            scroll: Scroll::default(),
            is_step_due: true,
            is_selected_due: false,
            takes_focus: false,
            buttons: vec![],
            is_on_button: false,
            is_by_key: false,
            is_escape_down: false,
            fonts: Fonts::new(),
            fitted: None,
            are_new: true,
        }
    }

    /// Makes this Step the current one. Its rows open and come into view, and those that only the
    /// one before had opened close.
    pub fn go_to(&mut self, step: StepNumber) {
        if step == self.step {
            return;
        }
        self.step = step;
        self.opened.come_to(&self.touched, step);
        self.is_step_due = true;
        self.make_rows();
        // Such as the one that you went to this Step from.
        let selected = self.selected.as_ref().and_then(|key| self.thing(key));
        self.is_selected_due = selected.is_some_and(|thing| thing.is_of_the_step);
    }

    /// Marks the row of what the diff was led to, or none.
    pub fn mark(&mut self, led_to: Option<&LedTo>) {
        if self.led_to.as_ref() != led_to {
            self.led_to = led_to.cloned();
            self.marked = self.place_of_led();
        }
    }

    /// Selects the row of this and brings it into view, with what is around it open. If it has none,
    /// it is the nearest one around it.
    ///
    /// It is for what the current Step has. Of another one it forgets that you opened the rows
    /// around this, so they close and the nearest one that is left is selected.
    pub fn reveal(&mut self, led_to: &LedTo) {
        let way = self.way_of(led_to);
        // What is around it is of the Step, and so it is open unless you closed it.
        self.opened.forget(way.iter().skip(1));
        self.make_rows();
        if let Some(nearest) = self.rows.first_of(&way) {
            self.selected = Some(nearest.clone());
            self.is_selected_due = true;
        }
    }

    /// Selects the row of the Function whose map was there and brings it into view (D-199). What is
    /// closed around it opens, and nothing else changes. Without a row it is the nearest one.
    pub fn come_back_to(&mut self, was: &LedTo) {
        let way = self.way_of(was);
        for around in way.iter().rev() {
            if self
                .thing(around)
                .is_some_and(|it| it.is_open == Some(false))
            {
                self.set(around.clone(), true);
            }
        }
        if let Some(nearest) = self.rows.first_of(&way) {
            self.selected = Some(nearest.clone());
            self.is_selected_due = true;
        }
        self.is_by_key = false;
        self.is_escape_down = true;
        self.takes_focus = true;
    }

    /// Takes the focus when it is drawn next.
    pub fn take_the_focus(&mut self) {
        self.takes_focus = true;
    }

    fn way_of(&self, led_to: &LedTo) -> Vec<Key> {
        let way = |key| way_to(&self.touched, self.step, &key);
        let of_function = way(Key::Function(led_to.change.clone()));
        if of_function.is_empty() {
            way(Key::File(led_to.file.clone()))
        } else {
            of_function
        }
    }

    fn place_of_led(&self) -> Option<usize> {
        let way = self.way_of(self.led_to.as_ref()?);
        self.rows.place(self.rows.first_of(&way)?)
    }

    /// Makes them anew. If the selected one is gone, the nearest one around it is selected.
    fn make_rows(&mut self) {
        self.rows = rows(&self.touched, self.step, &self.opened);
        self.are_new = true;
        if let Some(selected) = &self.selected {
            let way = way_to(&self.touched, self.step, selected);
            self.selected = self.rows.first_of(&way).cloned();
        }
        self.marked = self.place_of_led();
    }

    fn set(&mut self, key: Key, is_open: bool) {
        self.opened.set(key, is_open);
        self.make_rows();
    }

    fn place(&self) -> Option<usize> {
        self.rows.place(self.selected.as_ref()?)
    }

    fn thing(&self, key: &Key) -> Option<&Thing> {
        match self.rows.all.get(self.rows.place(key)?)? {
            Row::Thing(thing) => Some(thing),
            _ => None,
        }
    }

    /// Draws the list in all the room there is, and takes its keys and clicks.
    pub fn show(&mut self, ui: &mut Ui) -> Pressed {
        let (room, pane) = ui.allocate_exact_size(ui.available_size(), Sense::CLICK);
        ui.painter().rect_filled(room, 0, look::PANE);
        let mut ui = ui.new_child(UiBuilder::new().max_rect(room));
        crate::panels::draw::set_up(&mut ui);
        let id = Id::unique("what was touched");
        let mut pressed = Pressed::default();
        let (on_rows, on_keys) = draw::above_keys(room);
        self.take_keys(&ui, id, on_rows.height(), &mut pressed);
        let list = ui.interact(on_rows, id, Sense::focusable_noninteractive());
        list.widget_info(|| WidgetInfo::labeled(Role::Tree, true, words::TITLE));
        let width = on_rows.width();
        let before = self
            .fitted
            .take_if(|it| self.are_new || !it.fits(&ui, width));
        if self.fitted.is_none() {
            self.fitted = Some(Fitted::new(
                &ui,
                &mut self.fonts,
                (&self.touched, &self.rows),
                width,
                before.filter(|it| it.fits(&ui, width)),
            ));
            self.are_new = false;
        }
        self.scroll_to_what_is_due(on_rows.height());
        let mut acts = Vec::new();
        // Before they are drawn: that of a row that isn't selected any more gives the focus away.
        let had_focus = has_one_the_focus(&ui, &self.buttons);
        let buttons = self.show_rows(&mut ui, on_rows, &list, &mut acts);
        self.is_by_key &= acts.is_empty();
        for act in acts {
            self.act(act, &mut pressed);
        }

        let has_focus = has_one_the_focus(&ui, &buttons);
        let is_lost = !has_focus && had_focus;
        // Who gets to a button by the keys sees what Return would press.
        if has_focus && !self.is_on_button {
            self.is_selected_due = true;
        }
        self.is_on_button = has_focus;
        self.buttons = buttons;
        // Not before the keys were taken, or the one that pressed a button would be one of the
        // list's too.
        if std::mem::take(&mut self.takes_focus) || pane.clicked() || is_lost {
            list.request_focus();
            ui.ctx().request_repaint();
        }
        draw::keys(&ui, id.with("keys"), on_keys);
        focus_ring_at(&ui, &list, on_rows.shrink(3.0));
        self.is_by_key &= ui.memory(|memory| memory.has_focus(id));
        self.show_whole(&ui, &list);
        self.holds_escape(&ui, &list);
        pressed
    }

    fn scroll_to_what_is_due(&mut self, height: f32) {
        let Some(fitted) = &self.fitted else {
            return;
        };
        self.scroll.fit(fitted.height(), height);
        if std::mem::take(&mut self.is_step_due)
            && let Some(its) = self.rows.of_the_step()
        {
            let end = fitted.of(its.end - 1).max;
            let above = its.start.checked_sub(1);
            // With the heading of its folder, if there is room.
            let above = above.filter(|above| {
                let is_heading = matches!(self.rows.all.get(*above), Some(Row::Heading(_)));
                is_heading && end - fitted.of(*above).min <= height
            });
            let first = above.unwrap_or(its.start);
            self.scroll.go_to(fitted.of(first).min);
        }
        if std::mem::take(&mut self.is_selected_due)
            && let Some(place) = self.place()
        {
            let its = fitted.of(place);
            if its.min < self.scroll.at() {
                self.scroll.go_to(its.min);
            } else if its.max > self.scroll.at() + height {
                self.scroll.go_to(its.max - height);
            }
        }
    }

    /// Draws those in view and tells a reader of all. Gives the button of the selected one.
    fn show_rows(
        &mut self,
        ui: &mut Ui,
        room: Rect,
        list: &Response,
        acts: &mut Vec<Act>,
    ) -> Vec<Id> {
        let Self {
            touched,
            rows,
            selected,
            marked,
            scroll,
            fonts,
            fitted,
            ..
        } = self;
        let Some(fitted) = fitted.as_mut() else {
            return vec![];
        };
        let builder = UiBuilder::new().max_rect(room);
        let mut inside = ui.new_child(builder.accessibility_parent(list.id));
        let area = scroll.area(&mut inside, "touched");
        let output = area.show_viewport(&mut inside, |ui, view| {
            ui.set_height(fitted.height());
            let top = ui.min_rect().min.y;
            let mut buttons = vec![];
            for (at, row) in rows.all.iter().enumerate() {
                let its = fitted.of(at);
                let place = Rect::from_x_y_ranges(room.x_range(), top + its.min..=top + its.max);
                let is_in_view = its.max > view.min.y && its.min < view.max.y;
                let is_selected = row.key().is_some_and(|key| selected.as_ref() == Some(key));
                if is_in_view {
                    let marks = draw::Marks {
                        is_selected,
                        is_led_to: *marked == Some(at),
                    };
                    fitted.draw(ui, (fonts, touched), (at, row), place, marks);
                }
                let Row::Thing(thing) = row else {
                    let id = list.id.with(("text", at));
                    let line = draw::tell_text(ui, id, place, || fitted.told(touched, (at, row)));
                    if fitted.is_cut(at) {
                        let whole = row.whole(touched);
                        line.on_hover_ui_at_pointer(|ui| draw::whole(ui, fonts, &whole));
                    }
                    continue;
                };
                let mut response = ui.interact(place, list.id.with(&thing.key), Sense::CLICK);
                if fitted.is_cut(at) {
                    let whole = words::whole(thing);
                    response = response.on_hover_ui_at_pointer(|ui| draw::whole(ui, fonts, &whole));
                }
                let both = (list, &response);
                draw::tell(ui, both, (thing, is_selected), || {
                    fitted.told(touched, (at, row))
                });
                acts.extend(act_on(ui, &response, thing));
                if is_selected && let Some(step) = thing.elsewhere {
                    let id = list.id.with("go to the step");
                    let (id, is_pressed) = draw::button(ui, id, place, (step, &thing.key));
                    buttons.push(id);
                    if is_pressed && let Key::File(id) | Key::Function(id) = &thing.key {
                        acts.push(Act::GoTo(id.clone()));
                    }
                }
                if (is_selected || is_in_view)
                    && let Key::Function(function) = &thing.key
                {
                    // Known by its Function, so that a press never ends on that of another.
                    let id = response.id.with("map");
                    let its = (&*thing.name, is_selected);
                    let (button, is_pressed) = draw::to_map(ui, id, place, its);
                    if is_selected {
                        buttons.push(button);
                    }
                    if is_pressed {
                        acts.push(Act::Map(function.clone()));
                    }
                }
            }
            buttons
        });
        scroll.drawn(&output);
        output.inner
    }

    fn act(&mut self, act: Act, pressed: &mut Pressed) {
        match act {
            Act::Press(key) => self.press(&key, pressed),
            Act::Set(key, is_open) => {
                self.selected = Some(key.clone());
                self.set(key, is_open);
                self.takes_focus = true;
            }
            Act::GoTo(id) => {
                pressed.goes_to = Some(id);
                self.takes_focus = true;
            }
            Act::Map(id) => {
                self.selected = Some(Key::Function(id.clone()));
                pressed.map_of = Some(id);
            }
        }
    }

    /// Does what a click on this row does.
    fn press(&mut self, key: &Key, pressed: &mut Pressed) {
        let Some(thing) = self.thing(key) else {
            return;
        };
        let (is_open, is_elsewhere) = (thing.is_open, thing.elsewhere.is_some());
        self.selected = Some(key.clone());
        self.takes_focus = true;
        match key {
            Key::Package(_) | Key::Step(..) => {
                if let Some(is_open) = is_open {
                    self.set(key.clone(), !is_open);
                }
            }
            Key::File(id) | Key::Function(id) if is_elsewhere => {
                pressed.selected = Some(id.clone());
            }
            Key::File(id) | Key::Function(id) => pressed.opened = Some(id.clone()),
        }
    }

    fn take_keys(&mut self, ui: &Ui, list: Id, height: f32, pressed: &mut Pressed) {
        let stops: Vec<_> = [list].iter().chain(&self.buttons).copied().collect();
        let is_on_list = ui.memory(|memory| memory.has_focus(list));
        // Two rows of a page are seen again on the next one.
        let page = ((height / HIGH) as usize).saturating_sub(2).max(1);
        for key in keys(ui, &stops) {
            match key {
                Pressable::ArrowUp => self.select(1, false),
                Pressable::ArrowDown => self.select(1, true),
                Pressable::PageUp => self.select(page, false),
                Pressable::PageDown => self.select(page, true),
                Pressable::ArrowRight => self.go_in(),
                Pressable::ArrowLeft => self.go_out(),
                Pressable::Enter if is_on_list && is_typed(ui, Pressable::Enter) => {
                    if let Some(selected) = self.selected.clone() {
                        self.press(&selected, pressed);
                    }
                }
                _ => continue,
            }
            self.is_by_key |= key != Pressable::Enter;
        }
        if is_on_list
            && is_typed(ui, Pressable::M)
            && let Some(Key::Function(id)) = &self.selected
        {
            pressed.map_of = Some(id.clone());
        }
    }

    /// Shows all of the selected row beside it while something in it is cut, for who has no pointer
    /// (FU-0179). A heading can't be selected, so that of a Package is there with it.
    fn show_whole(&mut self, ui: &Ui, list: &Response) {
        let Some(at) = self.place().filter(|_| self.is_by_key) else {
            return;
        };
        let (Some(fitted), Some(Row::Thing(thing))) = (&self.fitted, self.rows.all.get(at)) else {
            return;
        };
        let fonts = &mut self.fonts;
        let is_package = matches!(thing.key, Key::Package(_)) && thing.depth > 0;
        let above = self.rows.all.iter().take(at).rev();
        let heading = above.filter(|_| is_package).find_map(|row| match row {
            Row::Heading(path) => Some(path),
            _ => None,
        });
        let heading =
            heading.filter(|path| draw::is_heading_cut(ui, fonts, path, list.rect.width()));
        if heading.is_none() && !fitted.is_cut(at) {
            return;
        }
        let lines: Vec<_> = heading
            .cloned()
            .into_iter()
            .chain(words::whole(thing))
            .collect();
        let its = fitted.of(at);
        let top = list.rect.min.y - self.scroll.at();
        let row = Rect::from_x_y_ranges(list.rect.x_range(), top + its.min..=top + its.max);
        // The wheel can take it away, and then there is nothing to stand beside.
        if !row.intersects(list.rect.shrink(1.0)) {
            return;
        }
        // egui keeps how wide one was by its id, and the next row can need more.
        let id = list.id.with(("whole", &thing.key));
        Tooltip::always_open(ui.ctx().clone(), ui.layer_id(), id, row)
            .show(|ui| draw::whole(ui, fonts, &lines));
    }

    /// egui takes the focus away at each Escape, also at those of a key that is held. One that led
    /// here from the map leaves it (D-199). The first of them comes before the filter counts.
    fn holds_escape(&mut self, ui: &Ui, list: &Response) {
        self.is_escape_down &= ui.input(|input| input.key_down(Pressable::Escape));
        if !self.is_escape_down {
            return;
        }
        let focused = ui.memory(|memory| memory.focused());
        if focused.is_none() {
            list.request_focus();
        } else if focused == Some(list.id) {
            let filter = EventFilter {
                horizontal_arrows: true,
                vertical_arrows: true,
                escape: true,
                ..EventFilter::default()
            };
            ui.memory_mut(|memory| memory.set_focus_lock_filter(list.id, filter));
        }
    }

    /// Selects the row that is so many further, or the last one before that which can be. From
    /// nothing it is the first of the Step.
    fn select(&mut self, by: usize, is_down: bool) {
        let from = self.place();
        let can_be = |at: &usize| self.rows.all.get(*at).and_then(Row::key).is_some();
        let to = match from {
            None => self.rows.of_the_step().map(|its| its.start),
            Some(from) if is_down => {
                let below = from + 1..self.rows.all.len();
                below.filter(can_be).take(by).last()
            }
            Some(from) => (0..from).rev().filter(can_be).take(by).last(),
        };
        if let Some(key) = to.or(from).and_then(|to| self.rows.all.get(to)?.key()) {
            self.selected = Some(key.clone());
            self.is_selected_due = true;
        }
    }

    /// Opens the selected row, or goes to the first one in it if it is open.
    fn go_in(&mut self) {
        let Some(place) = self.place() else {
            return;
        };
        let Some(Row::Thing(thing)) = self.rows.all.get(place) else {
            return;
        };
        match thing.is_open {
            Some(false) => self.set(thing.key.clone(), true),
            Some(true) => self.select(1, true),
            None => {}
        }
        self.is_selected_due = true;
    }

    /// Closes the selected row, or goes to the one that it is in.
    fn go_out(&mut self) {
        let Some(selected) = self.selected.clone() else {
            return;
        };
        if self.thing(&selected).and_then(|thing| thing.is_open) == Some(true) {
            self.set(selected, false);
        } else {
            let way = way_to(&self.touched, self.step, &selected);
            if let Some(around) = way.get(1..).and_then(|way| self.rows.first_of(way)) {
                self.selected = Some(around.clone());
            }
        }
        self.is_selected_due = true;
    }
}

fn has_one_the_focus(ui: &Ui, all: &[Id]) -> bool {
    let focused = ui.memory(|memory| memory.focused());
    focused.is_some_and(|focused| all.contains(&focused))
}

/// What a click or a reader did with a row. A File has an arrow of its own for its Functions.
fn act_on(ui: &Ui, row: &Response, thing: &Thing) -> Option<Act> {
    let is_asked = |action| ui.input(|input| input.has_accesskit_action_request(row.id, action));
    if let Some(is_open) = thing.is_open {
        if is_asked(Action::Expand) || is_asked(Action::Collapse) {
            let wants_open = is_asked(Action::Expand);
            return (wants_open != is_open).then(|| Act::Set(thing.key.clone(), wants_open));
        }
        let at = row.interact_pointer_pos().filter(|_| row.clicked());
        if at.is_some_and(|at| at.x < draw::end_of_arrow(row.rect, thing.depth)) {
            return Some(Act::Set(thing.key.clone(), !is_open));
        }
    }
    row.clicked().then(|| Act::Press(thing.key.clone()))
}
