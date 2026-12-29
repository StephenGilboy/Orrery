//! The steps pane: what the Pull request is, its Steps, and the buttons to walk them.

use egui::accesskit::{Live, Role, Toggled};
use egui::{
    Id, Margin, Rect, Response, ScrollArea, Sense, Stroke, StrokeKind, Ui, UiBuilder, WidgetInfo,
    pos2, vec2,
};
use service::api::{Command, LineCount, Narration, NarratorName, WalkStep};
use service::steps::StepNumber;

use super::draw::{self, Look, ROUND, fit, plain, write};
use super::letters::{told, told_start};
use super::notes::To;
use super::{Fonts, Panes, about, held, is_focus_lost, words};
use crate::look;

/// What stays free at the sides of the pane.
const SIDE: f32 = 24.0;
/// The height of the buttons, of the line above them and of what is free around both.
const BELOW: f32 = 108.0;
/// The height of a row of the list.
const ROW: f32 = 48.0;
/// How many rows of the list are seen at once.
const ROWS: f32 = 5.0;
/// Where the title in a row of the list starts.
const TITLE: f32 = 40.0;
/// The height of the letters of the title there, or of the Package's name in its place.
pub(super) const NAME: f32 = 14.5;
/// What stays free between it and `✓ understood`.
const BESIDE_NAME: f32 = 8.0;
/// What stays free inside the frame of a Narration.
const FRAME: f32 = 12.0;
/// What stays free beside the letters of a button below the steps, however narrow the pane is.
const LEAST_BESIDE: f32 = 8.0;

/// What was asked for with the pointer or a button.
#[derive(Default)]
pub(super) struct Pressed {
    pub(super) commands: Vec<Command>,
    /// Whether the view of the description is to be there, if that was asked for.
    pub(super) about: Option<bool>,
    /// The first note, if you want to go through them.
    pub(super) through: Option<To>,
    /// From where to where the focus went because the first isn't there any more.
    pub(super) focus_went: Option<(Id, Id)>,
    /// Whether a Step of the list was pressed, also the one that you are in.
    pub(super) is_step: bool,
}

/// Draws the pane and gives what was asked for.
pub(super) fn show(panes: &mut Panes, ui: &mut Ui) -> Pressed {
    let (room, pane) = ui.allocate_exact_size(ui.available_size(), Sense::CLICK);
    ui.painter().rect_filled(room, 0, look::PANE);
    let mut ui = ui.new_child(UiBuilder::new().max_rect(room));
    ui.shrink_clip_rect(room);
    draw::set_up(&mut ui);
    ui.spacing_mut().item_spacing = vec2(8.0, 12.0);

    let marker = panes.state.walkthrough.marker();
    let is_moved = panes.steps.drawn.replace(marker) != Some(marker);
    if is_moved {
        panes.steps.scroll.back_to_top();
        panes.steps.is_copied = false;
    }
    let mut stops = Vec::new();
    let mut pressed = Pressed::default();

    let is_about = panes.about.is_there;
    let view = &mut panes.steps.view;
    // A press is about what you saw when it began.
    let meant = if ui.input(|input| input.pointer.any_down()) {
        *view.held.get_or_insert(view.seen)
    } else {
        view.held.take().unwrap_or(view.seen)
    };
    let is_meant = meant == Some(is_about);
    view.seen = Some(is_about);

    let above = room.with_max_y((room.max.y - BELOW).max(room.min.y));
    let mut place = ui.new_child(UiBuilder::new().max_rect(above));
    let area = panes.steps.scroll.area(&mut place, "steps pane");
    let output = area
        .content_margin(Margin::symmetric(SIDE as i8, 20))
        .show(&mut place, |ui| {
            write_title(panes, ui);
            write_gaps(panes, ui);
            if about_button(ui, is_about, &mut stops) && is_meant {
                pressed.about = Some(!is_about);
            }
            write_progress(panes, ui);
            let list = list(panes, ui, is_moved, &mut pressed);
            stops.push(list.id);
            explanation(panes, ui, &mut stops, &mut pressed);
            list
        });
    pressed.through = pressed
        .through
        .or(held::let_go(&ui, &mut panes.steps.through));
    panes.steps.scroll.drawn(&output);
    let list = output.inner;

    let below = room.with_min_y(above.max.y).shrink2(vec2(SIDE, 0.0));
    let mut place = ui.new_child(UiBuilder::new().max_rect(below));
    write_refusal(panes, &mut place);
    buttons(panes, &mut place, &mut stops, is_meant, &mut pressed);

    let mut is_lost = is_focus_lost(&ui, &panes.steps.stops, &stops);
    if !is_about {
        // Whatever had it in the view is gone.
        is_lost |= is_focus_lost(&ui, &std::mem::take(&mut panes.about.stops), &[]);
    }
    let is_focus_due = std::mem::take(&mut panes.steps.is_focus_due);
    if is_lost {
        let from = ui.memory(|memory| memory.focused());
        pressed.focus_went = from.map(|from| (from, list.id));
    }
    if is_focus_due || pane.clicked() || is_lost {
        list.request_focus();
        // The line around it is drawn in the next frame, which nothing else may ask for.
        ui.ctx().request_repaint();
    }
    panes.steps.stops = stops;
    pressed
}

