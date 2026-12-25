//! The first screen: one button, to open a Repository.

use egui::{Rect, Ui, UiBuilder};

use super::{Shell, column, words};
use crate::look;
use crate::panels::draw::{self, Look, fit, plain, write};

/// How wide it is at the most.
const WIDTH: f32 = 560.0;

/// Draws it, and gives whether the button was pressed.
pub(super) fn show(shell: &mut Shell, ui: &mut Ui, room: Rect) -> bool {
    let place = column(room, WIDTH);
    let place = place.with_min_y(room.min.y + room.height() / 3.0);
    let mut ui = ui.new_child(UiBuilder::new().max_rect(place));
    ui.spacing_mut().item_spacing.y = 16.0;
    let width = ui.available_width();

    let name = "Orrery";
    let title = plain(name, look::title(23.0), look::TEXT);
    write(&mut ui, fit(title, width, 1), name);
    let what = plain(words::WHAT_IT_DOES, look::text(14.0), look::TEXT);
    write(&mut ui, fit(what, width, 3), words::WHAT_IT_DOES);

    let name = "Open a repository";
    let button = draw::button(&mut ui, name, name, Look::Main);
    shell.focus(&button);
    shell.write_status(&mut ui);
    button.clicked()
}
