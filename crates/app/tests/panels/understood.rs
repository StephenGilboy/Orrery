//! Which Step a press on Understood is about. The Narrator can move the Marker at any moment, and
//! only you mark a Step.

use egui::{Event, Key, Modifiers, PointerButton, Pos2, pos2};
use service::api::PullRequestState;

use super::answers::pull_request_565;
use super::{Command, Panes, Window, after, move_to, step, window};

const UNDERSTOOD: &str = "Understood";

/// How you press a button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum How {
    /// Down and up, each in a frame of its own.
    Mouse,
    /// Both in one frame.
    QuickMouse,
    Key(Key),
    /// As a screen reader does.
    Tree,
}

const ALL: [How; 5] = [
    How::Mouse,
    How::QuickMouse,
    How::Key(Key::Space),
    How::Key(Key::Enter),
    How::Tree,
];

fn mouse(at: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

fn key(key: Key, pressed: bool, repeat: bool) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat,
        modifiers: Modifiers::NONE,
    }
}

impl Window {
    /// One frame with these.
    fn frame(&mut self, events: impl IntoIterator<Item = Event>) {
        self.harness.input_mut().events.extend(events);
        self.harness.step();
    }

    /// The Narrator moves the Marker, and nothing is drawn yet.
    fn marker_moves(&mut self, to: u32) {
        let shown = self.harness.state_mut();
        shown.state = after(&shown.state, move_to(to));
        shown.update(shown.state.clone());
    }

    fn middle_of(&self, button: &str) -> Pos2 {
        self.button(button).rect().center()
    }

    /// Makes ready to press it in this way.
    fn go_to(&mut self, button: &str, how: How) {
        let at = self.middle_of(button);
        if matches!(how, How::Key(_)) {
            self.button(button).focus();
        }
        self.harness.run();
        self.frame([Event::PointerMoved(at)]);
    }

    /// Presses it, with the first frame of that the next one.
    fn press_it(&mut self, button: &str, how: How) {
        let at = self.middle_of(button);
        match how {
            How::Mouse => {
                self.frame([mouse(at, true)]);
                self.frame([mouse(at, false)]);
            }
            How::QuickMouse => self.frame([mouse(at, true), mouse(at, false)]),
            How::Key(pressed) => {
                self.frame([key(pressed, true, false)]);
                self.frame([key(pressed, false, false)]);
            }
            How::Tree => {
                self.button(button).click_accesskit();
                self.harness.step();
            }
        }
        self.harness.run();
    }
}

/// Step 2 on screen, understood already or not, and what a press sends then.
fn on_step_2(is_understood: bool) -> (Window, Command) {
    let state: PullRequestState = after(&pull_request_565().state(), move_to(2));
    let set = Command::SetUnderstood(step(2));
    if is_understood {
        let window = window(after(&state, set));
        (window, Command::ClearUnderstood(step(2)))
    } else {
        (window(state), set)
    }
}

#[test]
fn a_press_in_any_way_marks_or_clears_the_step_on_screen_once() {
    for how in ALL {
        for is_understood in [false, true] {
            let (mut window, command) = on_step_2(is_understood);
            window.go_to(UNDERSTOOD, how);
            window.press_it(UNDERSTOOD, how);
            assert_eq!(window.asked(), [command], "{how:?}");
        }
    }
}

#[test]
fn a_narration_that_comes_just_before_the_press_does_not_swallow_it() {
    for how in ALL {
        let (mut window, set) = on_step_2(false);
        window.go_to(UNDERSTOOD, how);
        let shown = window.harness.state_mut();
        let narration = Command::SetNarration {
            step: step(2),
            text: "The tests of the claims.".to_owned(),
            annotations: vec![],
            by: "Claude".to_owned(),
        };
        shown.state = after(&shown.state, narration);
        shown.update(shown.state.clone());
        window.press_it(UNDERSTOOD, how);
        assert_eq!(window.asked(), [set], "{how:?}");
    }
}

/// `development/review/abuse-cases.md`, “Marking for you”.
mod security {
    use super::*;

    #[test]
    fn when_the_marker_moves_before_the_press_and_is_not_drawn_then_no_step_is_marked_or_cleared() {
        for how in ALL {
            for is_understood in [false, true] {
                for to in [1, 3] {
                    let (mut window, _) = on_step_2(is_understood);
                    window.go_to(UNDERSTOOD, how);
                    window.marker_moves(to);
                    window.press_it(UNDERSTOOD, how);
                    assert_eq!(window.asked(), [], "{how:?} to {to}");

                    // What is on screen now can be marked.
                    window.press_it(UNDERSTOOD, how);
                    let set = Command::SetUnderstood(step(to));
                    assert_eq!(window.asked(), [set], "{how:?} to {to}");
                }
            }
        }
    }

