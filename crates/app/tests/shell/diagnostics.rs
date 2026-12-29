//! What the last opening took and what it left out (D-94, D-103).

use std::num::NonZeroU32;
use std::time::Duration;

use app::shell::Asked;
use egui::Key;
use egui::accesskit::Role;
use service::api::queries::{CommitsError, LastRun};
use service::api::{CommitError, DiffGaps, Problem, RepoError};
use service::open::{CoreRun, GitRun, IndexRun, OpenRun};
use service::snapshot::{FileCount, SnapshotRun};

use super::open::{on_the_map, state_565, with};
use super::opening::{DIAGNOSTICS, PICK, ROW_128, ROW_129, pull_request, with_one_open};
use super::window::{Ask, Window, commit, commits, window_of};

const CLOSE: &str = "Close";
const READING: &str = "Reading the last run";
const NO_RUN: &str = "No pull request was opened since Orrery started.";
const WHICH: &str = "The last pull request that opened: aaaaaaa → bbbbbbb";
const ANOTHER: &str = "Open another repository";

fn problem(place: &str, what: &str, count: u32) -> Problem {
    Problem {
        what: what.to_owned(),
        place: place.to_owned(),
        count: NonZeroU32::new(count).unwrap(),
    }
}

/// Every number of it is another one.
fn run(problems: Vec<Problem>) -> LastRun {
    let snapshot = |parsed, cached| SnapshotRun {
        duration: Duration::from_millis(77),
        files: FileCount::new(3_566),
        read: FileCount::new(88),
        parsed: FileCount::new(parsed),
        cached: FileCount::new(cached),
    };
    LastRun {
        elsewhere: None,
        pull_request: state_565().id().clone(),
        run: OpenRun {
            git: GitRun {
                duration: Duration::from_micros(45_900),
                files: FileCount::new(10),
                hunks: 14,
            },
            index: IndexRun {
                duration: Duration::from_millis(1_204),
                base: snapshot(5, 1_000),
                head: snapshot(7, 2_400),
            },
            core: CoreRun {
                duration: Duration::from_millis(12),
                steps: 3,
                functions: 9,
                things: 60,
            },
        },
        problems,
        gaps: DiffGaps::default(),
    }
}

/// Above the problems of a Pull request whose diff has everything.
const ALL_IS_THERE: &str = "Orrery couldn't read these. There is nothing for you to do: the pull \
    request is fine, but the map may lack a function.";

fn two() -> Vec<Problem> {
    vec![
        problem("Cargo.toml", "it lists no members", 1),
        problem("old/data", "its name is not UTF-8", 3),
    ]
}

impl Window {
    /// Presses the button, and gives the one ask for the last run.
    fn open_diagnostics(&mut self) -> Asked {
        self.asked();
        self.click(DIAGNOSTICS);
        self.last_run_asked()
    }

    fn last_run_asked(&mut self) -> Asked {
        match self.asked_one() {
            Ask::LastRun(asked) => asked,
            other => panic!("{other:?}"),
        }
    }

    fn ran(&mut self, asked: Asked, run: Option<LastRun>) {
        self.answer(|shell, _| shell.last_run(asked, run));
    }

    fn is_on_diagnostics(&self) -> bool {
        let is_told = self.tells("Diagnostics");
        assert_eq!(self.buttons().contains(&CLOSE.to_owned()), is_told);
        is_told
    }
}

/// The panel over #565 with this run in it.
fn showing(run: LastRun) -> Window {
    let mut window = with(&state_565());
    let asked = window.open_diagnostics();
    window.ran(asked, Some(run));
    window
}

mod what_it_shows {
    use super::*;

