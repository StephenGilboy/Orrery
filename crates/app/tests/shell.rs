//! The window before and around the three panes, drawn with no display and against answers
//! written in the test. The real service is in walkthrough.rs.
#![cfg(test)]

#[path = "shell/about.rs"]
mod about;
#[path = "panels/answers.rs"]
mod answers;
#[path = "shell/beside.rs"]
mod beside;
#[path = "panels/changes.rs"]
mod changes;
#[path = "shell/diagnostics.rs"]
mod diagnostics;
#[path = "shell/followed.rs"]
mod followed;
#[path = "shell/inside.rs"]
mod inside;
#[path = "../../core/tests/insides/mod.rs"]
mod insides;
#[path = "shell/open.rs"]
mod open;
#[path = "shell/open_map.rs"]
mod open_map;
#[path = "shell/opening.rs"]
mod opening;
#[path = "shell/reopening.rs"]
mod reopening;
#[path = "shell/said.rs"]
mod said;
#[path = "shell/start.rs"]
mod start;
#[path = "shell/to_map.rs"]
mod to_map;
#[path = "shell/together.rs"]
mod together;
#[path = "shell/touched.rs"]
mod touched;
#[path = "../../core/tests/insides/tree.rs"]
mod tree;
#[path = "shell/walked.rs"]
mod walked;
#[path = "shell/warnings.rs"]
mod warnings;
#[path = "shell/window.rs"]
mod window;

use app::look;
use app::shell::{NoChooser, choose_folder};
use core_rules::model::CommitId;
use egui::{Key, Modifiers};
use service::api::commands::OpenRepositoryError;
use service::api::queries::CommitsError;
use service::api::{CommitError, RepoError};
use service::folder::FolderError;

use opening::DIAGNOSTICS;
use window::{Ask, FIELD, Window, commit, commits, window, window_of};

const OPEN: &str = "Open a repository";
const ANOTHER: &str = "Open another repository";
const WHAT_IT_DOES: &str = "Orrery reads a git checkout on this Mac. It never changes it.";

fn not_a_repository(folder: &str) -> OpenRepositoryError {
    OpenRepositoryError::Repo(RepoError::NotARepository(folder.into()))
}

mod the_first_screen {
    use super::*;

    #[test]
    fn at_the_first_launch_there_is_one_button_with_the_focus_and_nothing_else_to_act_on() {
        let mut window = window();
        assert_eq!(window.buttons(), [OPEN]);
        assert_eq!(window.told(), ["Orrery", WHAT_IT_DOES]);
        assert_eq!(window.asked(), []);
        for _ in 0..3 {
            assert_eq!(window.focused().as_deref(), Some(OPEN));
            assert!(window.has_a_ring());
            window.press(Key::Tab);
        }
        window.assert_matches_stored("first");
    }

    #[test]
    fn a_click_and_return_ask_for_a_folder_and_a_press_while_the_chooser_is_open_does_not() {
        let mut window = window();
        window.press(Key::Enter);
        assert_eq!(window.asked(), [Ask::Folder]);
        window.click(OPEN);
        assert_eq!(window.asked(), []);
        window.answer(|shell, ask| shell.chosen(Ok(None), ask));
        window.click(OPEN);
        assert_eq!(window.asked(), [Ask::Folder]);
    }

    #[test]
    fn when_the_chooser_is_closed_then_the_screen_is_as_before_with_no_reason() {
        let mut window = window();
        let asked = window.choose("/code/notes");
        window.repository(asked, "/code/notes", Err(not_a_repository("/code/notes")));
        window.click(OPEN);
        assert_eq!(window.asked(), [Ask::Folder]);
        window.answer(|shell, ask| shell.chosen(Ok(None), ask));
        assert_eq!(window.told(), ["Orrery", WHAT_IT_DOES]);
        assert_eq!(window.buttons(), [OPEN]);
        assert_eq!(window.asked(), []);
    }

