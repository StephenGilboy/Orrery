//! Naming a Pull request, waiting for it and what comes of it, with every answer that can come
//! late (D-97).

use core_rules::model::{CommitId, ModelError, Problem};
use egui::{Key, Modifiers};
use service::api::commands::OpenPullRequestError;
use service::api::queries::CommitsError;
use service::api::{CommitError, PullRequestNumber, PullRequestState, RepoError};
use service::open::OpenError;

use super::answers::{Made, Making, pull_request_565};
use super::window::{Ask, FIELD, Window, commit, commits, window, window_of};
use super::{ANOTHER, not_a_repository};
use app::look;

const BACK: &str = "Back to the list";
pub const DIAGNOSTICS: &str = "Diagnostics";
pub const PICK: &str = "Pick another pull request";
pub const ROW_129: &str = "#129, Change 129, 0000129";
pub const ROW_128: &str = "#128, Change 128, 0000128";

/// One with this title, and a head made of this digit.
pub fn pull_request(title: &str, head: char) -> PullRequestState {
    let mut making = Making::of(vec![Made::counted("src/lib.rs", 1, 2)]);
    making.title = title.to_owned();
    making.head = head;
    making.state()
}

fn number(number: u64) -> PullRequestNumber {
    PullRequestNumber::new(number.try_into().unwrap())
}

fn repo(error: RepoError) -> CommitsError {
    CommitsError::Commit(CommitError::Repo(error))
}

/// The list with #128 open, which you left for the list.
pub fn with_one_open() -> Window {
    let mut window = Window::with(commits(30));
    let asked = window.open_row(ROW_128);
    window.pull_request(asked, Ok(pull_request("One (#128)", 'b')));
    window.click(PICK);
    let asked = window.list_asked();
    window.list(asked, Ok(commits(30)));
    window
}

fn is_on_the_list(window: &Window) -> bool {
    window.tells("Pick a pull request")
}

mod choosing {
    use super::*;

    #[test]
    fn a_click_and_return_open_a_commit_of_the_list() {
        for is_by_key in [true, false] {
            let mut window = Window::with(commits(30));
            let asked = if is_by_key {
                window.tab_to("Commits");
                window.press(Key::ArrowDown);
                window.press(Key::Enter);
                window.asked_one()
            } else {
                window.click_row(ROW_128);
                window.asked_one()
            };
            let Ask::PullRequest(asked, head) = asked else {
                panic!("{asked:?}");
            };
            assert_eq!(head, commits(30)[1].id);
            assert_eq!(window.told(), ["Opening #128", "Change 128"]);
            window.pull_request(asked, Ok(pull_request("Change 128 (#128)", 'b')));
            assert!(window.is_on("#128") && window.tells("polyphony"));
            assert!(window.has_a_ring());
            assert_eq!(window.asked(), []);
        }
    }

    #[test]
    fn return_opens_the_row_that_was_selected_when_it_was_pressed() {
        let mut window = Window::with(commits(30));
        window.tab_to("Commits");
        window.press_at_once(&[Key::ArrowDown, Key::Enter, Key::ArrowDown]);
        assert_eq!(window.told(), ["Opening #128", "Change 128"]);
    }

    #[test]
    fn an_empty_field_is_looked_for_too_and_the_answer_says_what_an_id_needs() {
        let mut window = Window::with(commits(3));
        window.press(Key::Enter);
        let Ask::Find(asked, text) = window.asked_one() else {
            panic!("it is not looked for");
        };
        assert_eq!(text, "");
        window.found(asked, Err(repo(RepoError::TooShort(text))));
        assert!(window.tells("An id needs at least four characters."));
    }

    #[test]
    fn a_commit_without_a_number_is_called_by_the_start_of_its_id() {
        let mut window = Window::with(vec![commit(7, "Written on main")]);
        window.click_row("Written on main, 0000007");
        assert_eq!(window.told(), ["Opening 0000007", "Written on main"]);
    }

