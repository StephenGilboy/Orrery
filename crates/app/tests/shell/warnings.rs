//! What the window says when something went wrong beside a Pull request (D-103).

use std::path::PathBuf;
use std::sync::Arc;

use app::look;
use egui::accesskit::Role;
use egui::{Key, Modifiers};
use service::api::commands::CommandError;
use service::api::{PullRequestState, StateError};
use service::open::{OpenWarning, OpenedPullRequest};
use service::socket::SocketError;

use super::open::{state_565, with};
use super::opening::{PICK, ROW_128, pull_request};
use super::window::{Window, commits};

const DISMISS: &str = "Dismiss until the next start";
const ASIDE_1: &str = "The file that keeps your marks was damaged, so it was moved to \
    /data/state.damaged-1.sqlite and no longer counts.";
const ASIDE_2: &str = "The file that keeps your marks was damaged, so it was moved to \
    /data/state.damaged-2.sqlite and no longer counts.";
const FULL: &str = "New marks and explanations may not be kept, and packages may stand elsewhere \
    on the map than before, because the file that keeps them can't be used: the disk is full.";
const TWO: &str = "2 marks, explanations or moves between steps that were kept of #565 can't be \
    read any more.";
const THREE: &str = "3 marks, explanations or moves between steps that were kept of #565 can't be \
    read any more.";
const FIVE: &str = "5 marks, explanations or moves between steps that were kept of #565 can't be \
    read any more.";
const STEPS_BEFORE: &str = "Orrery can't read in full which steps #565 had before, so a mark may \
    be shown that you set before its step changed, or be missing.";

fn aside(path: &str) -> OpenWarning {
    OpenWarning::StateSetAside(path.into())
}

fn aside_1() -> OpenWarning {
    aside("/data/state.damaged-1.sqlite")
}

fn unusable(reason: &str) -> OpenWarning {
    OpenWarning::StateUnusable(StateError::Unavailable {
        folder: "/data".into(),
        reason: reason.to_owned(),
    })
}

fn full() -> OpenWarning {
    unusable("the disk is full")
}

fn unreadable(opened: usize, others: usize) -> OpenWarning {
    OpenWarning::EventsUnreadable { opened, others }
}

/// The same Pull request with these warnings.
fn warned(state: PullRequestState, warnings: Vec<OpenWarning>) -> PullRequestState {
    let opened = OpenedPullRequest {
        warnings,
        ..OpenedPullRequest::clone(&state.opened)
    };
    PullRequestState {
        opened: Arc::new(opened),
        ..state
    }
}

fn warned_565(warnings: Vec<OpenWarning>) -> PullRequestState {
    warned(state_565(), warnings)
}

impl Window {
    /// What the strip says. None if it isn't there.
    fn warning(&self) -> Option<String> {
        let mut told = self.told().into_iter();
        let starts = [
            "The file that",
            "New marks",
            "Claude can't connect",
            "Orrery can't",
            "1 mark, ",
            "0 marks, ",
            "2 marks, ",
            "3 marks, ",
            "4 marks, ",
            "5 marks, ",
        ];
        let warning = told.find(|told| starts.iter().any(|start| told.starts_with(start)));
        let has_button = self.buttons().contains(&DISMISS.to_owned());
        assert_eq!(warning.is_some(), has_button);
        warning
    }

    fn says(&self, sentence: &str) -> bool {
        self.warning().as_deref() == Some(sentence)
    }

    /// Opens this from the list, in place of what is open.
    fn open_state(&mut self, state: PullRequestState) {
        self.click(PICK);
        let asked = self.open_row(ROW_128);
        self.pull_request(asked, Ok(state));
    }

    fn open_repository(&mut self, folder: &str) {
        self.click(PICK);
        let asked = self.choose_while_there(folder);
        self.repository(asked, folder, Ok(()));
        let asked = self.list_asked();
        self.list(asked, Ok(commits(30)));
    }

    /// The same as [`Self::open_state`], right after a Repository has opened.
    fn open_first(&mut self, state: PullRequestState) {
        let asked = self.open_row(ROW_128);
        self.pull_request(asked, Ok(state));
    }

    fn top_of_the_steps(&self) -> f32 {
        self.part(Role::Group, "Diff of Step 1 of 3").min.y
    }
}