    #[test]
    fn a_folder_that_is_no_checkout_is_told_in_one_sentence_and_the_screen_stays() {
        let mut window = window();
        let asked = window.choose("/code/notes");
        let opening = "Opening /code/notes";
        assert!(window.tells(opening));
        assert_eq!(window.color_of(opening), look::SECONDARY_TEXT);
        assert_eq!(window.buttons(), [OPEN]);
        window.repository(asked, "/code/notes", Err(not_a_repository("/code/notes")));
        let reason = "/code/notes is not a git checkout.";
        assert_eq!(window.told(), ["Orrery", WHAT_IT_DOES, reason]);
        assert!(window.is_said_aloud(reason));
        assert_eq!(window.color_of(reason), look::REMOVED_TEXT);
        assert_eq!(window.focused().as_deref(), Some(OPEN));
        assert_eq!(window.asked(), []);

        // It goes when another folder opens.
        window.choose("/code/other");
        assert_eq!(
            window.told(),
            ["Orrery", WHAT_IT_DOES, "Opening /code/other"]
        );
    }

    #[test]
    fn every_other_reason_why_a_repository_does_not_open_names_its_folder_once() {
        let folder = "/code/notes";
        let cannot_open = RepoError::CannotOpen {
            folder: folder.into(),
            reason: "its config makes no sense".to_owned(),
        };
        let of_the_data = FolderError::NotAFolder("/data/repositories".into());
        let reasons = [
            (cannot_open.into(), "its config makes no sense"),
            (of_the_data.into(), "/data/repositories is not a folder"),
            (
                OpenRepositoryError::CalledOff,
                "something else was opened instead",
            ),
        ];
        for (error, reason) in reasons {
            let mut window = window();
            let asked = window.choose(folder);
            window.repository(asked, folder, Err(error));
            let told = format!("/code/notes can't be opened: {reason}.");
            assert_eq!(window.told().last(), Some(&told));
        }
    }

    #[test]
    fn a_system_without_a_folder_chooser_says_so() {
        let mut window = window();
        window.press(Key::Enter);
        window.answer(|shell, ask| shell.chosen(Err(NoChooser), ask));
        assert!(window.tells("There is no folder chooser on this system."));
        // The button can be pressed again.
        window.asked();
        window.press(Key::Enter);
        assert_eq!(window.asked(), [Ask::Folder]);
        #[cfg(not(target_os = "macos"))]
        assert_eq!(choose_folder(), Err(NoChooser));
        #[cfg(target_os = "macos")]
        let _ = choose_folder;
    }
}

mod the_list {
    use super::*;

    #[test]
    fn given_a_repository_that_opened_when_its_commits_are_there_then_all_30_are_listed() {
        let mut window = window();
        let asked = window.choose("/code/polyphony");
        window.repository(asked, "/code/polyphony", Ok(()));
        assert_eq!(window.buttons(), [DIAGNOSTICS, ANOTHER, "Open"]);
        let reading = "Reading the commits";
        assert_eq!(
            window.told(),
            ["polyphony", "Pick a pull request", FIELD, reading]
        );
        assert!(window.is_said_aloud(reading));

        let asked = window.list_asked();
        let mut newest = commits(30);
        newest[1] = commit(7, "Written on main");
        window.list(asked, Ok(newest));
        let rows = window.rows();
        assert_eq!(rows.len(), 30);
        assert_eq!(rows[0], "#129, Change 129, 0000129");
        assert_eq!(rows[1], "Written on main, 0000007");
        assert_eq!(rows[29], "#100, Change 100, 0000100");
        assert_eq!(window.told(), ["polyphony", "Pick a pull request", FIELD]);
        assert_eq!(window.focused().as_deref(), Some(FIELD));
        let drawn = ["#129", "Change 129", "0000129"].map(|text| window.place_of(text));
        assert!(drawn[0].max.x < drawn[1].min.x && drawn[1].max.x < drawn[2].min.x);
        assert_eq!(window.asked(), []);
    }

    #[test]
    fn a_repository_with_no_commit_says_so_and_the_focus_is_on_the_field() {
        let mut window = Window::with(vec![]);
        let none = "This repository has no commit yet.";
        assert_eq!(
            window.told(),
            ["polyphony", "Pick a pull request", FIELD, none]
        );
        assert!(window.is_said_aloud(none));
        assert_eq!(window.focused().as_deref(), Some(FIELD));
        window.press(Key::ArrowDown);
        assert_eq!(window.rows(), [""; 0]);
    }

