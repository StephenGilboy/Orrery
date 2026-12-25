//! The screen while a Pull request opens.

use egui::{Key, Rect, Ui, UiBuilder};

use super::{Press, Shell, Wanted, first, words, write_aloud_as};
use crate::look;
use crate::panels::draw::{self, Look, fit, write};
use crate::panels::letters::told;

/// Draws which one it is and the way back, and gives whether you want that.
pub(super) fn show(shell: &mut Shell, ui: &mut Ui, room: Rect) -> Option<Press> {
    let wanted = shell.waiting.as_ref().map(|waiting| &waiting.wanted);
    let Some(Wanted::PullRequest(picked)) = wanted else {
        return None;
    };
    let place = UiBuilder::new().max_rect(first::place(room));
    let mut ui = ui.new_child(place);
    ui.spacing_mut().item_spacing.y = 16.0;
    let width = ui.available_width();

    let what = words::opening(&picked.name);
    let title = draw::plain(&what, look::title(23.0), look::TEXT);
    write_aloud_as(&mut ui, fit(title, width, 1), &what);
    if let Some(title) = &picked.title {
        let job = shell.fonts.text.drawn(&ui, title, look::TEXT);
        write(&mut ui, fit(job, width, 3), &told(title));
    }

    let name = "Back to the list";
    let back = draw::button(&mut ui, name, name, Look::Other);
    shell.focus(&back, None);
    let is_left = ui.input(|input| input.key_pressed(Key::Escape));
    (is_left || back.clicked()).then_some(Press::ToList)
}
