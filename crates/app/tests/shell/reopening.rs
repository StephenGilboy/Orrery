//! What was open last opens again at the start (D-106).

use core_rules::model::CommitId;
use egui::Key;
use service::api::RepoError;
use service::api::commands::{OpenPullRequestError, OpenRepositoryError};
use service::open::OpenError;

use super::open::state_565;
use super::opening::{ROW_128, pull_request};
use super::window::{Ask, Window, commits, window};
use super::{ANOTHER, OPEN, WHAT_IT_DOES};

const FOLDER: &str = "/code/polyphony";

fn head() -> CommitId {
    CommitId::new(&"b".repeat(40)).unwrap()
}

/// The first screen, while the last Repository opens. This Pull request comes after it.
fn reopening(head: Option<CommitId>) -> (Window, app::shell::Asked) {
    let mut window = window();
    window.answer(|shell, ask| shell.reopen(FOLDER.as_ref(), head, ask));
    let Ask::Repository(asked, folder) = window.asked_one() else {
        panic!("nothing opens");
    };
    assert_eq!(folder, std::path::Path::new(FOLDER));
    assert_eq!(
        window.told(),
        ["Orrery", WHAT_IT_DOES, "Opening /code/polyphony"]
    );
    (window, asked)
}

#[test]
fn the_pull_request_opens_right_after_its_repository_without_the_list_in_between() {
    let (mut window, asked) = reopening(Some(head()));
    window.repository(asked, FOLDER, Ok(()));
    assert_eq!(window.told(), ["Opening bbbbbbb"]);
    let asked = window.asked();
    let [Ask::History(_), Ask::PullRequest(asked, of)] = &asked[..] else {
        panic!("{asked:?}");
    };
    assert_eq!(*of, head());
    window.pull_request(*asked, Ok(state_565()));
    assert!(window.is_on("#565") && window.has_a_ring());
    assert!(window.tells("polyphony"));
    assert_eq!(window.asked(), []);
}

#[test]
fn without_a_pull_request_the_list_comes() {
    let (mut window, asked) = reopening(None);
    window.repository(asked, FOLDER, Ok(()));
    let asked = window.list_asked();
    window.list(asked, Ok(commits(30)));
    assert_eq!(window.rows().len(), 30);
}

#[test]
fn a_repository_that_cannot_open_leaves_the_first_screen_with_the_reason() {
    let (mut window, asked) = reopening(Some(head()));
    let gone = OpenRepositoryError::Repo(RepoError::NotARepository(FOLDER.into()));
    window.repository(asked, FOLDER, Err(gone));
    let reason = "/code/polyphony is not a git checkout.";
    assert_eq!(window.told(), ["Orrery", WHAT_IT_DOES, reason]);
    assert_eq!(window.focused().as_deref(), Some(OPEN));
    assert_eq!(window.asked(), []);
}

#[test]
fn a_pull_request_that_cannot_open_leads_to_the_list_with_the_reason() {
    let (mut window, asked) = reopening(Some(head()));
    window.repository(asked, FOLDER, Ok(()));
    let asked = window.is_opening();
    let gone = OpenPullRequestError::Open(OpenError::NoParent(head()));
    window.pull_request(asked, Err(gone));
    let reason = "bbbbbbb can't be opened: there is no commit before it to compare it with.";
    assert!(window.tells("Pick a pull request") && window.tells(reason));
    let asked = window.list_asked();
    window.list(asked, Ok(commits(30)));
    let asked = window.open_row(ROW_128);
    window.pull_request(asked, Ok(pull_request("One (#128)", 'c')));
    assert!(window.is_on("#128"));
}

#[test]
fn of_a_long_path_the_end_is_said() {
    let folder = format!("/{}/polyphony", "a".repeat(300));
    let mut window = window();
    window.answer(|shell, ask| shell.reopen(folder.as_ref(), None, ask));
    let end = format!("Opening …{}/polyphony", "a".repeat(189));
    assert_eq!(window.told(), ["Orrery", WHAT_IT_DOES, &end]);
}

#[test]
fn while_you_choose_a_folder_it_goes_on_and_the_folder_takes_its_place() {
    let (mut window, asked) = reopening(Some(head()));
    window.press(Key::Enter);
    assert_eq!(window.asked(), [Ask::Folder]);
    window.repository(asked, FOLDER, Ok(()));
    let asked = window.asked();
    let [Ask::History(_), Ask::PullRequest(asked, _)] = &asked[..] else {
        panic!("{asked:?}");
    };
    window.pull_request(*asked, Ok(state_565()));
    assert!(window.is_on("#565"));
    window.choose_while_there("/code/other");
    assert!(window.tells("Opening /code/other"));
}

#[test]
fn once_you_have_asked_for_something_nothing_reopens() {
    let mut choosing = window();
    choosing.press(Key::Enter);
    let mut opening = window();
    opening.choose("/code/other");
    let mut open = Window::with(commits(30));
    for window in [&mut choosing, &mut opening, &mut open] {
        window.asked();
        let told = window.told();
        window.answer(|shell, ask| shell.reopen(FOLDER.as_ref(), Some(head()), ask));
        assert_eq!(window.asked(), []);
        assert_eq!(window.told(), told);
    }
}

#[test]
fn a_folder_that_you_choose_meanwhile_takes_its_place_and_its_pull_request_stays_closed() {
    let (mut window, last) = reopening(Some(head()));
    let chosen = window.choose("/code/other");
    window.repository(last, FOLDER, Ok(()));
    assert!(window.tells("polyphony") && window.tells("Opening /code/other"));
    let asked = window.asked();
    assert!(matches!(&asked[..], [Ask::History(_)]), "{asked:?}");
    window.repository(chosen, "/code/other", Ok(()));
    let asked = window.asked();
    assert!(matches!(&asked[..], [Ask::History(_)]), "{asked:?}");
    assert!(window.tells("other"));
    assert!(window.buttons().contains(&ANOTHER.to_owned()));
}