    #[test]
    fn what_is_typed_is_looked_for_by_return_and_by_the_button_and_then_opened() {
        for is_by_key in [true, false] {
            let mut window = Window::with(commits(30));
            assert_eq!(window.focused().as_deref(), Some(FIELD));
            assert!(window.has_a_ring());
            window.type_in("  #565 ");
            if is_by_key {
                window.press(Key::Enter);
            } else {
                window.click("Open");
            }
            let Ask::Find(asked, text) = window.asked_one() else {
                panic!("it is not looked for");
            };
            assert_eq!(text, "#565");
            assert!(window.tells("Looking for #565") && is_on_the_list(&window));
            assert_eq!(window.rows().len(), 30);
            let focused = if is_by_key { FIELD } else { "Open" };
            assert_eq!(window.focused().as_deref(), Some(focused));

            let state = pull_request_565().state();
            let head = state.id().head.clone();
            window.found(asked, Ok(head.clone()));
            let Ask::PullRequest(asked, opened) = window.asked_one() else {
                panic!("it is not opened");
            };
            assert_eq!(opened, head);
            assert_eq!(window.told(), ["Opening #565"]);
            window.pull_request(asked, Ok(state));
            window.click(PICK);
            // What you typed is done with.
            assert_eq!(window.typed(), "");
            assert!(window.buttons().contains(&"Back to #565".to_owned()));
        }
    }

    #[test]
    fn what_was_found_has_the_name_and_title_of_the_list_or_else_the_start_of_its_id() {
        let mut window = Window::with(commits(30));
        let asked = window.find("0000128");
        window.found(asked, Ok(commits(30)[1].id.clone()));
        assert_eq!(window.told(), ["Opening #128", "Change 128"]);

        let mut window = Window::with(commits(30));
        let asked = window.find("abcd");
        let id = CommitId::new(&"abcd".repeat(10)).unwrap();
        window.found(asked, Ok(id));
        assert_eq!(window.told(), ["Opening abcdabc"]);
    }

    #[test]
    fn every_reason_why_nothing_is_found_leaves_you_on_the_list_with_what_you_typed() {
        let id = |digit: &str| CommitId::new(&digit.repeat(40)).unwrap();
        let hint = "For a pull request's number, write #1234.";
        let reasons = [
            (
                "abcd",
                repo(RepoError::UnknownCommit("abcd".to_owned())),
                "No commit here has an id that starts with abcd.".to_owned(),
            ),
            (
                "1234",
                repo(RepoError::UnknownCommit("1234".to_owned())),
                format!("No commit here has an id that starts with 1234. {hint}"),
            ),
            (
                "0123",
                repo(RepoError::UnknownCommit("0123".to_owned())),
                "No commit here has an id that starts with 0123.".to_owned(),
            ),
            (
                "12a",
                repo(RepoError::TooShort("12a".to_owned())),
                "An id needs at least four characters.".to_owned(),
            ),
            (
                "12",
                repo(RepoError::TooShort("12".to_owned())),
                "An id needs at least four characters. For a pull request's number, write #12."
                    .to_owned(),
            ),
            (
                "abcd",
                repo(RepoError::AmbiguousId {
                    id: "abcd".to_owned(),
                    candidates: vec![id("a"), id("b"), id("c")],
                }),
                "3 commits have an id that starts with abcd. Type more of it.".to_owned(),
            ),
            (
                "#12",
                CommitError::UnknownPullRequest(number(12)).into(),
                "No commit in the history that is here has the number #12.".to_owned(),
            ),
            (
                "#12",
                CommitError::TooManyBytes.into(),
                "#12 isn't among the newest commits. If it is an older one, you can open it by its id."
                    .to_owned(),
            ),
            (
                "#x",
                CommitsError::NotANumber("#x".to_owned()),
                "#x is not # and a number, such as #565.".to_owned(),
            ),
            (
                "#12",
                CommitError::CannotReadHead("HEAD makes no sense").into(),
                "#12 can't be opened: the history can't be listed: HEAD makes no sense."
                    .to_owned(),
            ),
            (
                "abcd",
                CommitsError::NoRepository,
                "abcd can't be opened: no Repository is open.".to_owned(),
            ),
        ];
        for (text, error, told) in reasons {
            let mut window = Window::with(commits(30));
            let asked = window.find(text);
            window.found(asked, Err(error));
            assert_eq!(window.told().last(), Some(&told));
            assert!(window.is_said_aloud(&told));
            assert_eq!(window.color_of(&told), look::REMOVED_TEXT);
            assert!(is_on_the_list(&window));
            assert_eq!(window.typed(), text);
            assert_eq!(window.focused().as_deref(), Some(FIELD));
            assert_eq!(window.rows().len(), 30);
            assert_eq!(window.asked(), []);
        }
    }

