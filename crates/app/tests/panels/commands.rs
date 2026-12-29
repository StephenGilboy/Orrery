//! When a press counts while a command isn't answered yet (D-95, D-200). The service shows what a
//! command did a moment before the answer to it is there.

use app::panels::CommandNumber;
use egui::Key;
use service::api::WalkError;
use service::api::commands::CommandError;

use super::answers::pull_request_565;
use super::{Command, Panes, Window, after, move_to, step, window};

const REFUSED: &str = "that Pull request is not the open one";

fn set(number: u32) -> Command {
    Command::SetUnderstood(step(number))
}

fn clear(number: u32) -> Command {
    Command::ClearUnderstood(step(number))
}

impl Window {
    /// The first command has the number 1.
    fn is_answered(&mut self, number: u64, answer: Result<(), CommandError>) {
        let panes = &mut self.harness.state_mut().panes;
        panes.answered(CommandNumber(number), answer);
        self.harness.run();
    }

    /// Whether a press is sent now. One that is leaves a command waiting.
    fn is_free(&mut self) -> bool {
        self.press(Key::ArrowRight);
        !self.asked().is_empty()
    }
}

/// On Step 1, with Steps 1 and 3 Understood if so. The focus is on the Steps.
fn on_step_1(is_understood: bool) -> Window {
    let mut state = pull_request_565().state();
    if is_understood {
        state = after(&after(&state, set(1)), set(3));
    }
    window(state)
}

/// What you press, what it sends, and what somebody else can do that isn't that.
fn each() -> [(bool, &'static str, Command, Vec<Command>); 3] {
    [
        (false, "Next step", move_to(2), vec![move_to(3), set(2)]),
        (false, "Understood", set(1), vec![set(3), move_to(2)]),
        (true, "Understood", clear(1), vec![clear(3), move_to(2)]),
    ]
}

#[test]
fn a_press_counts_as_soon_as_you_see_what_the_last_command_did() {
    for (is_understood, button, command, _) in each() {
        let mut window = on_step_1(is_understood);
        window.click(button);
        assert_eq!(window.asked(), std::slice::from_ref(&command));
        window.click(button);
        assert_eq!(window.asked(), [], "{command:?}, nothing is seen yet");
        window.someone_else_does(command.clone());
        window.click("Next step");
        let next = if button == "Next step" { 3 } else { 2 };
        assert_eq!(window.asked(), [move_to(next)], "{command:?}");
        // The new one waits as the first did.
        window.click("Understood");
        assert_eq!(window.asked(), [], "{command:?}");
    }
}

#[test]
fn what_the_command_does_not_do_is_no_sign_of_it() {
    for (is_understood, button, command, others) in each() {
        let mut window = on_step_1(is_understood);
        window.click(button);
        window.asked();
        for other in others {
            window.someone_else_does(other.clone());
            window.click("Back");
            window.click("Next step");
            assert_eq!(window.asked(), [], "{command:?}, {other:?}");
        }
    }
}

/// You saw it, and then the Narrator went on.
#[test]
fn once_it_was_seen_it_may_go_again() {
    let mut window = on_step_1(false);
    window.click("Next step");
    window.asked();
    window.someone_else_does(move_to(2));
    window.someone_else_does(move_to(1));
    window.click("Next step");
    assert_eq!(window.asked(), [move_to(2)]);
}

#[test]
fn an_answer_to_any_but_the_last_command_changes_nothing() {
    for late in [Ok(()), Err(CommandError::NotOpen)] {
        let mut window = on_step_1(false);
        window.click("Understood");
        window.someone_else_does(set(1));
        window.click("Next step");
        assert_eq!(window.asked(), [set(1), move_to(2)]);
        window.is_answered(1, late);
        assert!(!window.tells(REFUSED));
        assert!(!window.is_free(), "it waits for the second");
        window.is_answered(2, Ok(()));
        assert!(window.is_free());
    }
}

#[test]
fn a_refusal_that_comes_before_the_next_command_is_told_also_when_it_looked_done() {
    for is_done_by_another in [false, true] {
        let mut window = on_step_1(false);
        window.click("Understood");
        if is_done_by_another {
            window.someone_else_does(set(1));
        }
        window.is_answered(1, Err(CommandError::NotOpen));
        assert!(window.tells(REFUSED));
        assert!(window.asked().len() == 1 && window.is_free());
        // It stands there until the next answer.
        assert!(window.tells(REFUSED));
        window.is_answered(2, Ok(()));
        assert!(!window.tells(REFUSED));
    }
}

#[test]
fn a_late_answer_leaves_the_refusal_that_is_there() {
    let mut window = on_step_1(false);
    window.click("Understood");
    window.someone_else_does(set(1));
    window.click("Next step");
    let refusal = CommandError::Refused(WalkError::UnknownStep(step(9)));
    window.is_answered(2, Err(refusal.clone()));
    for late in [Ok(()), Err(CommandError::NotOpen)] {
        window.is_answered(1, late);
        assert!(window.tells(&refusal.to_string()) && !window.tells(REFUSED));
    }
}

/// The same Pull request opened again (FU-0096).
#[test]
fn an_answer_that_other_panes_waited_for_changes_nothing() {
    for late in [Ok(()), Err(CommandError::NotOpen)] {
        let mut window = on_step_1(false);
        window.click("Understood");
        let shown = window.harness.state_mut();
        shown.panes = Panes::new(shown.state.clone());
        window.harness.run();
        window.is_answered(1, late.clone());
        assert!(!window.tells(REFUSED));
        window.click("Next step");
        assert_eq!(window.asked(), [set(1), move_to(2)]);
        window.is_answered(1, late);
        assert!(!window.tells(REFUSED));
        assert!(!window.is_free(), "it waits for its own");
        window.is_answered(2, Ok(()));
        assert!(window.is_free());
    }
}