#[test]
fn each_warning_is_told_in_words_that_are_said_aloud() {
    let newer = OpenWarning::StateUnusable(StateError::NewerSchema {
        file: "/data/state.sqlite".into(),
        version: 9,
    });
    let changed = OpenWarning::StateUnusable(StateError::SlotsChanged);
    let of_the_file = |reason: &str| FULL.replace("the disk is full", reason);
    let table = [
        (aside_1(), ASIDE_1.to_owned()),
        (full(), FULL.to_owned()),
        (newer, of_the_file("a newer Orrery made it")),
        (changed, of_the_file("another Orrery is changing it")),
        (unreadable(0, 3), THREE.to_owned()),
        (
            unreadable(0, 1),
            "1 mark, explanation or move between steps that was kept of #565 can't be read any \
             more."
                .to_owned(),
        ),
        (unreadable(1, 0), STEPS_BEFORE.to_owned()),
        (unreadable(3, 0), STEPS_BEFORE.to_owned()),
        (unreadable(1, 3), format!("{THREE} {STEPS_BEFORE}")),
    ];
    for (warning, sentence) in table {
        let window = with(&warned_565(vec![warning]));
        assert!(window.says(&sentence), "{:?}", window.warning());
        assert!(window.is_said_aloud(&sentence));
        assert_eq!(window.focused().as_deref(), Some("Steps"));
        assert!(
            !window
                .told()
                .iter()
                .any(|told| told.contains(" more") && told.starts_with("and"))
        );
    }
}

/// They may be kept, if only a slot could not be stored (FU-0058).
#[test]
fn a_state_file_that_cannot_be_used_is_not_told_as_marks_that_are_lost() {
    let window = with(&warned_565(vec![full()]));
    let told = window.warning().unwrap();
    assert!(told.contains("may not be kept"));
    for word in ["lost", "gone", "missing"] {
        assert!(!told.contains(word));
    }
}

#[test]
fn without_a_warning_the_panes_have_all_the_room_below_the_bar() {
    let window = with(&state_565());
    assert_eq!(window.warning(), None);
    assert_eq!(window.top_of_the_steps(), 60.0);
    let window = with(&warned_565(vec![aside_1()]));
    let strip = window.top_of_the_steps() - 60.0;
    assert!((50.0..60.0).contains(&strip), "{strip}");
    let sentence = window.place_of(ASIDE_1);
    let button = window.button(DISMISS).rect();
    assert!(sentence.min.y > 60.0 && button.min.y > 60.0);
    assert!(sentence.max.y < 60.0 + strip && button.max.y < 60.0 + strip);
    assert!(sentence.max.x < button.min.x && button.max.x <= 1420.0);
}

#[test]
fn several_are_told_one_at_a_time_with_how_many_more_there_are() {
    let all = vec![
        aside_1(),
        aside("/data/state.damaged-2.sqlite"),
        unreadable(0, 3),
        full(),
    ];
    let mut window = with(&warned_565(all));
    window.tab_to(DISMISS);
    for (sentence, more) in [
        (FULL, Some("and 3 more")),
        (THREE, Some("and 2 more")),
        (ASIDE_1, Some("and 1 more")),
        (ASIDE_2, None),
    ] {
        assert!(window.says(sentence), "{:?}", window.warning());
        let told = window.told();
        let told = told.iter().find(|told| told.starts_with("and "));
        assert_eq!(told.map(String::as_str), more);
        assert_eq!(window.focused().as_deref(), Some(DISMISS));
        assert!(window.has_a_ring());
        window.press(Key::Space);
    }
    assert_eq!(window.warning(), None);
    assert_eq!(window.focused().as_deref(), Some("Steps"));
    assert!(window.has_a_ring());
    assert_eq!(window.top_of_the_steps(), 60.0);
}

#[test]
fn a_click_dismisses_one_and_a_key_that_is_held_down_too() {
    let all = vec![full(), unreadable(0, 3), aside_1()];
    let mut window = with(&warned_565(all.clone()));
    window.click(DISMISS);
    assert!(window.says(THREE));
    for key in [Key::Space, Key::Enter] {
        let mut window = with(&warned_565(all.clone()));
        window.tab_to(DISMISS);
        window.hold(key, 10);
        assert!(window.says(THREE), "{key:?}: {:?}", window.warning());
    }
}