    /// The path of a big File pasted by mistake, say.
    #[test]
    fn the_field_takes_200_letters_and_is_told_with_what_stands_above_it() {
        let mut window = Window::with(commits(3));
        window.type_in(&"a".repeat(300));
        assert_eq!(window.typed(), "a".repeat(200));
        assert!(window.tells(FIELD));
        window.press(Key::Enter);
        let asked = window.asked();
        assert!(matches!(&asked[..], [Ask::Find(_, text)] if text.len() == 200));
        let place = window.place_of(&format!("Looking for {}", "a".repeat(200)));
        assert!(place.width() <= 880.0);
    }

    #[test]
    fn tab_goes_through_all_of_the_list_with_a_line_around_each() {
        let mut window = with_one_open();
        let stops = [
            FIELD,
            "Open",
            "Commits",
            "Back to #128",
            DIAGNOSTICS,
            ANOTHER,
            FIELD,
        ];
        for name in stops {
            assert_eq!(window.focused().as_deref(), Some(name));
            assert!(window.has_a_ring(), "{name}");
            window.press(Key::Tab);
        }
        for name in [FIELD, ANOTHER, DIAGNOSTICS, "Back to #128", "Commits"] {
            window.press_with(Modifiers::SHIFT, Key::Tab);
            assert_eq!(window.focused().as_deref(), Some(name));
        }
    }

    #[test]
    fn a_letter_in_the_field_does_not_move_the_list_nor_the_arrows() {
        let mut window = Window::with(commits(30));
        window.type_in("abcd");
        window.press(Key::ArrowDown);
        window.press(Key::PageDown);
        assert_eq!(window.selected().0, ROW_129);
        assert_eq!(window.focused().as_deref(), Some(FIELD));
    }
}

mod waiting {
    use super::*;

    #[test]
    fn while_it_opens_the_window_says_which_and_the_way_back_calls_it_off() {
        for key in [Key::Escape, Key::Enter] {
            let mut window = Window::with(commits(30));
            window.open_row(ROW_128);
            assert!(window.is_said_aloud("Opening #128"));
            assert_eq!(window.buttons(), [BACK]);
            assert_eq!(window.focused().as_deref(), Some(BACK));
            assert!(window.has_a_ring());
            window.press(Key::Tab);
            assert_eq!(window.focused().as_deref(), Some(BACK));
            if key == Key::Enter {
                window.assert_matches_stored("opening");
            }
            window.press(key);
            assert!(matches!(
                window.asked()[..],
                [Ask::CallOff, Ask::History(_)]
            ));
            assert_eq!(window.told(), ["polyphony", "Pick a pull request", FIELD]);
            assert_eq!(window.rows().len(), 30);
            assert_eq!(window.selected(), (ROW_128.to_owned(), true));
            assert_eq!(window.focused().as_deref(), Some(FIELD));
        }
    }