    #[test]
    fn it_has_the_time_and_the_counts_of_each_stage_and_the_problems_by_name() {
        let mut window = showing(run(two()));
        let expected = [
            "polyphony",
            "Diagnostics",
            WHICH,
            "Comparing the commits: 45 ms, 10 files, 14 hunks",
            "Reading the functions: 1204 ms, 12 parsed, 3400 from the cache",
            "Making the steps and the map: 12 ms, 3 steps, 9 changed functions, 60 things",
            "2 problems",
            ALL_IS_THERE,
        ];
        assert_eq!(window.told(), expected);
        assert_eq!(
            window.problems(),
            [
                "Cargo.toml: it lists no members",
                "old/data: its name is not UTF-8, 3 times"
            ]
        );
        for drawn in ["45 ms", "10 files, 14 hunks", "Cargo.toml"] {
            window.place_of(drawn);
        }
        let what = window.place_of("its name is not UTF-8");
        let times = window.place_of(", 3 times");
        assert!(what.max.x == times.min.x && what.min.y == times.min.y);
        assert_eq!(window.buttons(), [CLOSE]);
        window.assert_matches_stored("diagnostics");
    }

    #[test]
    fn a_run_in_another_checkout_says_in_which() {
        let mut elsewhere = run(two());
        elsewhere.elsewhere = Some("/code/\u{202e}notes".into());
        let window = showing(elsewhere);
        let which = format!("{WHICH}, in /code/[U+202E]notes");
        assert!(window.tells(&which), "{:?}", window.told());
        let drawn = window.drawn();
        assert!(drawn.iter().any(|(drawn, ..)| *drawn == which));
        assert!(!drawn.iter().any(|(drawn, ..)| drawn.contains('\u{202e}')));
    }

    #[test]
    fn of_a_long_path_the_end_is_said_and_nothing_below_is_covered() {
        let mut elsewhere = run(two());
        elsewhere.elsewhere = Some(format!("/{}/notes", "a".repeat(4_000)).into());
        let mut window = showing(elsewhere);
        window.resize(app::wire::SMALLEST);
        let drawn = window.drawn();
        let which = drawn.iter().find(|(text, ..)| text.starts_with(WHICH));
        let (text, place, _) = which.unwrap();
        assert!(text.ends_with("aaa/notes") && !window.is_cut(WHICH));
        assert!(place.max.x <= app::wire::SMALLEST[0]);
        let below = drawn.iter().map(|(_, place, _)| place);
        let below = below.filter(|other| other.max.y > place.max.y);
        assert!(below.clone().count() > 5);
        assert!(below.clone().all(|other| other.min.y >= place.max.y));
    }

    #[test]
    fn one_of_each_and_less_than_a_millisecond_have_their_own_words() {
        let mut one = run(vec![problem("a", "b", 2)]);
        one.run.git = GitRun {
            duration: Duration::from_micros(999),
            files: FileCount::new(1),
            hunks: 1,
        };
        one.run.core = CoreRun {
            duration: Duration::from_millis(1),
            steps: 1,
            functions: 1,
            things: 1,
        };
        let window = showing(one);
        for told in [
            "Comparing the commits: under 1 ms, 1 file, 1 hunk",
            "Making the steps and the map: 1 ms, 1 step, 1 changed function, 1 thing",
            "1 problem",
        ] {
            assert!(window.tells(told), "{told}: {:?}", window.told());
        }
        assert_eq!(window.problems(), ["a: b, 2 times"]);
    }