    #[test]
    fn commits_that_cannot_be_listed_say_why_and_that_one_can_still_be_opened_by_its_id() {
        let gone = RepoError::MissingObject("abc".to_owned());
        let reasons = [
            (
                CommitError::CannotReadHead("HEAD makes no sense"),
                "HEAD makes no sense",
            ),
            (CommitError::TooManyBytes, "they are too large"),
            (
                CommitError::Repo(gone),
                "the Repository does not have the object abc",
            ),
        ];
        for (error, reason) in reasons {
            let mut window = window();
            let asked = window.choose("/code/polyphony");
            window.repository(asked, "/code/polyphony", Ok(()));
            let asked = window.list_asked();
            window.list(asked, Err(CommitsError::Commit(error)));
            let told =
                format!("The commits can't be listed: {reason}. You can still open one by its id.");
            assert_eq!(window.told().last(), Some(&told));
            assert!(window.is_said_aloud(&told));
            assert_eq!(window.color_of(&told), look::REMOVED_TEXT);
            assert_eq!(window.focused().as_deref(), Some(FIELD));
        }
    }

    #[test]
    fn the_arrows_and_page_keys_move_the_selection_and_keep_it_in_view() {
        let mut window = Window::with(commits(30));
        window.tab_to("Commits");
        let row = |number: u32| (format!("#{number}, Change {number}, 0000{number}"), true);
        assert_eq!(window.selected(), row(129));
        // 692 points have 17 rows, and a page is one less.
        let moves = [
            (Key::ArrowUp, 129),
            (Key::ArrowDown, 128),
            (Key::ArrowDown, 127),
            (Key::ArrowUp, 128),
            (Key::PageDown, 112),
            (Key::PageDown, 100),
            (Key::ArrowDown, 100),
            (Key::PageUp, 116),
            (Key::PageUp, 129),
        ];
        for (key, number) in moves {
            window.press(key);
            assert_eq!(window.selected(), row(number), "{key:?}");
            assert_eq!(window.focused_row(), Some(row(number).0));
        }
        window.press_with(Modifiers::CTRL, Key::ArrowDown);
        window.press(Key::ArrowLeft);
        assert_eq!(window.selected(), row(129));
        assert_eq!(window.focused().as_deref(), Some("Commits"));
        assert!(window.has_a_ring());
    }

    #[test]
    fn the_list_of_another_repository_starts_at_its_first_row() {
        let mut window = Window::with(commits(30));
        window.tab_to("Commits");
        window.press(Key::PageDown);
        window.press(Key::PageDown);
        window.open_with(commits(30));
        assert_eq!(
            window.selected(),
            ("#129, Change 129, 0000129".to_owned(), true)
        );
    }

    #[test]
    fn in_a_window_made_lower_the_selected_row_stays_in_view() {
        let mut window = Window::with(commits(30));
        window.tab_to("Commits");
        for _ in 0..15 {
            window.press(Key::ArrowDown);
        }
        window.resize([1440.0, 500.0]);
        assert_eq!(
            window.selected(),
            ("#114, Change 114, 0000114".to_owned(), true)
        );
    }

    #[test]
    fn rows_that_were_scrolled_by_the_wheel_stay_when_a_line_comes_in_above_them() {
        let mut window = Window::with(commits(30));
        window.scroll_rows(300.0);
        let (selected, is_in_view) = window.selected();
        assert!(selected.starts_with("#129") && !is_in_view);
        window.choose("/code/notes");
        assert!(!window.selected().1);
        window.tab_to("Commits");
        window.press(Key::ArrowDown);
        assert_eq!(
            window.selected(),
            ("#128, Change 128, 0000128".to_owned(), true)
        );
    }

    #[test]
    fn while_another_repository_opens_and_when_it_cannot_the_open_one_stays() {
        let mut window = Window::with(commits(30));
        window.click(ANOTHER);
        assert_eq!(window.asked(), [Ask::Folder]);
        let asked = window.choose("/code/notes");
        assert!(window.tells("Opening /code/notes"));
        assert_eq!(window.rows().len(), 30);
        window.repository(asked, "/code/notes", Err(not_a_repository("/code/notes")));
        let reason = "/code/notes is not a git checkout.";
        assert_eq!(
            window.told(),
            ["polyphony", "Pick a pull request", FIELD, reason]
        );
        assert_eq!(window.rows().len(), 30);
        assert_eq!(window.asked(), []);
        window.assert_matches_stored("list");
    }
}

/// An answer can come after you asked for something else.
mod late_answers {
    use super::*;