    #[test]
    fn a_failure_leads_back_to_where_you_chose_it_with_the_reason() {
        let problem = |place: &str| Problem {
            what: "it is too large".to_owned(),
            place: place.to_owned(),
            count: std::num::NonZeroU32::MIN,
        };
        let empty = |problems| OpenError::EmptyChange { problems };
        let changes_nothing = "it changes nothing that can be shown.";
        let id = commits(1)[0].id.clone();
        let reasons: [(OpenPullRequestError, String); 8] = [
            (
                OpenError::NoParent(id).into(),
                "there is no commit before it to compare it with.".to_owned(),
            ),
            (empty(vec![]).into(), changes_nothing.to_owned()),
            (
                empty(vec![problem("a/b.rs")]).into(),
                format!("{changes_nothing} 1 thing was left out, in a/b.rs: it is too large."),
            ),
            (
                empty(vec![problem("a/b.rs"), problem("c.rs")]).into(),
                format!(
                    "{changes_nothing} 2 things were left out, the first in a/b.rs: it is too large."
                ),
            ),
            (
                OpenError::Commit(CommitError::TooManyBytes).into(),
                "the commit itself is over 2 MB.".to_owned(),
            ),
            (
                OpenPullRequestError::CalledOff,
                "something else was opened instead.".to_owned(),
            ),
            (
                OpenPullRequestError::NoRepository,
                "no Repository is open.".to_owned(),
            ),
            (
                OpenError::Repo(RepoError::Damaged("abc".to_owned())).into(),
                "the object abc is damaged.".to_owned(),
            ),
        ];
        for (error, reason) in reasons {
            let mut window = Window::with(commits(30));
            let asked = window.open_row(ROW_128);
            window.pull_request(asked, Err(error));
            let told = format!("#128 can't be opened: {reason}");
            assert_eq!(window.told().last(), Some(&told));
            assert!(window.is_said_aloud(&told));
            assert_eq!(window.focused().as_deref(), Some("Commits"));
            assert_eq!(window.selected(), (ROW_128.to_owned(), true));
            assert!(matches!(window.asked_one(), Ask::History(_)));
        }
    }

    #[test]
    fn a_failure_of_what_was_typed_leads_back_to_the_field() {
        let mut window = Window::with(commits(30));
        let asked = window.find("#565");
        window.found(asked, Ok(commits(1)[0].id.clone()));
        let asked = window.is_opening();
        window.pull_request(asked, Err(OpenPullRequestError::CalledOff));
        assert_eq!(window.focused().as_deref(), Some(FIELD));
        assert_eq!(window.typed(), "#565");
    }

    #[test]
    fn a_new_ask_takes_the_reason_away() {
        let mut window = Window::with(commits(30));
        let asked = window.open_row(ROW_128);
        window.pull_request(asked, Err(OpenPullRequestError::CalledOff));
        let asked = window.open_row(ROW_129);
        window.press(Key::Escape);
        assert_eq!(window.told(), ["polyphony", "Pick a pull request", FIELD]);
        window.pull_request(asked, Err(OpenPullRequestError::CalledOff));
        assert_eq!(window.told(), ["polyphony", "Pick a pull request", FIELD]);
    }

    #[test]
    fn a_list_that_is_read_again_keeps_the_selection_on_the_same_commit() {
        let mut window = with_one_open();
        assert_eq!(window.selected(), (ROW_128.to_owned(), true));
        window.click("Back to #128");
        window.click(PICK);
        assert_eq!(window.rows().len(), 30);
        let asked = window.list_asked();
        // 25 newer ones came in above it.
        window.list(asked, Ok(commits(55)));
        assert_eq!(window.selected(), (ROW_128.to_owned(), true));

        // It is gone, so the newest is selected.
        window.click("Back to #128");
        window.click(PICK);
        let asked = window.list_asked();
        window.list(asked, Ok(commits(20)));
        let row = "#119, Change 119, 0000119".to_owned();
        assert_eq!(window.selected(), (row, true));
    }

