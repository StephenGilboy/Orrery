//! The code of a Function that Claude names, in the place of the diff (D-218).

use std::sync::Arc;

use egui::accesskit::Live;
use egui::{Id, Key, Rect, Ui, UiBuilder, vec2};
use service::api::queries::{FunctionSource, ReadError, Side};
use service::api::{FunctionId, PullRequestId};

use super::{AskShell, SourceNumber};
use crate::follow::code::{Code, Shown};
use crate::look;
use crate::panels::draw::{self, Look, SMALL};
use crate::panels::letters::{Letters, told};
use crate::panels::words::TRY_AGAIN;

/// How high the row with the button is.
const BAR: f32 = 40.0;
const SIDE: f32 = 8.0;
const CLOSE: &str = "Close";
const READING: &str = "Reading the code";

/// The code that is open there, if any is.
pub(super) struct Beside {
    open: Option<Open>,
    code: Code,
    words: Letters,
    /// Whether something in it had the focus when it was drawn last.
    has_focus: bool,
    /// Whether `Close` gets the focus when it is drawn next.
    takes_focus: bool,
}

struct Open {
    function: FunctionId,
    side: Side,
    number: SourceNumber,
    /// None until it is there.
    answer: Option<Result<Arc<FunctionSource>, String>>,
}

impl Default for Beside {
    fn default() -> Self {
        Self {
            open: None,
            code: Code::default(),
            words: Letters::new(look::text(14.0)),
            has_focus: false,
            takes_focus: false,
        }
    }
}

impl Beside {
    /// Opens this Function in the place of what is open, and asks for its code.
    pub(super) fn open(
        &mut self,
        of: &PullRequestId,
        side: Side,
        function: FunctionId,
        ask: &mut dyn AskShell,
    ) {
        let number = ask.source(of, side, &function);
        self.open = Some(Open {
            function,
            side,
            number,
            answer: None,
        });
    }

    /// Closes it, and gives what was open.
    pub(super) fn close(&mut self) -> Option<FunctionId> {
        self.has_focus = false;
        Some(self.open.take()?.function)
    }

    pub(super) fn function(&self) -> Option<&FunctionId> {
        self.open.as_ref().map(|open| &open.function)
    }

    /// The version that it is of.
    pub(super) fn side(&self) -> Option<Side> {
        self.open.as_ref().map(|open| open.side)
    }

    /// Takes the answer to an ask, if that was the last one and is still wanted.
    pub(super) fn take(&mut self, number: SourceNumber, answer: Result<FunctionSource, ReadError>) {
        let open = self.open.as_mut();
        if let Some(open) = open.filter(|open| open.number == number) {
            open.answer = Some(answer.map(Arc::new).map_err(|error| error.to_string()));
        }
    }

    /// Draws it in all the room there is, and gives whether it is to be closed.
    pub(super) fn show(&mut self, ui: &mut Ui, of: &PullRequestId, ask: &mut dyn AskShell) -> bool {
        let Some(open) = &mut self.open else {
            return false;
        };
        let all = ui.max_rect();
        ui.set_clip_rect(all.intersect(ui.clip_rect()));
        ui.painter().rect_filled(all, 0, look::PANE);
        let [bar, room] = all.split_top_bottom_at_y(all.min.y + BAR).into();
        ui.painter().rect_filled(bar, 0, look::TILE);
        let wide = draw::small_width(ui, CLOSE);
        let corner = bar.min + vec2(SIDE, (BAR - SMALL) / 2.0);
        let place = Rect::from_min_size(corner, vec2(wide, SMALL));
        let mut at = ui.new_child(part("close", place));
        let close = draw::small_button(&mut at, CLOSE, Look::Other);
        if std::mem::take(&mut self.takes_focus) {
            close.request_focus();
        }
        let mut stops = vec![close.id];
        let mut rest = ui.new_child(part("rest", room));
        match &open.answer {
            Some(Ok(source)) => {
                stops.push(self.code.show(&mut rest, Shown::Code(source), None));
            }
            Some(Err(reason)) => {
                let words = format!("The code of this function can't be read: {reason}");
                let mut place = rest.new_child(part("why", room.shrink(20.0)));
                write(&mut place, &mut self.words, &words);
                place.add_space(10.0);
                let again = draw::small_button(&mut place, TRY_AGAIN, Look::Other);
                stops.push(again.id);
                if draw::is_pressed(ui, &again) {
                    open.number = ask.source(of, open.side, &open.function);
                    open.answer = None;
                    // The button goes, and the other one is there in any case.
                    self.takes_focus = true;
                    ui.ctx().request_repaint();
                }
            }
            None => {
                let mut place = rest.new_child(part("why", room.shrink(20.0)));
                write(&mut place, &mut self.words, READING);
            }
        }
        // egui has taken the focus away by then.
        let is_escaped = self.has_focus && draw::is_typed(ui, Key::Escape);
        let focused = ui.memory(|memory| memory.focused());
        self.has_focus = focused.is_some_and(|id: Id| stops.contains(&id));
        draw::is_pressed(ui, &close) || is_escaped
    }
}

/// Words that a reader hears when they come.
fn write(ui: &mut Ui, letters: &mut Letters, words: &str) {
    let job = letters.drawn(ui, words, look::TEXT);
    let job = draw::fit(job, ui.available_width(), usize::MAX);
    let line = draw::write(ui, job, &told(words));
    ui.ctx().accesskit_node_builder(line.id, |node| {
        node.set_live(Live::Polite);
    });
}

fn part(name: &str, place: Rect) -> UiBuilder {
    UiBuilder::new().id_salt(name).max_rect(place)
}