/// The title, on three rows at most. All of it stands in the view of the description.
fn write_title(panes: &mut Panes, ui: &mut Ui) {
    let Panes { state, fonts, .. } = panes;
    let title = state.opened.summary.message.title.as_str();
    let job = fonts.title.drawn(ui, title, look::TEXT);
    let width = ui.available_width();
    write(ui, fit(job, width, 3), &told(title));
}

/// Says what may be missing from the diff, if anything. It isn't in the colour of an alarm, since
/// there is nothing for you to do.
fn write_gaps(panes: &Panes, ui: &mut Ui) {
    let Some(gaps) = words::gaps(panes.state.opened.summary.gaps) else {
        return;
    };
    let job = plain(&gaps, look::text(13.0), look::SECONDARY_TEXT);
    let width = ui.available_width();
    write(ui, fit(job, width, usize::MAX), &gaps);
}

/// The button that shows the description or puts it away. Gives whether it was pressed.
fn about_button(ui: &mut Ui, is_about: bool, stops: &mut Vec<Id>) -> bool {
    let look = if is_about { Look::On } else { Look::Other };
    let button = small_stop(ui, about::NAME, look, stops);
    ui.ctx().accesskit_node_builder(button.id, |node| {
        node.set_toggled(Toggled::from(is_about));
    });
    draw::is_pressed(ui, &button)
}

/// A small button that comes into view when it gets the focus.
fn small_stop(ui: &mut Ui, name: &str, look: Look, stops: &mut Vec<Id>) -> Response {
    let button = draw::small_button(ui, name, look);
    stops.push(button.id);
    if button.gained_focus() {
        button.scroll_to_me_animation(None, egui::style::ScrollAnimation::none());
    }
    button
}

/// Where you are and how much is Understood, over a bar with a segment for each Step.
fn write_progress(panes: &Panes, ui: &mut Ui) {
    let walk = &panes.state.walkthrough;
    let progress = walk.progress();
    let where_you_are = format!("Step {} of {}", walk.marker(), progress.steps);
    let understood = format!("Understood {} of {}", progress.understood, progress.steps);
    ui.horizontal(|ui| {
        let words = |text: &str| plain(text, look::text(13.0), look::TEXT);
        write(ui, words(&where_you_are), &where_you_are);
        let right_to_left = egui::Layout::right_to_left(egui::Align::Center);
        ui.with_layout(right_to_left, |ui| {
            write(ui, words(&understood), &understood)
        });
    });

    let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), 6.0), Sense::hover());
    let gap = (bar.width() / progress.steps as f32 / 4.0).min(4.0);
    let each = (bar.width() + gap) / progress.steps as f32;
    for (i, step) in walk.steps().iter().enumerate() {
        let left = bar.min.x + i as f32 * each;
        let segment = Rect::from_min_max(pos2(left, bar.min.y), pos2(left + each - gap, bar.max.y));
        let (fill, line) = if step.understood() {
            (look::DONE, look::DONE)
        } else {
            (look::TILE, look::SECONDARY_TEXT)
        };
        // Too thin for a line around it if there are very many.
        let line = Stroke::new(if each > 6.0 { 1.0 } else { 0.0 }, line);
        ui.painter()
            .rect(segment, 2, fill, line, StrokeKind::Inside);
    }
}