    #[test]
    fn when_the_commits_can_not_be_read_again_the_focus_goes_to_the_field() {
        let mut window = Window::with(commits(30));
        let asked = window.open_row(ROW_128);
        window.pull_request(asked, Err(OpenPullRequestError::CalledOff));
        assert_eq!(window.focused().as_deref(), Some("Commits"));
        let asked = window.list_asked();
        window.list(asked, Err(CommitError::TooManyBytes.into()));
        assert_eq!(window.rows().len(), 0);
        assert_eq!(window.focused().as_deref(), Some(FIELD));
        assert!(window.has_a_ring());
    }

    #[test]
    fn the_focus_stays_when_a_line_or_a_button_comes_in() {
        let mut window = Window::with(commits(30));
        let given_up = window.open_row(ROW_128);
        window.press(Key::Escape);
        window.tab_to("Commits");
        window.choose_while_there("/code/notes");
        assert!(window.tells("Opening /code/notes"));
        assert_eq!(window.focused().as_deref(), Some("Commits"));
        window.tab_to(ANOTHER);
        window.pull_request(given_up, Ok(pull_request("One (#128)", 'b')));
        assert_eq!(
            window.buttons(),
            ["Back to #128", DIAGNOSTICS, ANOTHER, "Open"]
        );
        assert_eq!(window.focused().as_deref(), Some(ANOTHER));
    }

    #[test]
    fn a_reason_is_gone_when_you_come_back_to_the_list() {
        let mut window = with_one_open();
        let asked = window.find("#1");
        window.found(asked, Err(CommitsError::NoRepository));
        window.click("Back to #128");
        window.click(PICK);
        assert_eq!(window.told(), ["polyphony", "Pick a pull request", FIELD]);
    }

    #[test]
    fn back_to_the_open_one_asks_for_nothing() {
        let mut window = with_one_open();
        window.click("Back to #128");
        assert!(window.is_on("#128"));
        assert_eq!(window.asked(), []);
    }
}

/// Each pair of asks, with the answers in either order.
mod late_answers {
    use super::*;

    #[test]
    fn a_find_that_is_given_up_opens_nothing_and_says_nothing() {
        type GiveUp = fn(&mut Window);
        let ways: [GiveUp; 4] = [
            |window| {
                window.find("#1");
            },
            |window| {
                window.open_row(ROW_129);
            },
            |window| {
                window.choose("/code/other");
            },
            |window| window.click("Back to #128"),
        ];
        for give_up in ways {
            for is_found in [true, false] {
                let mut window = with_one_open();
                let asked = window.find("#565");
                give_up(&mut window);
                window.asked();
                let before = window.told();
                let how = if is_found {
                    Ok(commits(1)[0].id.clone())
                } else {
                    Err(CommitsError::NoRepository)
                };
                window.found(asked, how);
                assert_eq!(window.told(), before);
                assert_eq!(window.asked(), []);
            }
        }
    }

    #[test]
    fn a_failure_that_was_given_up_is_told_nowhere_when_nothing_is_waited_for() {
        let nothing = ["polyphony", "Pick a pull request", FIELD];
        let mut window = Window::with(commits(30));
        let asked = window.find("#565");
        window.open_row(ROW_129);
        window.press(Key::Escape);
        window.found(asked, Err(CommitsError::NoRepository));
        assert_eq!(window.told(), nothing);

        let asked = window.choose_while_there("/code/other");
        window.open_row(ROW_129);
        window.press(Key::Escape);
        let error = service::api::commands::OpenRepositoryError::CalledOff;
        window.repository(asked, "/code/other", Err(error));
        assert_eq!(window.told(), nothing);
    }

    #[test]
    fn of_two_lists_the_one_that_was_asked_for_last_counts() {
        let mut window = with_one_open();
        window.click("Back to #128");
        window.click(PICK);
        let older = window.list_asked();
        window.click("Back to #128");
        window.click(PICK);
        let newer = window.list_asked();
        window.list(newer, Ok(commits(31)));
        window.list(older, Ok(commits(30)));
        assert_eq!(window.rows().len(), 31);
    }

