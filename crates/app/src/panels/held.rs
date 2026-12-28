//! A press with the mouse on a button that can be another one by the time it is let go, since what is
//! said about a Step can change at any time. It is for what was there when it went down (D-167).

use egui::{Rect, Response, Ui};

use super::draw;

/// What a press that began here does if it ends here.
pub(super) struct Held<T> {
    place: Rect,
    /// None if that isn't there any more, as in another Step.
    does: Option<T>,
}

/// A press that goes on does nothing any more.
pub(super) fn forget<T>(held: &mut Option<Held<T>>) {
    if let Some(held) = held {
        held.does = None;
    }
}

/// Takes note of a press that begins on this button. Gives what the button does if it was pressed
/// in another way: with a key, by a screen reader, or down and up in one frame.
pub(super) fn pressed<T>(
    ui: &Ui,
    held: &mut Option<Held<T>>,
    button: &Response,
    does: T,
) -> Option<T> {
    let (begins, ends) = ui.input(|input| {
        let pointer = &input.pointer;
        (pointer.primary_pressed(), pointer.primary_released())
    });
    if begins && !ends && button.is_pointer_button_down_on() {
        *held = Some(Held {
            place: button.rect,
            does: Some(does),
        });
        return None;
    }
    let is_held = ends && held.is_some();
    (!is_held && draw::is_pressed(ui, button)).then_some(does)
}

/// Gives what the press does that ends now, if it ends where it began.
pub(super) fn let_go<T>(ui: &Ui, held: &mut Option<Held<T>>) -> Option<T> {
    let (is_down, ends, at) = ui.input(|input| {
        let pointer = &input.pointer;
        (
            pointer.primary_down(),
            pointer.primary_released(),
            pointer.interact_pos(),
        )
    });
    if is_down {
        return None;
    }
    let its = held.take()?;
    let is_there = at.is_some_and(|at| its.place.contains(at));
    its.does.filter(|_| ends && is_there)
}