/// The list of the Steps. It is one stop for the focus.
fn list(panes: &mut Panes, ui: &mut Ui, is_moved: bool, pressed: &mut Pressed) -> Response {
    let Panes {
        state,
        fonts,
        about,
        ..
    } = panes;
    let steps = state.opened.steps.as_slice();
    let height = ROW * ROWS.min(steps.len() as f32);
    let (room, list) = ui.allocate_exact_size(
        vec2(ui.available_width(), height),
        Sense::focusable_noninteractive(),
    );
    list.widget_info(|| WidgetInfo::labeled(Role::ListBox, true, "Steps"));
    let inside = UiBuilder::new().max_rect(room);
    let mut place = ui.new_child(inside.accessibility_parent(list.id));
    let area = ScrollArea::vertical().id_salt("steps").auto_shrink(false);
    area.content_margin(0).show(&mut place, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for (step, walk) in steps.iter().zip(state.walkthrough.steps()) {
            let number = step.number();
            let is_current = number == state.walkthrough.marker();
            let changes = || step.files().iter().map(|file| file.change());
            let row = Row {
                number,
                title: step.title(),
                package: step.package().map(|package| package.name()),
                files: step.files().len() as u64,
                added: changes().map(|file| file.added()).sum(),
                removed: changes().map(|file| file.removed()).sum(),
                walk,
                is_current,
            };
            let (room, response) =
                ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::CLICK);
            if ui.is_rect_visible(room) {
                row.draw(ui, fonts, room);
            }
            row.tell(ui, list.id, &response);
            if response.clicked() {
                list.request_focus();
                let to = (!is_current).then_some(Command::MoveMarker(number));
                pressed.commands.extend(to);
                pressed.is_step = true;
                if about.is_there {
                    pressed.about = Some(false);
                }
            }
            if is_moved && is_current {
                let at_once = egui::style::ScrollAnimation::none();
                ui.scroll_to_rect_animation(room, None, at_once);
            }
        }
    });
    if list.gained_focus() {
        list.scroll_to_me_animation(None, egui::style::ScrollAnimation::none());
    }
    draw::focus_ring(ui, &list);
    list
}

/// What stands in a row of the list.
struct Row<'a> {
    number: StepNumber,
    title: &'a str,
    package: Option<&'a str>,
    files: u64,
    added: LineCount,
    removed: LineCount,
    walk: &'a WalkStep,
    is_current: bool,
}

impl Row<'_> {
    fn holds(&self) -> String {
        let files = words::count(self.files, "file");
        format!("{files}, {}", words::lines(self.added, self.removed))
    }

    fn draw(&self, ui: &Ui, fonts: &mut Fonts, room: Rect) {
        let painter = ui.painter();
        if self.is_current {
            painter.rect_filled(room, 0, look::CURRENT_STEP);
        }
        let line = Stroke::new(1.0, look::TILE);
        painter.hline(room.x_range(), room.max.y - 0.5, line);
        let lay_out = |job, width| painter.layout_job(fit(job, width, 1));
        let put = |at, galley| painter.galley(room.min + at, galley, look::TEXT);

        let number = plain(
            &self.number.to_string(),
            look::code(13.0),
            look::SECONDARY_TEXT,
        );
        put(vec2(12.0, 7.0), lay_out(number, TITLE - 14.0));

        let right = room.width() - 10.0;
        let mut title_ends = right;
        if self.walk.understood() {
            let mark = plain("✓ understood", look::text(12.0), look::TEXT);
            let mark = lay_out(mark, right - TITLE);
            let left = right - mark.size().x;
            put(vec2(left, 8.0), mark);
            title_ends = left - BESIDE_NAME;
        }
        let first = title_ends - TITLE;
        let first = if let Some(package) = self.package {
            fonts.name.end(ui, package, look::TEXT, first)
        } else {
            plain(self.title, look::text(NAME), look::TEXT)
        };
        put(vec2(TITLE, 5.0), lay_out(first, title_ends - TITLE));

        // The counts are always whole. What doesn't fit is cut from the words before them.
        let small = |text: &str| plain(text, look::text(12.0), look::SECONDARY_TEXT);
        let holds = lay_out(small(&self.holds()), right - TITLE);
        let mut left = TITLE;
        if self.package.is_some() {
            let title = small(&format!("{}: ", self.title));
            let title = lay_out(title, right - left - holds.size().x);
            let width = title.size().x;
            put(vec2(left, 26.0), title);
            left += width;
        }
        put(vec2(left, 26.0), holds);
    }

    fn tell(&self, ui: &Ui, list: Id, row: &Response) {
        let package = self.package.map(|name| format!("{}, ", told_start(name)));
        let colon = if self.package.is_some() { ": " } else { ", " };
        let understood = if self.walk.understood() {
            ", understood"
        } else {
            ""
        };
        let told = format!(
            "{}, {}{}{colon}{}{understood}",
            self.number,
            package.unwrap_or_default(),
            self.title,
            self.holds(),
        );
        row.widget_info(|| WidgetInfo::labeled(Role::ListBoxOption, true, &told));
        ui.ctx().accesskit_node_builder(row.id, |node| {
            node.set_selected(self.is_current);
        });
        if self.is_current {
            ui.ctx().accesskit_node_builder(list, |node| {
                node.set_active_descendant(row.id.accesskit_id());
            });
        }
    }
}