    #[test]
    fn a_repository_that_opened_ends_a_find_whenever_it_was_asked_for() {
        let mut window = Window::with(commits(30));
        let repository = window.choose("/code/other");
        let asked = window.find("#565");
        window.repository(repository, "/code/other", Ok(()));
        assert!(window.tells("other") && !window.tells("Looking for #565"));
        window.list_asked();
        window.found(asked, Ok(commits(1)[0].id.clone()));
        assert_eq!(window.asked(), []);
    }

    #[test]
    fn looking_for_another_calls_off_a_repository_that_is_opening_but_not_a_find() {
        let mut window = Window::with(commits(30));
        window.choose("/code/other");
        window.type_in("#565");
        window.press(Key::Enter);
        assert!(matches!(window.asked()[..], [Ask::CallOff, Ask::Find(..)]));
        window.press(Key::Enter);
        assert!(matches!(window.asked()[..], [Ask::Find(..)]));
    }

    #[test]
    fn a_commit_chosen_while_a_repository_opens_drops_it_without_a_call_off() {
        let mut window = Window::with(commits(30));
        let repository = window.choose("/code/other");
        let asked = window.open_row(ROW_128);
        let error = service::api::commands::OpenRepositoryError::CalledOff;
        window.repository(repository, "/code/other", Err(error));
        assert_eq!(window.told(), ["Opening #128", "Change 128"]);
        window.pull_request(asked, Ok(pull_request("Change 128 (#128)", 'b')));
        assert!(window.is_on("#128"));
    }

    /// The Pull request is in this Repository, since its start would have dropped it otherwise.
    #[test]
    fn a_repository_that_opened_leaves_a_pull_request_that_was_asked_for_after_it() {
        for is_in_order in [true, false] {
            let mut window = Window::with(commits(30));
            let repository = window.choose("/code/other");
            let asked = window.open_row(ROW_128);
            let state = pull_request("Change 128 (#128)", 'b');
            if is_in_order {
                window.repository(repository, "/code/other", Ok(()));
                assert_eq!(window.told(), ["Opening #128", "Change 128"]);
                assert_eq!(window.focused().as_deref(), Some(BACK));
                window.pull_request(asked, Ok(state));
            } else {
                window.pull_request(asked, Ok(state));
                window.repository(repository, "/code/other", Ok(()));
            }
            assert!(window.is_on("#128") && window.tells("other"));
            window.list_asked();
            window.click(PICK);
            assert!(window.buttons().contains(&"Back to #128".to_owned()));
        }
    }

    #[test]
    fn a_repository_that_opened_closes_a_pull_request_that_was_asked_for_before_it() {
        for is_in_order in [true, false] {
            let mut window = with_one_open();
            let asked = window.open_row(ROW_129);
            let repository = window.choose_while_there("/code/other");
            assert!(is_on_the_list(&window) && window.tells("Opening /code/other"));
            assert_eq!(window.focused().as_deref(), Some(FIELD));
            let state = pull_request("Change 129 (#129)", 'c');
            if is_in_order {
                window.pull_request(asked, Ok(state));
                assert!(window.buttons().contains(&"Back to #129".to_owned()));
                assert!(window.tells("Opening /code/other"));
                window.repository(repository, "/code/other", Ok(()));
            } else {
                window.repository(repository, "/code/other", Ok(()));
                window.pull_request(asked, Ok(state));
            }
            assert!(window.tells("other") && is_on_the_list(&window));
            assert_eq!(window.buttons(), [DIAGNOSTICS, ANOTHER, "Open"]);
            assert_eq!(window.focused().as_deref(), Some(FIELD));
        }
    }

    #[test]
    fn a_folder_that_can_not_be_opened_leaves_the_pull_request_that_was_opening() {
        let mut window = Window::with(commits(30));
        let asked = window.open_row(ROW_128);
        let repository = window.choose_while_there("/code/notes");
        window.repository(
            repository,
            "/code/notes",
            Err(not_a_repository("/code/notes")),
        );
        let reason = "/code/notes is not a git checkout.";
        assert_eq!(window.told().last().unwrap(), reason);
        window.pull_request(asked, Ok(pull_request("Change 128 (#128)", 'b')));
        assert_eq!(window.told().last().unwrap(), reason);
        assert!(window.buttons().contains(&"Back to #128".to_owned()));
    }