    #[test]
    fn of_two_repositories_the_later_one_is_open_in_the_end_in_whichever_order_they_answer() {
        for is_in_order in [true, false] {
            let mut window = window();
            let one = window.choose("/code/one");
            let other = window.choose("/code/other");
            if is_in_order {
                window.repository(one, "/code/one", Ok(()));
                assert!(window.tells("one") && window.tells("Opening /code/other"));
                window.list_asked();
                window.repository(other, "/code/other", Ok(()));
                assert!(!window.tells("Opening /code/other"));
                window.list_asked();
            } else {
                window.repository(other, "/code/other", Ok(()));
                window.list_asked();
                window.repository(one, "/code/one", Ok(()));
                assert_eq!(window.asked(), []);
            }
            assert!(window.tells("other") && !window.tells("one"));
        }
    }

    #[test]
    fn a_failure_of_the_one_before_is_told_nowhere() {
        let mut window = window();
        let one = window.choose("/code/one");
        let other = window.choose("/code/other");
        window.repository(one, "/code/one", Err(not_a_repository("/code/one")));
        assert_eq!(window.told().last().unwrap(), "Opening /code/other");
        window.repository(other, "/code/other", Err(not_a_repository("/code/other")));
        let reason = "/code/other is not a git checkout.";
        assert_eq!(window.told().last().unwrap(), reason);
    }

    #[test]
    fn the_later_one_fails_and_then_the_one_before_opens_all_the_same() {
        let mut window = window();
        let one = window.choose("/code/one");
        let other = window.choose("/code/other");
        window.repository(other, "/code/other", Err(not_a_repository("/code/other")));
        window.repository(one, "/code/one", Ok(()));
        let told = window.told();
        assert_eq!(
            told,
            ["one", "Pick a pull request", FIELD, "Reading the commits"]
        );
    }

    #[test]
    fn the_commits_of_the_repository_before_are_not_listed_under_the_new_name() {
        let mut window = window();
        let asked = window.choose("/code/one");
        window.repository(asked, "/code/one", Ok(()));
        let of_one = window.list_asked();
        let asked = window.choose("/code/other");
        window.repository(asked, "/code/other", Ok(()));
        let of_other = window.list_asked();
        window.list(of_one, Ok(commits(3)));
        assert!(window.tells("other") && window.tells("Reading the commits"));
        window.list(of_other, Ok(commits(2)));
        window.list(of_one, Err(CommitsError::NoRepository));
        assert_eq!(window.rows().len(), 2);
    }
}

mod security {
    use super::*;

    /// U+202E turns the text after it around, and U+200B can't be seen.
    #[test]
    fn a_mark_in_a_title_a_path_or_a_reason_stands_as_its_number() {
        let mut window = Window::with(vec![commit(1, "Turn\u{202e}ed\u{200b} (#1)")]);
        assert_eq!(window.rows(), ["#1, Turn[U+202E]ed[U+200B], 0000001"]);
        window.place_of("Turn[U+202E]ed[U+200B]");

        let folder = "/code/a\u{202e}b\nc";
        let asked = window.choose(folder);
        window.place_of("Opening /code/a[U+202E]b[U+000A]c");
        assert!(window.tells("Opening /code/a[U+202E]b[U+000A]c"));
        window.repository(asked, folder, Err(not_a_repository(folder)));
        let reason = "/code/a[U+202E]b[U+000A]c is not a git checkout.";
        window.place_of(reason);
        assert!(window.tells(reason));
        window.repository(asked, folder, Ok(()));
        window.place_of("a[U+202E]b[U+000A]c");
        assert!(window.tells("a[U+202E]b[U+000A]c"));
        let asked = window.list_asked();
        let error = RepoError::MissingObject("a\u{202e}b".to_owned());
        window.list(asked, Err(CommitsError::Commit(error.into())));
        let told = window.told();
        assert!(told.last().unwrap().contains("a[U+202E]b"), "{told:?}");
        let drawn = window.drawn();
        assert!(drawn.iter().any(|(text, ..)| text.contains("a[U+202E]b")));
        assert!(!drawn.iter().any(|(text, ..)| text.contains('\u{202e}')));
    }

    #[test]
    fn a_title_of_1000_letters_stays_in_its_row_and_before_the_id() {
        let title = "wide ".repeat(200).trim_end().to_owned();
        let window = Window::with(vec![commit(1, &title), commit(2, "Next")]);
        assert_eq!(window.rows()[0], format!("{title}, 0000001"));
        let place = window.place_of(&title);
        assert!(place.max.x <= window.place_of("0000001").min.x);
        assert!(place.max.y < window.place_of("Next").min.y);
    }

