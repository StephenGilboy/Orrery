//! The diff is read again when the lines of the Annotations become others (D-159).

use std::collections::BTreeSet;

use core_rules::model::{LineRange, Side};
use core_rules::walk::{AnnotationDraft, Lines};

use super::place::{Line, file, scrolled};
use super::*;

/// One change at line 101 and one at line 302, with everything else as it was.
fn two() -> Making {
    let parts = [(' ', 100), ('+', 1), (' ', 200), ('+', 1), (' ', 60)];
    Making::of(vec![
        file(&parts, &[0..2, 2..4]),
        Made::counted("tests/b.rs", 0, 5),
    ])
}

/// The same with a hundred lines each, at 101 and at 401, so that there is something to scroll.
fn two_long() -> Making {
    let parts = [(' ', 100), ('+', 100), (' ', 200), ('+', 100), (' ', 60)];
    Making::of(vec![file(&parts, &[0..2, 2..4])])
}

const FAR: u32 = 200;

fn lines(first: u32) -> Lines {
    Lines {
        side: Side::Head,
        path: path("src/a.rs"),
        range: LineRange::new(first, first).unwrap(),
    }
}

fn narration(text: &str, at: &[u32]) -> Command {
    let annotations = at.iter().map(|first| AnnotationDraft {
        side: Side::Head,
        path: "src/a.rs".to_owned(),
        first: *first,
        last: *first,
        part: None,
        words: text.to_owned(),
    });
    Command::SetNarration {
        step: step(1),
        text: text.to_owned(),
        annotations: annotations.collect(),
        by: "Claude".to_owned(),
    }
}

fn by_change(at: &[u32]) -> AskedLines {
    AskedLines::ByChange {
        annotated: at.iter().map(|first| lines(*first)).collect(),
    }
}

impl Window {
    /// Of what Step and which lines was asked for since the last time.
    fn asks_for(&mut self) -> Vec<(u32, AskedLines)> {
        let asks = self.asks().into_iter();
        asks.map(|ask| (ask.step.get(), ask.lines)).collect()
    }

    fn explain(&mut self, text: &str, at: &[u32]) {
        self.someone_else_does(narration(text, at));
    }

    fn last_ask(&self) -> DiffAsk {
        self.harness.state().asked.last.clone().unwrap()
    }

    /// All lines of the first File that the pane has, in view or not.
    fn has_line(&mut self, number: Line) -> bool {
        let before = self.lines();
        self.focus_diff();
        self.press(Key::Home);
        let mut has_it = false;
        for _ in 0..10 {
            has_it |= self.lines().iter().any(|(line, _)| *line == number);
            self.press(Key::PageDown);
        }
        self.press(Key::Home);
        assert_eq!(self.lines(), before, "it was at the top");
        has_it
    }
}

#[test]
fn it_is_read_again_for_other_lines_and_not_for_other_words() {
    let making = two();
    let mut window = window(making.state());
    assert_eq!(window.asks_for(), [(1, by_change(&[]))]);
    window.serve_diff(&making);
    assert!(!window.has_line(FAR.into()));

    window.explain("One", &[FAR]);
    assert_eq!(window.asks_for(), [(1, by_change(&[FAR]))]);
    window.serve_diff(&making);
    assert!(window.has_line(FAR.into()));

    window.explain("Other words", &[FAR]);
    window.someone_else_does(Command::SetUnderstood(step(1)));
    assert_eq!(window.asks_for(), []);
    // Lines of no Annotation any more go too.
    window.explain("None", &[]);
    assert_eq!(window.asks_for(), [(1, by_change(&[]))]);
    window.serve_diff(&making);
    assert!(!window.has_line(FAR.into()));
}

#[test]
fn the_lines_of_the_step_that_you_are_on_are_asked_for() {
    let making = two();
    let mut window = window(after(&making.state(), narration("One", &[FAR])));
    assert_eq!(window.asks_for(), [(1, by_change(&[FAR]))]);
    // Without waiting for the answer to the Step before.
    window.press(Key::ArrowRight);
    window.serve();
    assert_eq!(window.asks_for(), [(2, by_change(&[]))]);
    // What is said of another Step changes nothing on this one.
    window.explain("Two", &[FAR, 1]);
    assert_eq!(window.asks_for(), []);
    window.serve_diff(&making);
    assert_eq!(window.asks_for(), []);
    window.press(Key::ArrowLeft);
    window.serve();
    assert_eq!(window.asks_for(), [(1, by_change(&[FAR, 1]))]);
}