    #[test]
    fn above_the_problems_it_says_what_they_mean_for_you() {
        const REFUSED: &str =
            "Some changed files have names that Orrery can't show, so they are missing here.";
        const CUT_SHORT: &str = "Some moved files may stand here as one deleted and one new.";
        let start = "Orrery couldn't read these. There is nothing for you to do.";
        for (refused_changed, renames_cut_short, said) in [
            (false, false, ALL_IS_THERE.to_owned()),
            (true, false, format!("{start} {REFUSED}")),
            (false, true, format!("{start} {CUT_SHORT}")),
            (true, true, format!("{start} {REFUSED} {CUT_SHORT}")),
        ] {
            let gaps = DiffGaps {
                refused_changed,
                renames_cut_short,
            };
            let mut window = showing(LastRun { gaps, ..run(two()) });
            assert_eq!(window.told().last(), Some(&said));
            for width in [1440.0, 300.0] {
                window.resize([width, 900.0]);
                let [count, place] = ["2 problems", &said].map(|text| window.place_of(text));
                let list = window.part(Role::List, "Problems");
                assert!(count.max.y < place.min.y && place.max.y < list.min.y);
                assert!(place.max.x <= width && !window.is_cut(&said), "{place}");
                assert_eq!(window.problems().len(), 2);
            }
        }
    }

    #[test]
    fn a_run_without_problems_says_that_nothing_was_left_out() {
        let mut window = showing(run(vec![]));
        assert_eq!(window.told().last().unwrap(), "Nothing was left out.");
        assert_eq!(window.problems(), [""; 0]);
        window.press(Key::Tab);
        assert_eq!(window.focused().as_deref(), Some(CLOSE));
    }

    #[test]
    fn without_a_run_it_says_that_no_pull_request_was_opened() {
        let mut window = Window::with(commits(30));
        let asked = window.open_diagnostics();
        assert_eq!(window.told(), ["polyphony", "Diagnostics", READING]);
        assert!(window.is_said_aloud(READING));
        window.ran(asked, None);
        assert_eq!(window.told(), ["polyphony", "Diagnostics", NO_RUN]);
        assert!(window.is_said_aloud(NO_RUN));
        assert_eq!(window.buttons(), [CLOSE]);
    }
}

mod asking {
    use super::*;

    #[test]
    fn it_asks_when_it_opens_and_not_again_in_later_frames() {
        let mut window = with(&state_565());
        let asked = window.open_diagnostics();
        window.press(Key::Tab);
        assert_eq!(window.asked(), []);
        window.ran(asked, Some(run(two())));
        window.press(Key::Tab);
        assert_eq!(window.asked(), []);
        window.press(Key::Escape);
        let again = window.open_diagnostics();
        assert!(window.tells(READING));
        // Only the answer to the last ask counts.
        window.ran(asked, None);
        assert!(window.tells(READING));
        window.ran(again, Some(run(two())));
        assert!(window.tells(WHICH));
        window.ran(asked, None);
        assert!(window.tells(WHICH));
    }

    #[test]
    fn an_answer_after_it_was_closed_opens_nothing() {
        let mut window = with(&state_565());
        let asked = window.open_diagnostics();
        window.click(CLOSE);
        window.ran(asked, Some(run(two())));
        assert!(!window.is_on_diagnostics());
        assert!(window.tells("PR #565"));
    }

    /// One that was given up can have opened all the same (D-97).
    #[test]
    fn it_asks_again_when_a_pull_request_opens_meanwhile() {
        let mut window = with_one_open();
        let late = window.open_row(ROW_129);
        window.press(Key::Escape);
        window.asked();
        let asked = window.open_diagnostics();
        window.ran(asked, Some(run(two())));
        window.press(Key::Tab);
        assert_eq!(window.focused().as_deref(), Some("Problems"));
        window.pull_request(late, Ok(pull_request("Two (#129)", 'c')));
        let asked = window.last_run_asked();
        assert!(window.is_on_diagnostics() && window.tells(READING));
        assert_eq!(window.focused().as_deref(), Some(CLOSE));
        assert!(window.has_a_ring());
        window.ran(asked, Some(run(vec![])));
        assert!(window.tells("Nothing was left out."));
        window.click(CLOSE);
        assert!(window.buttons().contains(&"Back to #129".to_owned()));
        assert_eq!(window.focused().as_deref(), Some(DIAGNOSTICS));
    }
}

mod coming_and_going {
    use super::*;