#[test]
fn tab_goes_from_the_bar_to_the_warning_and_then_to_the_steps() {
    let mut window = with(&warned_565(vec![full()]));
    window.tab_to(PICK);
    for next in [DISMISS, "About this pull request", "Steps"] {
        window.press(Key::Tab);
        assert_eq!(window.focused().as_deref(), Some(next));
    }
}

/// The sentence that is dismissed, and what an opening after it brings.
#[test]
fn one_that_is_dismissed_hides_no_other_and_none_that_got_worse() {
    let table = [
        (vec![aside_1()], vec![aside_1()], None),
        (
            vec![aside_1()],
            vec![aside_1(), aside("/data/state.damaged-2.sqlite")],
            Some(ASIDE_2),
        ),
        (vec![aside_1()], vec![aside_1(), full()], Some(FULL)),
        (vec![aside_1()], vec![unreadable(0, 3)], Some(THREE)),
        (vec![full()], vec![full()], None),
        (vec![unusable("it is locked")], vec![full()], Some(FULL)),
        (vec![unreadable(0, 3)], vec![unreadable(0, 3)], None),
        (vec![unreadable(0, 3)], vec![unreadable(0, 2)], None),
        (vec![unreadable(0, 3)], vec![unreadable(0, 5)], Some(FIVE)),
        (vec![unreadable(1, 0)], vec![unreadable(1, 0)], None),
        (
            vec![unreadable(1, 0)],
            vec![unreadable(2, 0)],
            Some(STEPS_BEFORE),
        ),
        (vec![unreadable(1, 0)], vec![unreadable(0, 3)], Some(THREE)),
        (
            vec![unreadable(0, 1)],
            vec![unreadable(1, 0)],
            Some(STEPS_BEFORE),
        ),
    ];
    for (dismissed, next, told) in table {
        let mut window = with(&warned_565(dismissed));
        window.click(DISMISS);
        assert_eq!(window.warning(), None);
        window.open_state(warned_565(next.clone()));
        assert_eq!(window.warning().as_deref(), told, "{next:?}");
    }
}

#[test]
fn one_that_was_gone_or_got_better_is_told_when_it_comes_back() {
    let quiet = || (vec![], None);
    let table = [
        // The name of a file that was moved away is free for the next one.
        (aside_1(), vec![quiet(), (vec![aside_1()], Some(ASIDE_1))]),
        (full(), vec![quiet(), (vec![full()], Some(FULL))]),
        (
            unreadable(0, 3),
            vec![quiet(), (vec![unreadable(0, 2)], Some(TWO))],
        ),
        (
            unreadable(0, 3),
            vec![
                (vec![unreadable(0, 1)], None),
                (vec![unreadable(0, 2)], Some(TWO)),
            ],
        ),
        (
            unreadable(2, 0),
            vec![
                (vec![unreadable(1, 0)], None),
                (vec![unreadable(2, 0)], Some(STEPS_BEFORE)),
            ],
        ),
        // Nobody has dismissed the five.
        (
            unreadable(0, 3),
            vec![
                (vec![unreadable(0, 5)], Some(FIVE)),
                (vec![unreadable(0, 5)], Some(FIVE)),
            ],
        ),
        // With a file that can't be used, the others can be missing.
        (
            aside_1(),
            vec![(vec![full()], Some(FULL)), (vec![aside_1()], None)],
        ),
        (
            unreadable(0, 3),
            vec![(vec![full()], Some(FULL)), (vec![unreadable(0, 3)], None)],
        ),
    ];
    for (dismissed, openings) in table {
        let mut window = with(&warned_565(vec![dismissed.clone()]));
        window.click(DISMISS);
        for (warnings, told) in openings {
            window.open_state(warned_565(warnings.clone()));
            let context = format!("{dismissed:?}, then {warnings:?}");
            assert_eq!(window.warning().as_deref(), told, "{context}");
        }
    }
}

#[test]
fn what_cannot_be_read_is_dismissed_for_one_pull_request_and_stays_so_past_another() {
    let other = |warnings| warned(pull_request("Another (#7)", 'c'), warnings);
    let of_other = THREE.replace("#565", "#7");
    let mut window = with(&warned_565(vec![unreadable(0, 3)]));
    window.click(DISMISS);
    window.open_state(other(vec![unreadable(0, 3)]));
    assert!(window.says(&of_other));
    window.open_state(other(vec![]));
    window.open_state(warned_565(vec![unreadable(0, 3)]));
    assert_eq!(window.warning(), None);
}