    #[test]
    fn when_the_marker_moves_while_the_mouse_button_is_held_then_no_step_is_marked_or_cleared() {
        // Also if it comes back, and whether or not each move is drawn.
        for moves in [&[3][..], &[3, 2]] {
            for is_drawn in [true, false] {
                let (mut window, _) = on_step_2(false);
                window.go_to(UNDERSTOOD, How::Mouse);
                let at = window.middle_of(UNDERSTOOD);
                window.frame([mouse(at, true)]);
                for to in moves {
                    window.marker_moves(*to);
                    if is_drawn {
                        window.harness.run();
                    }
                }
                window.frame([mouse(at, false)]);
                window.harness.run();
                assert_eq!(window.asked(), [], "{moves:?}, drawn: {is_drawn}");

                let last = moves.last().copied().unwrap();
                window.press_it(UNDERSTOOD, How::Mouse);
                assert_eq!(window.asked(), [Command::SetUnderstood(step(last))]);
            }
        }
    }

    #[test]
    fn a_pull_request_that_opens_during_the_press_gets_no_mark_from_it() {
        for how in ALL {
            let (mut window, _) = on_step_2(false);
            window.go_to(UNDERSTOOD, how);
            let at = window.middle_of(UNDERSTOOD);
            if how == How::Mouse {
                window.frame([mouse(at, true)]);
            }
            let shown = window.harness.state_mut();
            shown.panes = Panes::new(shown.state.clone());
            if how == How::Mouse {
                window.frame([mouse(at, false)]);
                window.harness.run();
            } else {
                window.press_it(UNDERSTOOD, how);
            }
            assert_eq!(window.asked(), [], "{how:?}");
        }
    }

    #[test]
    fn a_mark_that_changes_while_the_mouse_button_is_held_is_not_taken_back() {
        let (mut window, set) = on_step_2(false);
        window.go_to(UNDERSTOOD, How::Mouse);
        let at = window.middle_of(UNDERSTOOD);
        window.frame([mouse(at, true)]);
        let shown = window.harness.state_mut();
        shown.state = after(&shown.state, set.clone());
        shown.update(shown.state.clone());
        window.harness.run();
        window.frame([mouse(at, false)]);
        window.harness.run();
        assert_eq!(window.asked(), [set]);
    }

    #[test]
    fn a_marker_that_moved_and_is_drawn_before_the_press_is_the_step_you_mark() {
        for how in ALL {
            let (mut window, _) = on_step_2(false);
            window.go_to(UNDERSTOOD, how);
            window.marker_moves(3);
            window.harness.run();
            window.press_it(UNDERSTOOD, how);
            assert_eq!(window.asked(), [Command::SetUnderstood(step(3))], "{how:?}");
        }
    }

    #[test]
    fn a_press_that_is_let_go_elsewhere_marks_nothing_and_neither_does_it_count_later() {
        let (mut window, set) = on_step_2(false);
        window.go_to(UNDERSTOOD, How::Mouse);
        let at = window.middle_of(UNDERSTOOD);
        let elsewhere = pos2(700.0, 500.0);
        window.frame([mouse(at, true)]);
        window.marker_moves(3);
        window.frame([Event::PointerMoved(elsewhere)]);
        window.frame([mouse(elsewhere, false)]);
        window.marker_moves(2);
        window.harness.run();
        assert_eq!(window.asked(), []);
        for how in [How::Key(Key::Space), How::Tree, How::QuickMouse] {
            window.go_to(UNDERSTOOD, how);
            window.press_it(UNDERSTOOD, how);
            assert_eq!(window.asked(), std::slice::from_ref(&set), "{how:?}");
            let id = window.harness.state().state.id().clone();
            window.harness.state_mut().panes.answered(&id, Ok(()));
        }
    }

    #[test]
    fn a_key_that_is_held_down_counts_once_on_each_button_also_when_the_marker_moves() {
        let table = [
            ("Back", move_to(1)),
            ("Next step", move_to(3)),
            (UNDERSTOOD, Command::SetUnderstood(step(2))),
        ];
        for (button, command) in table {
            for held in [Key::Space, Key::Enter] {
                for to in [None, Some(1), Some(3)] {
                    let (mut window, _) = on_step_2(false);
                    window.go_to(button, How::Key(held));
                    window.frame([key(held, true, false)]);
                    window.serve_one(&command, to);
                    for _ in 0..5 {
                        window.frame([key(held, true, true)]);
                    }
                    window.frame([key(held, false, false)]);
                    window.harness.run();
                    assert_eq!(window.asked(), [], "{button}, {held:?}, {to:?}");
                }
            }
        }
    }

    impl Window {
        /// Answers this one command, after which the Narrator moves the Marker there.
        fn serve_one(&mut self, command: &Command, to: Option<u32>) {
            let asked = self.asked();
            assert_eq!(asked, std::slice::from_ref(command));
            let shown = self.harness.state_mut();
            shown.state = after(&shown.state, command.clone());
            shown.update(shown.state.clone());
            let id = shown.state.id().clone();
            shown.panes.answered(&id, Ok(()));
            if let Some(to) = to {
                self.marker_moves(to);
            }
            self.harness.step();
        }
    }
}