    #[test]
    fn it_is_reached_by_tab_from_both_screens_and_leads_back_to_the_button() {
        for mut window in [with(&state_565()), with_one_open()] {
            let before = window.told();
            for way in [Key::Escape, Key::Space, Key::Enter] {
                window.tab_to(DIAGNOSTICS);
                assert!(window.has_a_ring());
                window.press(Key::Enter);
                window.asked();
                assert!(window.is_on_diagnostics());
                assert_eq!(window.focused().as_deref(), Some(CLOSE));
                assert!(window.has_a_ring());
                window.press(way);
                assert_eq!(window.told(), before);
                assert_eq!(window.focused().as_deref(), Some(DIAGNOSTICS));
                assert!(window.has_a_ring());
                assert_eq!(window.asked(), []);
            }
        }
    }

    #[test]
    fn the_first_screen_has_no_button_for_it() {
        let window = super::super::window::window();
        assert!(!window.buttons().contains(&DIAGNOSTICS.to_owned()));
    }

    #[test]
    fn a_key_that_is_held_down_opens_or_closes_it_once() {
        let screens = [|| with(&state_565()), with_one_open];
        for (key, screen) in [Key::Space, Key::Enter]
            .into_iter()
            .flat_map(|key| screens.map(|screen| (key, screen)))
        {
            let mut window = screen();
            window.tab_to(DIAGNOSTICS);
            window.asked();
            window.hold(key, 10);
            assert!(window.is_on_diagnostics(), "{key:?}");
            window.last_run_asked();
            window.hold(key, 10);
            assert!(!window.is_on_diagnostics(), "{key:?}");
            assert_eq!(window.asked(), []);
        }
        let mut window = with(&state_565());
        window.open_diagnostics();
        window.hold(Key::Escape, 10);
        assert!(window.tells("PR #565") && !window.is_on_diagnostics());
        assert_eq!(window.asked(), []);
    }

    #[test]
    fn what_was_below_is_as_you_left_it() {
        let mut window = on_the_map(&state_565());
        window.serve_diff();
        window.tab_to("Map");
        window.press(Key::PageDown);
        let on_map = window.on_map();
        window.open_diagnostics();
        window.click(CLOSE);
        assert_eq!(window.on_map(), on_map);
        assert_eq!(window.panes_asked(), []);

        let mut window = with_one_open();
        window.type_in("#12");
        window.open_diagnostics();
        window.click(CLOSE);
        assert_eq!(window.typed(), "#12");
    }

    #[test]
    fn a_folder_that_is_chosen_closes_it_and_says_what_is_opening() {
        for mut window in [with(&state_565()), with_one_open()] {
            let another = [PICK, ANOTHER].map(str::to_owned);
            if window.buttons().contains(&another[0]) {
                window.click(PICK);
            }
            window.click(ANOTHER);
            window.open_diagnostics_beside_the_chooser();
            window.choose_while_there("/code/notes");
            assert!(!window.is_on_diagnostics());
            assert!(window.tells("Opening /code/notes"));
            assert!(window.focused().is_some());
        }
    }

    #[test]
    fn a_repository_that_opens_closes_it_and_the_list_has_the_focus() {
        let mut window = with_one_open();
        let asked = window.choose_while_there("/code/notes");
        window.open_diagnostics();
        window.repository(asked, "/code/notes", Ok(()));
        assert!(!window.is_on_diagnostics());
        assert!(window.tells("notes") && window.tells("Pick a pull request"));
        assert_eq!(
            window.focused().as_deref(),
            Some(super::super::window::FIELD)
        );
    }