#[test]
fn another_repository_has_warnings_of_its_own_and_forgets_none_of_the_first() {
    for (warning, sentence) in [
        (full(), FULL),
        (unreadable(0, 3), THREE),
        (aside_1(), ASIDE_1),
    ] {
        let state = warned_565(vec![warning]);
        let mut window = with(&state);
        window.click(DISMISS);
        window.open_repository("/code/copy");
        window.open_first(state.clone());
        assert!(window.says(sentence));
        window.open_state(state_565());
        window.open_repository("/code/polyphony");
        window.open_first(state.clone());
        assert_eq!(window.warning(), None);
    }
}

/// The two answers can come the other way round (D-97).
#[test]
fn a_pull_request_that_is_there_before_its_repository_is_warned_of_as_one_of_it() {
    let state = warned_565(vec![full()]);
    let mut window = with(&state);
    window.click(DISMISS);
    window.click(PICK);
    let repository = window.choose_while_there("/code/copy");
    let asked = window.open_row(ROW_128);
    window.pull_request(asked, Ok(state));
    window.repository(repository, "/code/copy", Ok(()));
    let asked = window.list_asked();
    window.list(asked, Ok(commits(30)));
    assert!(window.is_on("#565"));
    assert!(window.says(FULL));
    // And its map has the name of that one.
    window.click("Map");
    assert_eq!(window.here(), "You are in copy");
    window.click(DISMISS);
    window.open_state(warned_565(vec![full()]));
    assert_eq!(window.warning(), None);
}

/// What was dismissed of a Repository is brought up to date by its own opening, also when that
/// answer comes before the one of the Repository.
#[test]
fn a_file_that_was_gone_by_then_is_told_when_it_comes_back() {
    let mut window = with(&state_565());
    window.open_repository("/code/copy");
    window.open_first(warned_565(vec![aside_1()]));
    window.click(DISMISS);
    window.open_repository("/code/polyphony");
    window.open_first(state_565());

    window.click(PICK);
    let repository = window.choose_while_there("/code/copy");
    let asked = window.open_row(ROW_128);
    window.pull_request(asked, Ok(state_565()));
    window.repository(repository, "/code/copy", Ok(()));
    let asked = window.list_asked();
    window.list(asked, Ok(commits(30)));
    window.open_state(warned_565(vec![aside_1()]));
    assert!(window.says(ASIDE_1));
}

/// The same sentence can be true of the same Commits in the Repository before, where nobody has
/// seen it.
#[test]
fn one_dismissed_before_the_answer_of_its_repository_is_put_down_to_that_one() {
    let state = warned_565(vec![unreadable(0, 3)]);
    let mut window = with(&state_565());
    window.click(PICK);
    let repository = window.choose_while_there("/code/copy");
    let asked = window.open_row(ROW_128);
    window.pull_request(asked, Ok(state.clone()));
    window.click(DISMISS);
    window.repository(repository, "/code/copy", Ok(()));
    let asked = window.list_asked();
    window.list(asked, Ok(commits(30)));
    assert_eq!(window.warning(), None);
    window.open_state(state.clone());
    assert_eq!(window.warning(), None);
    window.open_repository("/code/polyphony");
    window.open_first(state);
    assert!(window.says(THREE));
}

#[test]
fn with_no_room_beside_the_sentence_the_button_stands_below_it() {
    let mut window = with(&warned_565(vec![unreadable(0, 3), aside_1()]));
    for (width, is_beside) in [
        (1440.0, true),
        (700.0, true),
        (500.0, false),
        (380.0, false),
    ] {
        window.resize([width, 700.0]);
        let drawn = window.drawn();
        let line = drawn.iter().find(|(text, ..)| text.starts_with("3 marks"));
        let (_, sentence, _) = line.unwrap();
        assert!(!window.is_cut("3 marks"), "{width}");
        let button = window.button(DISMISS).rect();
        assert_eq!(button.min.y < sentence.max.y, is_beside, "{width}");
        assert!(button.max.x <= width && sentence.max.x <= width);
        assert!(button.max.y < window.top_of_the_steps());
    }
    // The button is whole, and the count makes way for it.
    for (width, more) in [(380.0, true), (300.0, false), (250.0, false)] {
        window.resize([width, 700.0]);
        assert_eq!(window.tells("and 1 more"), more);
        assert!(window.button(DISMISS).rect().max.x <= width);
    }
}