    #[test]
    fn of_two_pull_requests_the_later_one_is_open_in_the_end() {
        for is_in_order in [true, false] {
            let mut window = Window::with(commits(30));
            let one = window.open_row(ROW_128);
            window.press(Key::Escape);
            window.asked();
            let other = window.open_row(ROW_129);
            let states = [
                pull_request("Change 128 (#128)", 'b'),
                pull_request("Change 129 (#129)", 'c'),
            ];
            let [of_one, of_other] = states;
            if is_in_order {
                window.pull_request(one, Ok(of_one));
                assert_eq!(window.told(), ["Opening #129", "Change 129"]);
                window.pull_request(other, Ok(of_other));
            } else {
                window.pull_request(other, Ok(of_other));
                window.pull_request(one, Ok(of_one));
            }
            assert!(window.is_on("#129"));
            window.click(PICK);
            assert!(window.buttons().contains(&"Back to #129".to_owned()));
        }
    }

    #[test]
    fn one_that_opened_after_you_went_back_leaves_you_on_the_list_with_a_way_to_it() {
        let mut window = Window::with(commits(30));
        let asked = window.open_row(ROW_128);
        window.press(Key::Escape);
        window.type_in("abc");
        window.pull_request(asked, Ok(pull_request("Change 128 (#128)", 'b')));
        assert!(is_on_the_list(&window));
        assert_eq!(window.typed(), "abc");
        assert_eq!(window.focused().as_deref(), Some(FIELD));
        assert_eq!(
            window.buttons(),
            ["Back to #128", DIAGNOSTICS, ANOTHER, "Open"]
        );
    }

    /// #129 was being stored when it was called off, so the service has it open.
    #[test]
    fn one_that_opened_while_you_are_on_the_one_before_is_shown_in_its_place() {
        let mut window = with_one_open();
        let asked = window.open_row(ROW_129);
        window.press(Key::Escape);
        window.click("Back to #128");
        window.pull_request(asked, Ok(pull_request("Change 129 (#129)", 'c')));
        assert!(window.is_on("#129"));
        window.click(PICK);
        assert!(window.buttons().contains(&"Back to #129".to_owned()));
    }

    #[test]
    fn the_way_back_keeps_the_focus_when_it_leads_to_another_one() {
        let mut window = with_one_open();
        let asked = window.open_row(ROW_129);
        window.press(Key::Escape);
        window.tab_to("Back to #128");
        window.pull_request(asked, Ok(pull_request("Change 129 (#129)", 'c')));
        assert_eq!(window.focused().as_deref(), Some("Back to #129"));
        assert!(window.has_a_ring());
    }

    #[test]
    fn back_to_the_open_one_calls_off_a_repository_which_closes_it_if_it_opened_all_the_same() {
        for has_opened in [true, false] {
            let mut window = with_one_open();
            let asked = window.choose("/code/other");
            window.click("Back to #128");
            assert_eq!(window.asked(), [Ask::CallOff]);
            if has_opened {
                window.repository(asked, "/code/other", Ok(()));
                assert!(is_on_the_list(&window) && window.tells("other"));
                assert_eq!(window.buttons(), [DIAGNOSTICS, ANOTHER, "Open"]);
                assert_eq!(window.focused().as_deref(), Some(FIELD));
            } else {
                let error = service::api::commands::OpenRepositoryError::CalledOff;
                window.repository(asked, "/code/other", Err(error));
                assert!(window.is_on("#128") && window.tells("polyphony"));
                window.click(PICK);
                assert_eq!(window.told(), ["polyphony", "Pick a pull request", FIELD]);
            }
        }
    }