/// The Narration of the current Step, or how to get one.
fn explanation(panes: &mut Panes, ui: &mut Ui, stops: &mut Vec<Id>, pressed: &mut Pressed) {
    let Panes {
        state,
        fonts,
        steps,
        diff,
        ..
    } = panes;
    let walk = &state.walkthrough;
    let narration = walk.step(walk.marker()).and_then(WalkStep::narration);
    if let Some(narration) = narration {
        write_narration(narration, fonts, ui);
        let notes = narration.annotations().len();
        if notes > 0 {
            let name = words::go_through(notes);
            let button = draw::wide_button(ui, &name, Look::Main);
            stops.push(button.id);
            if button.gained_focus() {
                button.scroll_to_me_animation(None, egui::style::ScrollAnimation::none());
            }
            let first = diff.notes.first();
            pressed.through = held::pressed(ui, &mut steps.through, &button, first);
        }
        return;
    }
    let width = ui.available_width();
    let words = |text, size, color| fit(plain(text, look::text(size), color), width, usize::MAX);
    let none = words(words::NO_EXPLANATION, 14.0, look::TEXT);
    write(ui, none, words::NO_EXPLANATION);
    write(ui, words(words::SEND, 13.0, look::TEXT), words::SEND);
    let message = words(words::MESSAGE, 13.0, look::SECONDARY_TEXT);
    write(ui, message, words::MESSAGE);
    ui.horizontal(|ui| {
        let name = "Copy the message";
        let button = draw::button(ui, name, name, Look::Other);
        stops.push(button.id);
        if button.gained_focus() {
            button.scroll_to_me_animation(None, egui::style::ScrollAnimation::none());
        }
        if button.clicked() {
            ui.ctx().copy_text(words::MESSAGE.to_owned());
            steps.is_copied = true;
        }
        if steps.is_copied {
            let copied = "Copied";
            let line = write(
                ui,
                plain(copied, look::text(13.0), look::SECONDARY_TEXT),
                copied,
            );
            ui.ctx().accesskit_node_builder(line.id, |node| {
                node.set_live(Live::Polite);
            });
        }
    });
}

/// Generated text in a frame of its own, so that none of it can be taken for what stands around
/// it. Its marks only change how it looks (D-126): nothing in it can be clicked or get the focus.
fn write_narration(narration: &Narration, fonts: &mut Fonts, ui: &mut Ui) {
    let by = words::generated(narration.by().map(NarratorName::as_str));
    let width = ui.available_width();
    let inside = width - 2.0 * FRAME;
    let above = fonts.small.drawn(ui, &by, look::SECONDARY_TEXT);
    let above = ui.painter().layout_job(fit(above, inside, 1));
    let text = fonts.explanation.lay_out(ui, narration.text(), inside);

    let gap = 6.0;
    let height = above.size().y + gap + text.size.y + 2.0 * FRAME;
    let (room, frame) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let line = Stroke::new(1.0, look::SECONDARY_TEXT);
    ui.painter()
        .rect(room, ROUND, look::TILE, line, StrokeKind::Inside);
    let at = room.min + vec2(FRAME, FRAME);
    let text_at = at + vec2(0.0, above.size().y + gap);
    let place = Rect::from_min_size(text_at, text.size);
    ui.painter().galley(at, above, look::SECONDARY_TEXT);
    let told_text = text.told.clone();
    text.draw(ui, text_at);

    frame.widget_info(|| WidgetInfo::labeled(Role::Group, true, told(&by)));
    let of_frame = UiBuilder::new().accessibility_parent(frame.id);
    let inner = ui.new_child(of_frame);
    let label = inner.interact(place, frame.id.with("text"), Sense::hover());
    label.widget_info(|| WidgetInfo::labeled(Role::Label, true, &told_text));
}