#[test]
fn it_stays_dismissed_on_the_way_to_the_list_and_back_and_is_told_after_the_next_start() {
    let state = warned_565(vec![full(), aside_1()]);
    let mut window = with(&state);
    window.click(DISMISS);
    window.click(PICK);
    assert_eq!(window.warning(), None);
    window.click("Back to #565");
    assert!(window.says(ASIDE_1));
    let changed = PullRequestState::clone(&state);
    window.answer(|shell, _| shell.update(changed));
    assert!(window.says(ASIDE_1));
    assert!(with(&state).says(FULL));
}

#[test]
fn why_a_mark_cannot_be_kept_is_whole_in_a_narrow_window_too() {
    let state = state_565();
    for width in [1440.0, 800.0] {
        let mut window = with(&state);
        window.resize([width, 700.0]);
        window.click("Understood");
        let refused = CommandError::NotKept(StateError::SlotsChanged);
        window.answer(|shell, notes| shell.answered(notes.last(), Err(refused)));
        let drawn = window.drawn();
        let line = drawn
            .iter()
            .find(|(text, ..)| text.contains("to your marks"));
        let (_, place, seen) = line.unwrap();
        assert!(!window.is_cut("This change to your marks"), "{width}");
        assert!(place.max.x <= window.part(Role::Group, "Diff of Step 1 of 3").min.x);
        assert!(place.max.y <= window.button("Back").rect().min.y, "{place}");
        assert_eq!(window.button("Back").rect().min.y - place.max.y, 10.0);
        assert!(seen.contains_rect(*place));

        // A reason on one row stands nearer to the buttons than to what is above.
        window.click("Understood");
        window.answer(|shell, notes| shell.answered(notes.last(), Err(CommandError::NotOpen)));
        let place = window.place_of("that Pull request is not the open one");
        assert_eq!(window.button("Back").rect().min.y - place.max.y, 19.0);
    }
}

mod security {
    use super::*;

    #[test]
    fn a_mark_that_turns_text_around_stands_as_its_number() {
        let odd = "/data/\u{202e}a\nb";
        for warning in [aside(odd), unusable(odd)] {
            let window = with(&warned_565(vec![warning]));
            let told = window.warning().unwrap();
            assert!(told.contains("/data/[U+202E]a[U+000A]b"), "{told}");
            let drawn = window.drawn();
            let is_drawn = |text: &str| drawn.iter().any(|(drawn, ..)| drawn.contains(text));
            assert!(is_drawn("/data/[U+202E]a[U+000A]b"));
            assert!(!is_drawn("\u{202e}"));
        }
    }

    #[test]
    fn a_long_path_keeps_its_end_and_a_long_reason_leaves_what_it_means_in_four_rows() {
        let path = PathBuf::from("/a/long/way/down".repeat(30)).join("state.damaged-1.sqlite");
        let window = with(&warned_565(vec![OpenWarning::StateSetAside(path)]));
        let told = window.warning().unwrap();
        assert!(told.contains("moved to …") && told.contains("/state.damaged-1.sqlite and"));

        let reason = "no room is left on this disk, ".repeat(100);
        let mut window = with(&warned_565(vec![unusable(&reason)]));
        window.resize([800.0, 600.0]);
        assert!(window.warning().unwrap().contains(&reason));
        let drawn = window.drawn();
        let line = drawn
            .iter()
            .find(|(text, ..)| text.starts_with("New marks"));
        let (_, place, _) = line.unwrap();
        let button = window.button(DISMISS).rect();
        assert!(place.height() < 4.5 * 18.0 && place.max.x < button.min.x);
        assert!(place.max.y <= window.top_of_the_steps());
        assert!(button.max.x <= 780.0);
    }
}