#[test]
fn your_place_is_kept_when_lines_come_above_it() {
    let making = two_long();
    let mut window = scrolled(window_with(&making), 3);
    assert!(window.first().0 > 100);
    let (before, all) = (window.first(), window.lines());
    window.explain("One", &[50]);
    assert_eq!(window.lines(), all, "nothing moves while it is read");
    window.serve_diff(&making);
    assert_eq!(window.first(), before);
    window.explain("None", &[]);
    window.serve_diff(&making);
    assert_eq!(window.lines(), all);
}

/// Each answer counts, or none would while others keep coming.
#[test]
fn while_it_is_read_no_others_are_asked_for_and_then_the_newest() {
    let making = two();
    let mut window = window(making.state());
    window.asks();
    for first in 150..160 {
        window.explain("Before the first", &[first]);
    }
    assert_eq!(window.asks_for(), []);
    window.serve_diff(&making);
    assert_eq!(window.asks_for(), [(1, by_change(&[159]))]);
    assert_eq!(window.diff()[1], "file src/a.rs");
    for first in 160..170 {
        window.explain("Meanwhile", &[first]);
        assert!(!window.tells(READING));
    }
    assert_eq!(window.asks_for(), []);
    window.serve_diff(&making);
    assert_eq!(window.asks_for(), [(1, by_change(&[169]))]);
    assert!(window.has_line(159));
    // Back to those that are being read: there is nothing else to ask for.
    window.explain("Another", &[170]);
    window.explain("Meanwhile", &[169]);
    window.serve_diff(&making);
    assert_eq!(window.asks_for(), []);
    assert!(window.has_line(169));
}

#[test]
fn next_change_goes_there_while_others_keep_coming() {
    let making = two_long();
    let mut window = window_with(&making);
    window.explain("One", &[300]);
    window.asks();
    window.click("Previous change");
    assert!(!window.tells(READING));
    assert_eq!(open(&window, &making), [1]);
    let (line, _) = window.first();
    assert_eq!(line, 401, "it is there before the answer is");
    for first in 350..355 {
        window.explain("More", &[first]);
        window.serve_diff(&making);
        assert_eq!(window.first().0, 401);
    }
}

/// It waits for the lines, and a Narration that comes first doesn't call it off.
#[test]
fn next_change_goes_there_though_others_come_before_it_can() {
    let making = two_long();
    let mut window = window_with(&making);
    window.whole_box().click_accesskit();
    window.harness.run();
    window.click("Previous change");
    window.explain("One", &[FAR]);
    window.serve_diff(&making);
    assert_eq!(window.first().0, 401);
}

/// As when the window is hidden: then no frame is drawn between the two.
#[test]
fn what_came_right_before_an_answer_is_asked_for_after_it() {
    let making = two();
    let mut window = window(making.state());
    let first = window.last_ask();
    window.asks();
    let shown = window.harness.state_mut();
    shown.state = after(&shown.state, narration("One", &[FAR]));
    shown.update(shown.state.clone());
    shown.panes.read(&first, Ok(making.answer(&first)));
    window.harness.run();
    assert_eq!(window.asks_for(), [(1, by_change(&[FAR]))]);
}

/// `Whole file` has every line, but not where the notes stand. That is read again by the same rules
/// as by change (D-167). What you asked for yourself is waited for, and never waits itself.
#[test]
fn whole_file_is_read_again_for_the_places_alone_and_nobody_waits() {
    let making = two();
    let mut window = window_with(&making);
    window.explain("One", &[FAR]);
    window.asks();
    let whole = |at: &[u32]| AskedLines::WholeFile {
        folded: BTreeSet::new(),
        annotated: at.iter().map(|first| lines(*first)).collect(),
    };
    window.whole_box().click_accesskit();
    window.harness.run();
    assert_eq!(window.asks_for(), [(1, whole(&[FAR]))]);
    assert!(window.tells(READING));
    // One at a time, and then the newest.
    for first in FAR + 1..FAR + 5 {
        window.explain("More", &[first]);
    }
    assert_eq!(window.asks_for(), []);
    window.serve_diff(&making);
    assert_eq!(window.asks_for(), [(1, whole(&[FAR + 4]))]);
    assert!(!window.tells(READING));
    let before = window.lines();
    window.fail(&window.last_ask());
    assert_eq!(window.lines(), before);
    assert_eq!(window.asks_for(), []);
    window.explain("Still more", &[FAR + 5]);
    window.asks();
    window.whole_box().click_accesskit();
    window.harness.run();
    assert_eq!(window.asks_for(), [(1, by_change(&[FAR + 5]))]);
    assert!(window.tells(READING));
}