    #[test]
    fn a_commit_that_is_found_closes_it_and_a_failure_waits_below() {
        let mut window = with_one_open();
        let asked = window.find("#77");
        window.open_diagnostics();
        let head = commit(7, "Not on the list").id;
        window.found(asked, Ok(head));
        assert!(window.tells("Opening #77") && !window.is_on_diagnostics());
        window.press(Key::Escape);
        assert!(!window.is_on_diagnostics());

        let asked = window.find("abcd");
        window.open_diagnostics();
        let unknown = RepoError::UnknownCommit("abcd".to_owned());
        let unknown = CommitsError::Commit(CommitError::Repo(unknown));
        window.found(asked, Err(unknown));
        assert!(window.is_on_diagnostics());
        window.click(CLOSE);
        assert!(window.tells("No commit here has an id that starts with abcd."));
    }

    #[test]
    fn a_pull_request_that_took_the_place_of_the_open_one_has_the_focus_on_its_steps() {
        let mut window = with_one_open();
        let late = window.open_row(ROW_129);
        window.press(Key::Escape);
        window.click("Back to #128");
        window.open_diagnostics();
        window.pull_request(late, Ok(pull_request("Two (#129)", 'c')));
        assert!(window.is_on_diagnostics());
        window.click(CLOSE);
        assert!(window.is_on("#129"));
    }

    /// The answers come the other way round (D-97).
    #[test]
    fn its_own_repository_that_opens_last_leads_back_to_the_pull_request() {
        let mut window = with(&state_565());
        window.click(PICK);
        let repository = window.choose_while_there("/code/copy");
        let asked = window.open_row(ROW_128);
        window.pull_request(asked, Ok(state_565()));
        window.open_diagnostics();
        window.repository(repository, "/code/copy", Ok(()));
        assert!(!window.is_on_diagnostics() && window.tells("PR #565"));
        assert_eq!(window.focused().as_deref(), Some(DIAGNOSTICS));
    }

    impl Window {
        fn open_diagnostics_beside_the_chooser(&mut self) {
            assert_eq!(self.asked().last(), Some(&Ask::Folder));
            self.open_diagnostics();
        }
    }
}

mod many_problems {
    use super::*;

    fn many(count: usize) -> Vec<Problem> {
        let problems = (1..=count).map(|i| problem(&format!("file {i}"), &format!("why {i}"), 1));
        problems.collect()
    }

    #[test]
    fn tab_reaches_the_problems_and_the_keys_scroll_them() {
        let mut window = showing(run(many(100)));
        window.press(Key::Tab);
        assert_eq!(window.focused().as_deref(), Some("Problems"));
        assert!(window.has_a_ring());
        assert_eq!(window.problems()[0], "file 1: why 1");
        window.press(Key::ArrowDown);
        window.press(Key::ArrowDown);
        assert_eq!(window.problems()[0], "file 3: why 3");
        window.press(Key::ArrowUp);
        window.press(Key::ArrowUp);
        assert_eq!(window.problems()[0], "file 1: why 1");
        let page = window.problems();
        window.press(Key::PageDown);
        // The last one in view is seen again on the next page.
        assert!(page.contains(&window.problems()[0]));
        assert!(!page.contains(window.problems().last().unwrap()));
        window.press(Key::Tab);
        assert_eq!(window.focused().as_deref(), Some(CLOSE));
    }

    #[test]
    fn a_new_run_starts_at_the_top() {
        let mut window = showing(run(many(100)));
        window.press(Key::Tab);
        window.press(Key::PageDown);
        window.press(Key::Escape);
        let asked = window.open_diagnostics();
        window.ran(asked, Some(run(many(100))));
        assert_eq!(window.problems()[0], "file 1: why 1");
    }

    #[test]
    fn the_row_that_is_only_partly_in_view_is_drawn_too() {
        let mut window = showing(run(many(100)));
        let list = window.part(Role::List, "Problems");
        let is_filled = |window: &Window| {
            let problems = window.problems();
            let [first, last] = [problems.first(), problems.last()].map(|row| {
                let row = row.unwrap();
                window.part(Role::ListItem, row)
            });
            first.min.y <= list.min.y && last.max.y > list.max.y
        };
        assert!(is_filled(&window));
        window.press(Key::Tab);
        window.press(Key::ArrowDown);
        assert!(is_filled(&window));
    }