/// The smallest window you can make (FU-0069).
#[test]
fn every_button_is_whole_in_the_smallest_window() {
    let long = "no room is left on this disk, ".repeat(100);
    let mut window = with(&warned_565(vec![unusable(&long), aside_1()]));
    window.resize(app::wire::SMALLEST);
    for key in [Key::Plus, Key::Equals] {
        window.press_with(Modifiers::COMMAND, key);
    }
    assert_eq!(window.zoom().to_bits(), 1.0_f32.to_bits());
    assert_eq!(window.assert_buttons_whole(), 12);
    window.click("Map");
    assert_eq!(window.assert_buttons_whole(), 15);
    let steps = window.part(Role::ListBox, "Map").min.x;
    for name in ["Back", "Next step", "Understood"] {
        let button = window.button(name).rect();
        assert!(button.min.x >= 0.0 && button.max.x <= steps, "{name}");
    }
    window.click(PICK);
    assert_eq!(window.assert_buttons_whole(), 4);
    window.click(super::opening::DIAGNOSTICS);
    assert_eq!(window.assert_buttons_whole(), 1);
}

#[test]
fn a_window_of_any_size_draws_the_warning() {
    let all = vec![full(), unreadable(1, 3), aside_1()];
    let mut window = with(&warned_565(all));
    for size in [
        [1.0, 1.0],
        [40.0, 300.0],
        [300.0, 40.0],
        [300.0, 90.0],
        [500.0, 400.0],
    ] {
        window.resize(size);
        window.press(Key::Tab);
    }
    window.resize([1440.0, 900.0]);
    assert!(window.says(FULL));
}

#[test]
fn a_warning_matches_the_stored_image() {
    let mut window = with(&warned_565(vec![unreadable(1, 3), aside_1()]));
    window.serve_diff();
    let color = window.color_of("and 1 more");
    assert_eq!(color, look::SECONDARY_TEXT);
    window.assert_matches_stored("warning");
}

mod claude_cannot_connect {
    use super::*;

    const ANOTHER_ORRERY: &str = "Claude can't connect: another Orrery is running, and Claude can \
        only talk to that one.";

    /// The list, in a window that was told so before anything was open.
    fn told(why: SocketError) -> Window {
        let mut window = super::super::window::window();
        window.answer(|shell, _| shell.claude_cannot_connect(&why));
        window.open_with(commits(30));
        window
    }

    #[test]
    fn it_stands_above_the_open_pull_request_until_it_is_dismissed() {
        let mut window = told(SocketError::AlreadyListening);
        assert_eq!(window.warning(), None, "nobody needs it on the list");
        window.open_first(state_565());
        assert!(window.says(ANOTHER_ORRERY), "{:?}", window.warning());
        assert!(window.is_said_aloud(ANOTHER_ORRERY));
        assert_eq!(window.focused().as_deref(), Some("Steps"));
        // On the next one too, until you dismiss it. Then in no other Repository either.
        window.open_state(pull_request("Another (#566)", 'c'));
        assert!(window.says(ANOTHER_ORRERY));
        window.click(DISMISS);
        assert_eq!(window.warning(), None);
        assert_eq!(window.focused().as_deref(), Some("Steps"));
        window.open_state(state_565());
        assert_eq!(window.warning(), None);
        window.open_repository("/code/orrery");
        window.open_first(state_565());
        assert_eq!(window.warning(), None);
    }

    #[test]
    fn it_comes_after_what_is_about_your_marks_and_counts_among_the_others() {
        let mut window = told(SocketError::AlreadyListening);
        window.open_first(warned_565(vec![aside_1(), full()]));
        for (sentence, more) in [
            (FULL, Some("and 2 more")),
            (ASIDE_1, Some("and 1 more")),
            (ANOTHER_ORRERY, None),
        ] {
            assert!(window.says(sentence), "{:?}", window.warning());
            let told = window.told();
            let told = told.iter().find(|told| told.starts_with("and "));
            assert_eq!(told.map(String::as_str), more);
            window.click(DISMISS);
        }
        assert_eq!(window.warning(), None);
    }

    #[test]
    fn the_reason_is_in_the_words_of_the_socket_with_the_numbers_of_its_marks() {
        let path = SocketError::InTheWay("/data/\u{202E}a/narrator.sock".into());
        let mut window = told(path);
        window.open_first(state_565());
        let sentence = "Claude can't connect: something else is at /data/[U+202E]a/narrator.sock, \
            and was left as it is.";
        assert!(window.says(sentence), "{:?}", window.warning());
    }
}