/// The rows stay as they are, so the answer isn't needed but for its places.
#[test]
fn with_whole_file_the_answer_for_other_places_is_given_back() {
    let making = two();
    let mut window = window_with(&making);
    window.explain("One", &[FAR]);
    window.serve_diff(&making);
    window.whole(&making);
    window.explain("Two", &[FAR + 1]);
    let wanted = window.last_ask();
    let answer = making.answer(&wanted);
    let files = answer.files.clone();
    let panes = &mut window.harness.state_mut().panes;
    let given = panes.read(&wanted, Ok(answer)).unwrap();
    assert_eq!(given.files, files);
    // It counts as read: the same lines are not asked for again.
    window.asks();
    window.explain("Three", &[FAR + 1]);
    assert_eq!(window.asks_for(), []);
}

/// What you asked for yourself is waited for also if it is what is there.
#[test]
fn whole_file_on_and_off_again_is_waited_for() {
    let mut window = window_with(&two());
    for _ in 0..2 {
        window.whole_box().click_accesskit();
        window.harness.run();
    }
    assert!(window.tells(READING));
}

/// It can be large, and whoever gets it frees it on another thread.
#[test]
fn an_answer_gives_back_the_diff_that_is_not_needed_any_more() {
    let making = two();
    let mut window = window(making.state());
    let first = window.last_ask();
    let answer = |window: &mut Window, wanted: &DiffAsk, is_there: bool| {
        let answer = is_there.then(|| making.answer(wanted));
        let panes = &mut window.harness.state_mut().panes;
        panes.read(wanted, answer.ok_or(ReadError::NotOpen))
    };
    assert_eq!(answer(&mut window, &first, true), None);
    // A second one to the same.
    let same = making.answer(&first);
    assert_eq!(answer(&mut window, &first, true).as_ref(), Some(&same));
    window.explain("One", &[FAR]);
    let second = window.last_ask();
    assert_eq!(answer(&mut window, &second, false), None);
    window.explain("Two", &[FAR]);
    let given = answer(&mut window, &second, true).unwrap();
    assert_eq!(given.files, same.files);
}

mod failure {
    use super::*;

    #[test]
    fn the_diff_that_is_there_stays_and_the_next_state_asks_again() {
        let making = two_long();
        let mut window = scrolled(window_with(&making), 3);
        let before = window.lines();
        window.explain("One", &[50]);
        window.asks();
        window.fail(&window.last_ask());
        assert_eq!(window.lines(), before);
        window.harness.run_steps(5);
        assert_eq!(window.asks_for(), [], "nothing asks by itself");
        // The wire gives the state after each answer, whether or not it is another.
        let shown = window.harness.state_mut();
        shown.update(shown.state.clone());
        window.harness.run();
        assert_eq!(window.asks_for(), []);
        // Also for the same lines, and whatever became other.
        window.explain("Other words", &[50]);
        assert_eq!(window.asks_for(), [(1, by_change(&[50]))]);
        window.fail(&window.last_ask());
        window.someone_else_does(Command::SetUnderstood(step(1)));
        assert_eq!(window.asks_for(), [(1, by_change(&[50]))]);
        window.serve_diff(&making);
        assert_eq!(window.first(), before[0]);
        assert!(!window.tells("Try again"));
    }

    #[test]
    fn what_came_meanwhile_is_asked_for_once() {
        let making = two();
        let mut window = window_with(&making);
        window.explain("One", &[FAR]);
        window.explain("Two", &[FAR + 1]);
        window.asks();
        window.fail(&window.last_ask());
        assert_eq!(window.asks_for(), [(1, by_change(&[FAR + 1]))]);
        window.fail(&window.last_ask());
        window.harness.run_steps(5);
        assert_eq!(window.asks_for(), []);
        // Not if it is by then what couldn't be read.
        for first in [FAR, FAR + 1, FAR] {
            window.explain("Back again", &[first]);
        }
        assert_eq!(window.asks_for(), [(1, by_change(&[FAR]))]);
        window.fail(&window.last_ask());
        window.harness.run_steps(5);
        assert_eq!(window.asks_for(), []);
    }

    /// Then there is nothing that could stay.
    #[test]
    fn with_no_diff_there_it_is_shown() {
        const FAILED: &str = "The diff can't be read: no Pull request is open";
        let making = two();
        let mut window = window(making.state());
        window.explain("One", &[FAR]);
        window.asks();
        window.fail(&window.last_ask());
        // The one for what came meanwhile.
        assert_eq!(window.asks_for(), [(1, by_change(&[FAR]))]);
        window.fail(&window.last_ask());
        assert!(window.tells(FAILED), "{:?}", window.told());
        window.explain("Two", &[FAR]);
        assert_eq!(window.asks_for(), []);
        window.explain("Three", &[FAR + 1]);
        assert_eq!(window.asks_for(), [(1, by_change(&[FAR + 1]))]);
        window.fail(&window.last_ask());
        assert!(window.tells(FAILED));
    }
}