    #[test]
    fn in_a_narrow_window_the_ids_are_whole_and_the_counts_are_cut() {
        let mut window = showing(run(two()));
        window.resize([420.0, 900.0]);
        for counts in ["10 files", "12 parsed", "3 steps"] {
            assert!(window.is_cut(counts), "{counts}");
        }
        for (text, place, _) in window.drawn() {
            assert!(place.max.x <= 400.5, "{text} {place}");
        }
        window.resize([300.0, 900.0]);
        assert!(!window.is_cut(WHICH));
        assert!(window.place_of(WHICH).height() > 30.0);
    }

    #[test]
    fn a_window_of_any_size_draws_them() {
        let mut window = window_of([1440.0, 900.0]);
        window.open_with(commits(30));
        let asked = window.open_diagnostics();
        window.ran(asked, Some(run(many(100))));
        for size in [[1.0, 1.0], [40.0, 300.0], [300.0, 40.0], [500.0, 330.0]] {
            window.resize(size);
            window.press(Key::Tab);
            window.press(Key::PageDown);
        }
        window.resize([800.0, 600.0]);
        for (text, place, seen) in window.drawn() {
            assert!(place.max.x <= 800.0 || seen.max.x <= 800.0, "{text}");
        }
        let list = window.part(Role::List, "Problems");
        assert!(list.max.x <= 800.0 && list.max.y <= 600.0);
    }

    mod security {
        use super::*;

        #[test]
        fn a_mark_that_turns_text_around_stands_as_its_number() {
            let window = showing(run(vec![problem("a\u{202e}b\nc", "it\u{202e} is", 1)]));
            let told = "a[U+202E]b[U+000A]c: it[U+202E] is";
            assert_eq!(window.problems(), [told]);
            window.place_of("a[U+202E]b[U+000A]c");
            window.place_of("it[U+202E] is");
        }

        #[test]
        fn of_100_000_problems_only_those_in_view_are_laid_out() {
            let mut window = showing(run(many(100_000)));
            assert!(window.tells("100000 problems"));
            let in_view = |window: &Window| {
                let drawn = window.drawn();
                let of_problems =
                    |text: &str| text.starts_with("file ") || text.starts_with("why ");
                let count = drawn.iter().filter(|(text, ..)| of_problems(text)).count();
                assert_eq!(count, 2 * window.problems().len());
                window.problems().len()
            };
            assert!(
                (10..=20).contains(&in_view(&window)),
                "{}",
                in_view(&window)
            );
            window.press(Key::Tab);
            for _ in 0..40 {
                window.press_at_once(&[Key::PageDown; 250]);
            }
            assert_eq!(window.problems().last().unwrap(), "file 100000: why 100000");
            assert!((10..=20).contains(&in_view(&window)));
            let list = window.part(Role::List, "Problems");
            let last = window.place_of("why 100000");
            assert!(list.max.y - last.max.y < 12.0 && last.max.y <= list.max.y);
        }

        #[test]
        fn very_long_places_are_cut_on_screen_and_at_10_000_letters_in_the_tree() {
            let long = "é".repeat(100_000);
            let problems = vec![problem(&long, &long, 3); 40];
            let window = showing(run(problems));
            let cut = format!("{}…", "é".repeat(10_000));
            assert_eq!(window.problems()[0], format!("{cut}: {cut}, 3 times"));
            assert!(window.is_cut("éé"));
            for (text, place, _) in window.drawn() {
                assert!(text.chars().count() <= 1_010, "{}", text.chars().count());
                assert!(place.max.x <= 1_320.5 || text == "Close");
            }
            let whole = "é".repeat(10_000);
            let window = showing(run(vec![problem(&whole, "x", 1)]));
            assert_eq!(window.problems(), [format!("{whole}: x")]);
        }
    }
}