/// Why the last command was refused, on one row or, in a narrow pane, on two.
fn write_refusal(panes: &mut Panes, ui: &mut Ui) {
    let (room, _) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::hover());
    let Some(reason) = &panes.refusal else {
        return;
    };
    let job = panes.fonts.small.drawn(ui, reason, look::REMOVED_TEXT);
    let job = fit(job, room.width(), 2);
    let mut place = ui.new_child(UiBuilder::new().max_rect(room));
    if ui.painter().layout_job(job.clone()).rows.len() == 1 {
        place.add_space(6.0);
    }
    let line = write(&mut place, job, &told(reason));
    ui.ctx().accesskit_node_builder(line.id, |node| {
        node.set_live(Live::Polite);
    });
}

/// `Back`, `Next step` and `Understood`. While the view of the description is there the second leads
/// from it to the current Step and the others do nothing, so that no Step is passed or marked
/// before its diff was seen.
fn buttons(
    panes: &mut Panes,
    ui: &mut Ui,
    stops: &mut Vec<Id>,
    is_meant: bool,
    pressed: &mut Pressed,
) {
    let is_about = panes.about.is_there;
    let walk = &panes.state.walkthrough;
    let marker = walk.marker();
    let is_understood = walk.step(marker).is_some_and(WalkStep::understood);
    let look = |command: &Option<Command>, look| {
        if command.is_some() { look } else { Look::Dim }
    };
    let (back, next) = if is_about {
        (None, None)
    } else {
        (panes.back(), panes.next())
    };
    let go_to = words::go_to(marker);
    let main = if is_about {
        (go_to.as_str(), Look::Main)
    } else {
        ("Next step", look(&next, Look::Main))
    };
    let (shown, toggle) = if is_understood {
        ("✓ Understood", Command::ClearUnderstood(marker))
    } else {
        ("Understood", Command::SetUnderstood(marker))
    };
    ui.horizontal(|ui| {
        let toggle = (!is_about).then_some(toggle);
        let buttons = [
            ("Back", "Back", look(&back, Look::Other), back),
            (main.0, main.0, main.1, next),
            ("Understood", shown, look(&toggle, Look::Other), toggle),
        ];
        let letters = buttons.iter();
        let letters = letters.map(|(_, shown, ..)| draw::button_letters(ui, shown));
        let gaps = 2.0 * ui.spacing().item_spacing.x;
        let free = ui.available_width() - gaps - letters.sum::<f32>();
        let beside = (free / 3.0).floor().clamp(LEAST_BESIDE, draw::BESIDE);
        for (at, (name, shown, look, command)) in buttons.into_iter().enumerate() {
            let button = draw::button_beside(ui, name, shown, look, beside);
            stops.push(button.id);
            let is_pressed = draw::is_pressed(ui, &button);
            if name != "Understood" {
                let is_pressed = is_pressed && is_meant;
                pressed.commands.extend(command.filter(|_| is_pressed));
                if is_about && at == 1 && is_pressed {
                    pressed.about = Some(false);
                }
            } else {
                let steps = &mut panes.steps;
                if button.is_pointer_button_down_on() {
                    steps.held.get_or_insert_with(|| steps.seen.clone());
                } else {
                    // Down and up can come in one frame, and then it was never held.
                    let held = steps.held.take();
                    let meant = held.unwrap_or_else(|| steps.seen.clone());
                    pressed.commands.extend(meant.filter(|_| is_pressed));
                }
                steps.seen = command;
                ui.ctx().accesskit_node_builder(button.id, |node| {
                    node.set_toggled(Toggled::from(is_understood));
                });
            }
        }
    });
}