    #[test]
    fn a_long_number_is_cut_before_the_title() {
        let window = Window::with(vec![commit(1, "A title (#123456789012345)")]);
        let number = window.place_of("#123456789012345");
        assert!(number.max.x <= window.place_of("A title").min.x);
        assert_eq!(window.rows(), ["#123456789012345, A title, 0000001"]);
    }

    #[test]
    fn a_path_of_4000_letters_shows_its_end_and_covers_no_button() {
        let folder = format!("/start{}/end", "/folder".repeat(570));
        for is_first in [true, false] {
            let mut window = window();
            if !is_first {
                window.open_with(commits(30));
            }
            let asked = window.choose(&folder);
            let opening = window.told().pop().unwrap();
            let path = opening.strip_prefix("Opening ").unwrap();
            assert!(path.starts_with("…") && path.ends_with("/folder/end"));
            assert_eq!(path.chars().count(), 200);
            window.repository(asked, &folder, Err(not_a_repository(&folder)));
            let told = window.told().pop().unwrap();
            assert!(told.starts_with("…") && !told.contains("/start"));
            assert!(told.ends_with("/folder/end is not a git checkout."));
            let path = told.strip_suffix(" is not a git checkout.").unwrap();
            assert_eq!(path.chars().count(), 200);
            let place = window.place_of(&told);
            let button = window.button(if is_first { OPEN } else { ANOTHER }).rect();
            assert!(!place.intersects(button));
            assert!(is_first || !place.intersects(window.place_of("Change 129")));
        }
    }

    /// The path in it isn't ours to cut.
    #[test]
    fn a_reason_that_is_longer_than_its_room_has_four_rows_and_all_of_it_in_the_tree() {
        let mut window = window();
        let asked = window.choose("/code/one");
        let data = format!("/data{}", "/folder".repeat(570));
        let error = FolderError::NotAFolder(data.clone().into());
        window.repository(asked, "/code/one", Err(error.into()));
        let told = window.told().pop().unwrap();
        assert!(told.contains(&data) && told.ends_with("is not a folder."));
        let all = window.place_of(&told);
        let row = window.place_of(WHAT_IT_DOES).height();
        assert!((all.height() - 4.0 * row).abs() < 1.0, "{}", all.height());
    }

    #[test]
    fn a_name_that_is_longer_than_the_bar_is_cut_before_the_button() {
        let mut window = window();
        let folder = format!("/{}", "wide".repeat(300));
        let asked = window.choose(&folder);
        window.repository(asked, &folder, Ok(()));
        assert!(window.tells(&folder[1..]));
        let place = window.place_of(&folder[1..]);
        assert!(place.max.x < window.button(ANOTHER).rect().min.x);
        assert!(place.height() < 30.0);
    }
}

#[test]
fn a_window_of_any_size_draws_every_screen() {
    for size in [
        [1.0, 1.0],
        [40.0, 300.0],
        [300.0, 40.0],
        [300.0, 90.0],
        [500.0, 400.0],
    ] {
        let mut window = window_of(size);
        let asked = window.choose("/code/notes");
        window.repository(asked, "/code/notes", Err(not_a_repository("/code/notes")));
        window.open_with(commits(30));
        window.press(Key::PageDown);
        window.press(Key::ArrowDown);
        window.choose("/code/notes");
    }
}

#[test]
fn in_a_small_window_the_keys_still_reach_every_commit_and_the_buttons_start_in_view() {
    let mut window = window_of([150.0, 330.0]);
    window.open_with(commits(3));
    assert_eq!(window.button(DIAGNOSTICS).rect().min.x, 20.0);
    assert!(window.button("Open").rect().max.x <= 150.0);
    window.tab_to("Commits");
    for number in [101, 100] {
        window.press(Key::PageDown);
        let (selected, is_in_view) = window.selected();
        assert!(selected.starts_with(&format!("#{number}")), "{selected}");
        assert!(is_in_view);
    }
}

#[test]
fn the_root_of_the_disk_is_called_by_its_path() {
    let mut window = window();
    let asked = window.choose("/");
    window.repository(asked, "/", Ok(()));
    assert!(window.tells("/"));
}

#[test]
fn an_id_is_told_by_its_first_seven_letters() {
    let id = CommitId::new(&"0123456789".repeat(4)).unwrap();
    let mut entry = commit(1, "One");
    entry.id = id;
    assert_eq!(Window::with(vec![entry]).rows(), ["One, 0123456"]);
}