    /// The chooser doesn't stop the window, so you can leave the list while it is open.
    #[test]
    fn a_folder_chosen_on_the_pull_request_leads_to_the_list_that_says_it_is_opening() {
        let mut window = with_one_open();
        window.click(ANOTHER);
        window.click("Back to #128");
        window.choose_while_there("/code/other");
        assert!(is_on_the_list(&window) && window.tells("Opening /code/other"));
        assert!(window.buttons().contains(&"Back to #128".to_owned()));
    }
}

mod security {
    use super::*;

    #[test]
    fn a_mark_in_what_was_typed_a_title_or_a_problem_stands_as_its_number() {
        let mut window = Window::with(vec![commit(1, "Turn\u{202e}ed (#1)")]);
        let asked = window.find("ab\u{202e}cd");
        window.place_of("Looking for ab[U+202E]cd");
        window.found(asked, Err(repo(RepoError::UnknownCommit(String::new()))));
        let told = "No commit here has an id that starts with ab[U+202E]cd.";
        window.place_of(told);
        assert!(window.tells(told));

        let asked = window.open_row("#1, Turn[U+202E]ed, 0000001");
        window.place_of("Turn[U+202E]ed");
        assert!(window.tells("Turn[U+202E]ed"));
        let problem = Problem {
            what: "it is\u{202e} odd".to_owned(),
            place: "a\nb\u{200b}.rs".to_owned(),
            count: std::num::NonZeroU32::MIN,
        };
        let error = OpenError::EmptyChange {
            problems: vec![problem],
        };
        window.pull_request(asked, Err(error.into()));
        let told = window.told().pop().unwrap();
        assert!(
            told.ends_with("in a[U+000A]b[U+200B].rs: it is[U+202E] odd."),
            "{told}"
        );
        window.place_of(&told);
    }

    #[test]
    fn a_title_of_1000_letters_and_a_problem_with_a_path_of_4000_cover_no_button() {
        let title = "wide ".repeat(200).trim_end().to_owned();
        let mut window = Window::with(vec![commit(1, &title)]);
        let row = window.place_of(FIELD).height();
        let asked = window.open_row(&format!("{title}, 0000001"));
        let place = window.place_of(&title);
        assert!(place.width() <= 560.0);
        assert!((place.height() - 3.0 * row).abs() < 1.0);
        assert!(place.max.y < window.button(BACK).rect().min.y);
        let problem = Problem {
            what: "it is too large".to_owned(),
            place: "folder/".repeat(570),
            count: std::num::NonZeroU32::MIN,
        };
        let error = OpenError::EmptyChange {
            problems: vec![problem],
        };
        window.pull_request(asked, Err(error.into()));
        let place = window.place_of(&window.told().pop().unwrap());
        assert!(place.min.y > window.button("Open").rect().max.y);
        assert!(place.max.y < window.place_of("0000001").min.y);
    }
}

#[test]
fn a_window_of_any_size_draws_every_screen_of_these() {
    for size in [[1.0, 1.0], [40.0, 300.0], [300.0, 40.0], [500.0, 400.0]] {
        let mut window = window_of(size);
        window.open_with(commits(30));
        window.tab_to("Commits");
        window.press(Key::Enter);
        let asked = window.is_opening();
        window.pull_request(asked, Ok(pull_request("One (#129)", 'b')));
        window.press(Key::Enter);
        window.press(Key::Tab);
    }
}

/// No Commit is known that brings it, and it still has words.
#[test]
fn an_error_with_no_words_of_its_own_gives_its_reason() {
    let mut window = window();
    window.open_with(commits(1));
    let asked = window.open_row("#100, Change 100, 0000100");
    let error = CommitId::new("x").unwrap_err();
    let reason = format!("#100 can't be opened: the Snapshot does not fit together: {error}.");
    let error: ModelError = error;
    window.pull_request(asked, Err(OpenError::Snapshot(error).into()));
    assert_eq!(window.told().last(), Some(&reason));
}
