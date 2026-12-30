//! The running app with no display: the window joined to the real service, a Repository, a data
//! folder of its own and the Narrator's socket (D-106). Nothing waits for a time, only for the
//! window to be woken.
#![cfg(test)]

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use egui::{Context, Event, Key, Modifiers, PointerButton, RawInput, Theme};
use service::socket::{Socket, path_in};

use world::{Hold, Window, World};

/// Threads of the wire.
const ASIDE: &str = "aside";
const ASKS: &str = "asks";
const DIFF: &str = "diff";
const INSIDE: &str = "inside";
const LIST: &str = "What this pull request touched";
const NOT_KEPT: &str =
    "This change to your marks can't be kept. Opening the pull request again can help.";
const OPEN: &str = "Open a repository";
const ROW: &str = "#12, Charge for a started week, ";
const SHOWN: &str = "PR #12";
const ABOUT: &str = "About this pull request";
/// A line that has gone from the File of code, which is Step 1.
const WEEKS: &str = "    let weeks = days_late / 7;";

#[test]
fn you_open_it_walk_its_steps_mark_each_and_find_all_of_it_again_after_a_restart() {
    let world = World::new();
    let mut window = world.start();
    window.until(|window| window.focused().as_deref() == Some(OPEN));
    window.press(Key::Enter);
    window.until(|window| window.rows().iter().any(|row| row.starts_with(ROW)));
    window.type_in("#12");
    window.press(Key::Enter);
    window.until(|window| window.tells(SHOWN) && window.tells("Step 1 of 3"));
    // What it says of itself comes first, without a word to Claude.
    window.until(|window| window.tells("A fee that starts after a week reminds nobody."));
    assert!(window.draws("The fee counts a week as soon as it starts."));
    window.click("Go to step 1");

    for step in 1..=3 {
        window.until(|window| window.has_diff_of(step));
        window.click("Understood");
        window.until(|window| window.tells(&format!("Understood {step} of 3")));
        if step < 3 {
            window.click("Next step");
            window.until(|window| window.tells(&format!("Step {} of 3", step + 1)));
        }
    }
    drop(window);

    let mut window = world.start();
    window.until(|window| window.tells(SHOWN));
    assert!(window.tells("Step 3 of 3") && window.tells("Understood 3 of 3"));
    // The same press takes the mark back.
    window.click("Understood");
    window.until(|window| window.tells("Understood 2 of 3"));
}

#[test]
fn a_folded_change_has_no_lines_in_the_diff_until_you_open_it_and_its_map_does_not() {
    let world = World::opened();
    let mut window = world.start_on_step_1();
    window.until(|window| window.draws(WEEKS));
    window.click("Fold all");
    window.until(|window| window.tells("2 changes, all folded") && !window.draws(WEEKS));
    window.click("Open the map of fee");
    window.until(|window| window.is_map() && !window.things().is_empty());
    assert!(window.tells("2 changes, all folded") && !window.draws(WEEKS));
    window.press(Key::Escape);
    assert!(!window.is_map());
    window.press_row("function fee, ");
    window.until(|window| window.tells("2 changes, 1 folded") && window.draws(WEEKS));
}

/// What you fold is about what you look at, and no part of what Claude reads (D-130).
#[test]
fn whatever_is_folded_the_narrator_reads_the_same() {
    let world = World::opened();
    let mut window = world.start_on_step_1();
    window.until(|window| window.draws(WEEKS));
    let mut claude = world.claude();
    let before = claude.reads_everything();
    assert!(before.iter().any(|answer| answer.contains(WEEKS)));
    window.click("Fold all");
    window.until(|window| window.tells("2 changes, all folded") && !window.draws(WEEKS));
    assert_eq!(claude.reads_everything(), before);
    window.click("Whole file");
    window.until(|window| !window.tells("Reading the diff"));
    assert_eq!(claude.reads_everything(), before);
}

/// By the keys alone.
#[test]
fn from_a_file_of_another_step_a_button_moves_the_marker_there() {
    let world = World::opened();
    let mut window = world.start_on_step_1();
    window.until(|window| window.tells(SHOWN));
    window.go_to_the_file("Tests, in step 2");
    window.tab_to("Go to step 2");
    window.press(Key::Space);
    window.until(|window| window.tells("Step 2 of 3") && window.has_diff_of(2));
    assert_eq!(window.focused().as_deref(), Some(LIST));
    assert!(!window.has_a_button("Go to step 2"));
}

/// Also from below its map, which stays.
#[test]
fn from_a_function_of_another_step_the_button_leads_to_its_lines() {
    for is_from_its_map in [false, true] {
        let world = World::opened();
        let mut window = world.start_on_step_1();
        window.click("Next step");
        window.until(|window| window.tells("Step 2 of 3") && window.has_diff_of(2));
        // Tests have no functions in the list.
        window.go_to_the_file("Code, in step 1");
        window.press(Key::ArrowRight);
        // Not the first, whose lines are at the top anyway.
        window.press(Key::ArrowDown);
        window.press(Key::ArrowDown);
        let selected = window.selected().unwrap();
        assert!(selected.starts_with("function fee, "), "{selected}");
        if is_from_its_map {
            window.press(Key::M);
            assert!(window.is_map());
        }
        assert!(window.tells("Step 2 of 3"));
        window.click("Go to step 1");
        window.until(|window| window.tells("Step 1 of 3") && window.has_diff_of(1));
        let focused = if is_from_its_map { "Map" } else { LIST };
        assert_eq!(window.focused().as_deref(), Some(focused));
        // Its first line is the first of the diff in view, and not the path of its File.
        let told = window.told();
        let bar = told
            .iter()
            .position(|told| told == "2 changes, none folded");
        assert!(told[bar.unwrap() + 1].contains("fee"), "{told:?}");
    }
}

#[test]
fn what_the_narrator_says_and_where_it_moves_shows_without_a_key() {
    let world = World::opened();
    let mut window = world.start();
    window.until(|window| window.tells(SHOWN));
    let mut claude = world.claude();
    let text = "The fee counts a week as soon as it starts.";
    claude.explains(1, text);
    window.until(|window| window.tells(text));
    claude.moves(3);
    window.until(|window| window.tells("Step 3 of 3") && window.has_diff_of(3));
}

#[test]
fn while_one_opens_the_window_goes_on_and_the_way_back_calls_it_off() {
    let hold = Arc::<Hold>::default();
    let world = World::with_repository();
    let mut window = world.start_holding(hold.clone());
    window.until(|window| window.rows().len() == 2);
    window.type_in("#12");
    window.press(Key::Enter);
    window.until(|window| window.tells("Opening #12"));
    hold.wait_until_reached(1);
    window.press(Key::Escape);
    window.until(|window| window.rows().len() == 2 && window.tells("Pick a pull request"));
    hold.let_go();
    hold.wait_until_done(1);
    // An answer to a later ask is there, and that one still hasn't come up.
    window.click("Diagnostics");
    window.until(|window| window.tells("No pull request was opened since Orrery started."));
    assert!(world.last().is_none_or(|last| last.pull_request.is_none()));
}

#[test]
fn while_you_choose_a_folder_everything_else_goes_on() {
    let chooser = Arc::<Hold>::default();
    let world = World::opened();
    let mut window = world.start_choosing(chooser.clone());
    window.until(|window| window.tells(SHOWN));
    window.click("Pick another pull request");
    window.until(|window| window.rows().len() == 2);
    window.click("Open another repository");
    chooser.wait_until_reached(1);
    window.click("Back to #12");
    window.press(Key::Escape);
    window.click("Understood");
    window.until(|window| window.tells("Understood 1 of 3"));
    window.click("Next step");
    window.until(|window| window.tells("Step 2 of 3") && window.has_diff_of(2));
    chooser.let_go();
    window.until(|window| window.rows().len() == 2);
}

/// As they are in the two Commits of the Repository.
#[test]
fn going_into_a_function_shows_its_steps() {
    let world = World::opened();
    let mut window = world.start_on_step_1();
    window.until(|window| window.tells(SHOWN));
    window.click("Open the map of fee");
    window.until(|window| !window.things().is_empty());
    let removed = |step| format!("{step}, removed, not in this version");
    assert_eq!(
        window.things(),
        [
            "goes in days_late: u32".to_owned(),
            removed("decision days_late < 7"),
            removed("step weeks = days_late / 7"),
            removed("step weeks * 50"),
            "step days_late.div_ceil(7) * 50, new, a call".to_owned(),
            "comes out u32".to_owned(),
        ]
    );
    // And its code, which comes with them.
    window.click("Follow days_late");
    window.until(|window| !window.has_diff_of(1));
    assert!(window.draws("fn fee("), "{:?}", window.told());
    assert!(!window.tells("The code of this function can't be read."));
}

/// `new` has the lines of what was `old`, and one call more.
/// The service compares the two, and the window shows them so.
#[test]
fn a_function_that_moved_is_shown_beside_the_one_it_came_from() {
    let body = "    a();\n    b();\n    c();\n    d();\n    e();\n    f();\n";
    let old = format!("fn old() {{\n{body}}}\n");
    let new = format!("fn new() {{\n{body}    g();\n}}\n");
    let world = World::between(&old, &new);
    let mut window = world.start();
    window.until(|window| window.has_a_button(ABOUT));
    window.press(Key::Escape);
    window.click("Open the map of new");
    window.until(|window| !window.things().is_empty());
    let is_new = |step: &String| step.contains(", new");
    let things = window.things();
    assert_eq!(things.len(), 7, "{things:?}");
    assert!(!things[..6].iter().any(is_new) && is_new(&things[6]));
    let says = |window: &Window, words: &str| window.told().iter().any(|it| it.contains(words));
    assert!(says(&window, "function new, moved from old"));
    window.click("Before");
    assert!(says(&window, "function old, moved to new"));
    assert!(says(&window, "You are in old") && window.has_a_button("old"));
}

#[test]
fn steps_that_hang_do_not_hold_up_those_of_the_next_repository() {
    let world = World::opened();
    let mut window = world.start_on_step_1();
    window.until(|window| window.tells(SHOWN));
    let hang = Arc::<Hold>::default();
    window.hang_on_the_next(INSIDE, hang.clone());
    window.click("Open the map of fee");
    hang.wait_until_reached(1);
    window.click("Pick another pull request");
    window.click("Open another repository");
    window.until(|window| !window.has_a_button("Back to #12") && window.rows().len() == 2);
    window.type_in("#12");
    window.press(Key::Enter);
    window.until(|window| window.tells(SHOWN));
    window.press(Key::Escape);
    window.click("Open the map of fee");
    window.until(|window| !window.things().is_empty());
    hang.let_go();
}

/// The service wakes the window with what a command did a moment before the wire gives the answer to
/// it. What you see then is what you press on (FU-0186).
#[test]
fn a_press_on_what_the_last_command_did_counts_before_the_answer_to_it_is_there() {
    let world = World::opened();
    let mut window = world.start_on_step_1();
    window.until(|window| window.has_diff_of(1));
    let hang = Arc::<Hold>::default();
    window.hang_on_the_next(ASKS, hang.clone());
    window.click("Understood");
    hang.wait_until_reached(1);
    window.frame([]);
    assert!(window.tells("Understood 1 of 3"));
    window.click("Next step");
    hang.let_go();
    window.until(|window| window.tells("Step 2 of 3"));
}

/// The state shows nothing of it, so only the answer says so.
#[test]
fn a_mark_that_cannot_be_kept_says_why_and_you_go_on() {
    let world = World::opened();
    world.loses_the_marks();
    let mut window = world.start_on_step_1();
    window.click("Understood");
    window.until(|window| window.tells(NOT_KEPT));
    assert!(window.tells("Understood 0 of 3"));
    window.click("Next step");
    window.until(|window| window.tells("Step 2 of 3"));
}

#[test]
fn a_diff_that_hangs_does_not_hold_up_the_next_repository() {
    let world = World::opened();
    let mut window = world.start_on_step_1();
    window.until(|window| window.has_diff_of(1));
    let hang = Arc::<Hold>::default();
    window.hang_on_the_next(DIFF, hang.clone());
    window.click("Next step");
    window.until(|window| window.tells("Step 2 of 3"));
    hang.wait_until_reached(1);
    window.click("Pick another pull request");
    window.click("Open another repository");
    window.until(|window| !window.has_a_button("Back to #12") && window.rows().len() == 2);
    window.type_in("#12");
    window.press(Key::Enter);
    window.until(|window| window.tells(SHOWN));
    window.press(Key::Escape);
    window.click("Next step");
    window.until(|window| window.tells("Step 3 of 3") && window.has_diff_of(3));
    hang.let_go();
}

#[test]
fn a_move_that_comes_before_the_opened_pull_request_is_drawn_shows_with_it() {
    let hold = Arc::<Hold>::default();
    let world = World::with_repository();
    let mut window = world.start_holding(hold.clone());
    window.until(|window| window.rows().len() == 2);
    window.type_in("#12");
    window.press(Key::Enter);
    window.until(|window| window.tells("Opening #12"));
    hold.let_go();
    // The service has it before the window was drawn again.
    let mut claude = world.claude();
    while !claude.tries_to_move(3) {
        thread::yield_now();
    }
    window.until(|window| window.tells(SHOWN));
    assert!(window.tells("Step 3 of 3"));
}

#[test]
fn a_move_between_the_opening_and_its_answer_is_not_lost_when_a_frame_is_drawn_there() {
    let (hold, hang) = (Arc::<Hold>::default(), Arc::<Hold>::default());
    let world = World::with_repository();
    let mut window = world.start_holding(hold.clone());
    window.until(|window| window.rows().len() == 2);
    window.type_in("#12");
    window.press(Key::Enter);
    window.until(|window| window.tells("Opening #12"));
    hold.wait_until_reached(1);
    // The service has opened it then, and the window doesn't have the answer.
    window.hang_on_the_next(ASIDE, hang.clone());
    hold.let_go();
    hang.wait_until_reached(1);
    world.claude().moves(3);
    window.frame([]);
    assert!(window.tells("Opening #12"));
    hang.let_go();
    window.until(|window| window.tells(SHOWN));
    assert!(window.tells("Step 3 of 3"));
}

#[test]
fn whatever_you_open_and_call_off_the_last_one_is_open_at_the_end() {
    let world = World::with_repository();
    let mut window = world.start();
    window.until(|window| window.rows().len() == 2);
    for _ in 0..20 {
        window.type_in("#12");
        window.press(Key::Enter);
        window.until(|window| window.tells("Opening #12") || window.tells(SHOWN));
        if !window.tells(SHOWN) {
            window.press(Key::Escape);
        }
        // It can be there before Escape is, and then that calls nothing off (FU-0150).
        if window.tells(SHOWN) {
            window.click("Pick another pull request");
        }
    }
    window.type_in("#12");
    window.press(Key::Enter);
    window.until(|window| window.has_a_button(ABOUT));
    window.press(Key::Escape);
    window.until(|window| window.has_diff_of(1));
    let last = world.last().unwrap().pull_request.unwrap();
    assert_eq!(last.head, world.fixture.head);
}

#[test]
fn of_many_diffs_asked_in_a_row_the_last_one_is_shown() {
    let world = World::opened();
    let mut window = world.start_on_step_1();
    window.until(|window| window.draws(WEEKS));
    for _ in 0..30 {
        window.click("Whole file");
        window.click("Next change");
    }
    window.click("Unfold all");
    window.click("Whole file");
    window.until(|window| {
        // A line that is far from any change.
        window.draws(WEEKS) && window.draws("    books: Vec<String>,")
    });
}

#[test]
fn a_second_orrery_says_that_claude_cannot_connect_and_still_works() {
    let world = World::opened();
    let mut first = world.start();
    first.until(|window| window.tells(SHOWN));
    let mut second = world.start_on_step_1();
    let sentence = "Claude can't connect: another Orrery is running, and Claude can only talk to \
        that one.";
    assert!(second.tells(sentence));
    second.click("Next step");
    second.until(|window| window.tells("Step 2 of 3"));
    // It leaves the socket of the first alone.
    drop(second);
    world.claude().moves(3);
    first.until(|window| window.tells("Step 3 of 3"));
}

#[test]
fn at_the_end_the_file_of_the_socket_is_gone_whether_or_not_somebody_is_connected() {
    for is_connected in [false, true] {
        let world = World::opened();
        let mut window = world.start();
        window.until(|window| window.tells(SHOWN));
        let socket = path_in(&world.data());
        let claude = is_connected.then(|| world.claude());
        assert!(socket.exists());
        window.app().end();
        assert!(!socket.exists());
        drop(claude);
        // The next one has it for itself.
        drop(Socket::bind(&world.data()).unwrap());
    }
}

#[test]
fn a_first_start_and_one_whose_checkout_is_gone_show_the_first_screen() {
    let new = World::new();
    let gone = World::opened();
    gone.forget_the_checkout();
    for world in [new, gone] {
        let mut window = world.start();
        window.until(|window| window.focused().as_deref() == Some(OPEN));
        // The chooser goes the same way as what was to open, and after it.
        window.press(Key::Enter);
        window.until(|window| window.rows().len() == 2);
        assert!(!window.tells(SHOWN));
    }
}

#[test]
fn what_cannot_be_found_and_what_the_last_run_took_come_back_too() {
    let world = World::with_repository();
    let mut window = world.start();
    window.until(|window| window.rows().len() == 2);
    window.type_in("#99");
    window.press(Key::Enter);
    let none = "No commit in the history that is here has the number #99.";
    window.until(|window| window.tells(none));
    window.type_in("#12");
    window.press(Key::Enter);
    window.until(|window| window.tells(SHOWN));
    window.click("Diagnostics");
    let id = world.id();
    let short = |which: &str| id[which].as_str().unwrap()[..7].to_owned();
    let last = format!(
        "The last pull request that opened: {} → {}",
        short("base"),
        short("head")
    );
    window.until(|window| window.tells(&last));
}

/// egui's letters are a little thinner under the light one (FU-0065).
#[test]
fn the_theme_is_the_same_whatever_the_system_has() {
    let theme = |set_up: &dyn Fn(&Context)| {
        let context = Context::default();
        set_up(&context);
        let input = RawInput {
            system_theme: Some(Theme::Light),
            ..RawInput::default()
        };
        context.run_ui(input, |_| ()).textures_delta.clear();
        context.theme()
    };
    assert_eq!(theme(&|_| ()), Theme::Light);
    let ours = theme(&app::wire::set_up);
    assert_eq!(ours, Theme::Dark);
}

/// Neither the thread that reads Functions nor a command that hangs holds it up (D-211).
#[test]
fn what_claude_says_of_the_function_on_the_open_map_reaches_it_past_all_that_hangs() {
    let world = World::opened();
    let mut window = world.start_on_step_1();
    window.until(|window| window.tells(SHOWN) && window.has_diff_of(1));
    let (reading, command) = (Arc::<Hold>::default(), Arc::<Hold>::default());
    window.hang_on_the_next(INSIDE, reading.clone());
    window.click("Open the map of fee");
    reading.wait_until_reached(1);
    window.until(|window| !window.things().is_empty());
    assert_eq!(window.said_of_the_map(), None);
    window.hang_on_the_next(ASKS, command.clone());
    window.click("Understood");
    command.wait_until_reached(1);
    let mut claude = world.claude();
    for line in ["It counts the weeks.", "It counts each week that began."] {
        claude.explains_fee(line);
        window.until(|window| window.said_of_the_map().as_deref() == Some(line));
    }
    assert!(window.is_map());
    // Then nothing more is asked for, and nothing drawn.
    let woken = window.wakes_in(Duration::from_millis(300));
    assert_eq!(woken, 0);
    reading.let_go();
    command.let_go();
    window.until(|window| window.tells("Understood 1 of 3"));
}

/// The name in the row leads to the code of whoever calls it, and back to the diff (D-218).
#[test]
fn the_code_of_a_caller_that_claude_names_is_read_beside_the_map() {
    let world = World::opened();
    let mut window = world.start_on_step_1();
    window.until(|window| window.tells(SHOWN) && window.has_diff_of(1));
    window.click("Open the map of fee");
    window.until(|window| !window.things().is_empty());
    world.claude().routes_fee();
    window.until(|window| window.has_a_button("fee in lib.rs"));
    window.click("fee in lib.rs");
    window.until(|window| window.draws("lending::fee(days_late)"));
    assert!(window.is_map() && !window.has_diff_of(1));
    window.click("Close");
    window.until(|window| window.has_diff_of(1));
}

/// `development/review/abuse-cases.md`, “Flooding” and “Marking for you”.
mod security {
    use super::*;

    #[test]
    fn a_flood_of_explanations_leaves_the_open_map_answering_and_then_shows_the_last() {
        let world = World::opened();
        let mut window = world.start_on_step_1();
        window.until(|window| window.tells(SHOWN) && window.has_diff_of(1));
        window.click("Open the map of fee");
        window.until(|window| !window.things().is_empty());
        let is_over = AtomicBool::new(false);
        thread::scope(|scope| {
            let end = OnDrop(&is_over);
            let clients = [(); 4].map(|()| world.claude());
            let clients = clients.map(|mut claude| {
                let is_over = &is_over;
                scope.spawn(move || {
                    let mut count = 0_u32;
                    while !is_over.load(Ordering::SeqCst) || count < 100 {
                        count += 1;
                        claude.explains_fee(&format!("Line {count}."));
                    }
                })
            });
            for _ in 0..5 {
                window.click("Understood");
                window.until(|window| window.tells("Understood 1 of 3"));
                window.click("Understood");
                window.until(|window| window.tells("Understood 0 of 3"));
                window.click("What was touched");
                assert!(!window.is_map());
                window.click("Open the map of fee");
                window.until(|window| window.is_map() && window.said_of_the_map().is_some());
            }
            drop(end);
            for client in clients {
                client.join().unwrap();
            }
        });
        let last = "The last word.";
        world.claude().explains_fee(last);
        window.until(|window| window.said_of_the_map().as_deref() == Some(last));
    }

    #[test]
    fn a_flood_over_the_socket_leaves_the_window_answering_and_showing_the_newest_state() {
        let world = World::opened();
        let mut window = world.start();
        window.until(|window| window.tells(SHOWN));
        let is_over = AtomicBool::new(false);
        thread::scope(|scope| {
            // Also if anything here fails, or the clients would go on for good.
            let end = OnDrop(&is_over);
            let clients = [(); 4].map(|()| world.claude());
            let clients: Vec<_> = clients
                .into_iter()
                .map(|mut claude| {
                    let is_over = &is_over;
                    scope.spawn(move || {
                        let mut count = 0_u32;
                        while !is_over.load(Ordering::SeqCst) || count < 200 {
                            count += 1;
                            claude.moves(count % 3 + 1);
                            claude.explains(count % 3 + 1, &"x".repeat(2_000));
                        }
                    })
                })
                .collect();
            for _ in 0..5 {
                window.click("Diagnostics");
                window.until(|window| window.tells("Nothing was left out."));
                window.click("Close");
                window.until(|window| window.tells(SHOWN));
            }
            drop(end);
            for client in clients {
                client.join().unwrap();
            }
        });
        let mut claude = world.claude();
        claude.explains(2, "The last word.");
        claude.moves(2);
        window.until(|window| window.tells("Step 2 of 3") && window.tells("The last word."));
        window.until(|window| window.has_diff_of(2));
        assert!(window.tells("Understood 0 of 3"));
    }

    /// The diff is read again for each of them that the window sees.
    #[test]
    fn a_flood_of_annotations_leaves_the_diff_there_and_then_shows_the_lines_of_the_last() {
        let world = World::opened();
        let mut window = world.start_on_step_1();
        window.until(|window| window.tells(SHOWN) && window.has_diff_of(1));
        let far = " /// The loans of one reader.";
        assert!(!window.tells(far), "{:?}", window.told());
        let is_over = AtomicBool::new(false);
        thread::scope(|scope| {
            let end = OnDrop(&is_over);
            let clients = [(); 4].map(|()| world.claude());
            let clients = clients.map(|mut claude| {
                let is_over = &is_over;
                scope.spawn(move || {
                    let mut count = 0_u32;
                    while !is_over.load(Ordering::SeqCst) || count < 100 {
                        count += 1;
                        claude.notes(count % 5 + 5);
                    }
                })
            });
            for _ in 0..10 {
                window.click("Next change");
                window.until(|window| window.has_diff_of(1));
            }
            drop(end);
            for client in clients {
                client.join().unwrap();
            }
        });
        window.click("Unfold all");
        world.claude().notes(3);
        window.until(|window| window.tells(far));
    }

    /// If the failure made it ask again, it would read without end until the checkout is back.
    #[test]
    fn a_diff_that_can_not_be_read_again_stays_and_the_window_comes_to_rest() {
        let world = World::opened();
        let mut window = world.start_on_step_1();
        window.until(|window| window.tells(SHOWN) && window.has_diff_of(1));
        let far = " /// The loans of one reader.";
        let mut claude = world.claude();
        claude.notes(3);
        window.until(|window| window.tells(far));

        world.hides_the_checkout(true);
        // One without Annotations needs no read.
        claude.explains(1, "Not there.");
        window.until(|window| window.tells("Not there."));
        // One wake is for the state and one for the answer. More could come with a slow thread.
        let woken = window.wakes_in(Duration::from_millis(500));
        assert!(woken < 10, "woken {woken} times");
        assert!(window.tells(far), "{:?}", window.told());

        world.hides_the_checkout(false);
        claude.explains(1, "There again.");
        window.until(|window| window.tells("There again.") && !window.tells(far));
        assert!(window.has_diff_of(1));
    }

    struct OnDrop<'a>(&'a AtomicBool);

    impl Drop for OnDrop<'_> {
        fn drop(&mut self) {
            self.0.store(true, Ordering::SeqCst);
        }
    }

    #[test]
    fn a_press_on_understood_marks_nothing_when_the_narrator_has_moved_and_it_is_not_drawn() {
        let world = World::opened();
        let mut window = world.start_on_step_1();
        window.until(|window| window.tells(SHOWN) && window.has_diff_of(1));
        let at = window.middle_of("Understood");
        // The answer to Claude comes after the window was told.
        world.claude().moves(2);
        let button = |pressed| Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        window.frame([Event::PointerMoved(at), button(true)]);
        window.frame([button(false)]);
        window.until(|window| window.tells("Step 2 of 3") && window.has_diff_of(2));
        // The command would have been before this one.
        window.click("Next step");
        window.until(|window| window.tells("Step 3 of 3"));
        assert!(window.tells("Understood 0 of 3"));
    }
}

mod world {
    //! A Repository, a data folder and the window that runs on them, and a program that talks to its
    //! socket.

    use std::fs;
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::net::UnixStream;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::{Arc, Condvar, Mutex};
    use std::thread;
    use std::time::{Duration, Instant};

    use app::wire::Running;
    use egui::accesskit::Role;
    use egui::{Event, Key, Modifiers, Pos2};
    use egui_kittest::kittest::{NodeT, Queryable};
    use egui_kittest::wgpu::{WgpuTestRenderer, create_render_state, default_wgpu_setup};
    use egui_kittest::{Harness, Node};
    use git::fixtures::{Fixture, FixtureFile};
    use serde_json::{Value, json};
    use service::api::inside::Explaining;
    use service::api::{Recent, Service};
    use service::fixtures::PullRequestFixture;
    use service::folder::DataFolder;
    use service::open::open_pull_request;
    use service::socket::path_in;

    /// How long to wait for what has to come. Nothing takes that long unless it never comes.
    const LIMIT: Duration = Duration::from_secs(60);

    /// Holds back what opens, until it is let go.
    #[derive(Default)]
    pub struct Hold {
        now: Mutex<Holding>,
        changed: Condvar,
    }

    #[derive(Default)]
    struct Holding {
        reached: u32,
        is_let_go: bool,
        done: u32,
    }

    impl Hold {
        /// One that holds nothing back.
        fn none() -> Arc<Self> {
            let hold = Self::default();
            hold.let_go();
            Arc::new(hold)
        }

        fn pass<T>(&self, open: impl FnOnce() -> T) -> T {
            self.change(|now| now.reached += 1);
            self.wait(|now| now.is_let_go);
            let opened = open();
            self.change(|now| now.done += 1);
            opened
        }

        pub fn wait_until_reached(&self, times: u32) {
            self.wait(|now| now.reached >= times);
        }

        pub fn wait_until_done(&self, times: u32) {
            self.wait(|now| now.done >= times);
        }

        pub fn let_go(&self) {
            self.change(|now| now.is_let_go = true);
        }

        fn change(&self, change: impl FnOnce(&mut Holding)) {
            change(&mut self.now.lock().unwrap());
            self.changed.notify_all();
        }

        fn wait(&self, is_so: impl Fn(&Holding) -> bool) {
            let now = self.now.lock().unwrap();
            let waited = self
                .changed
                .wait_timeout_while(now, LIMIT, |now| !is_so(now));
            assert!(!waited.unwrap().1.timed_out());
        }
    }

    /// A Repository with a Pull request, and a data folder. Both are removed with it.
    pub struct World {
        pub fixture: PullRequestFixture,
        folder: PathBuf,
    }

    impl World {
        /// Orrery never ran here.
        pub fn new() -> Self {
            Self::with(PullRequestFixture::new().unwrap())
        }

        fn with(fixture: PullRequestFixture) -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            // Short, because the socket's path has a limit.
            let folder = loop {
                let name = format!("orrery-w{}", NEXT.fetch_add(1, Ordering::Relaxed));
                let folder = std::env::temp_dir().canonicalize().unwrap().join(name);
                match fs::create_dir(&folder) {
                    // An earlier run that was stopped may have left this one.
                    Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                    made => {
                        made.unwrap();
                        break folder;
                    }
                }
            };
            Self { fixture, folder }
        }

        /// The Repository was open last.
        pub fn with_repository() -> Self {
            let world = Self::new();
            world.service().open_repository(world.checkout()).unwrap();
            world
        }

        /// Its Pull request was.
        pub fn opened() -> Self {
            Self::with_open(Self::new())
        }

        /// A Pull request was open that turns the one text of a File into the other.
        pub fn between(old: &str, new: &str) -> Self {
            let mut repository = Fixture::new().unwrap();
            let [old, new] = [old, new].map(|text| [FixtureFile::file("a.rs", text)]);
            let base = repository.commit(&[], "Before", &old).unwrap();
            let head = repository.commit(&[&base], "After (#1)", &new).unwrap();
            Self::with_open(Self::with(PullRequestFixture {
                repository,
                base,
                head,
            }))
        }

        fn with_open(world: Self) -> Self {
            let service = world.service();
            service.open_repository(world.checkout()).unwrap();
            service.open_pull_request(&world.fixture.head).unwrap();
            world
        }

        fn service(&self) -> Service {
            Service::new(self.data(), || ())
        }

        fn checkout(&self) -> &Path {
            self.fixture.repository.folder()
        }

        pub fn data(&self) -> DataFolder {
            DataFolder::at(&self.folder).unwrap()
        }

        /// The Pull request, as the Narrator names it.
        pub fn id(&self) -> Value {
            json!({"base": self.fixture.base.to_string(), "head": self.fixture.head.to_string()})
        }

        /// What opens at the next start.
        pub fn last(&self) -> Option<Recent> {
            Recent::read(&self.folder)
        }

        /// What was open last is somewhere else by now.
        pub fn forget_the_checkout(&self) {
            let file = self.folder.join("recent.json");
            let text = fs::read_to_string(&file).unwrap();
            let checkout = self.checkout().canonicalize().unwrap();
            let checkout = checkout.to_str().unwrap();
            assert!(text.contains(checkout), "{text}");
            fs::write(&file, text.replace(checkout, "/nowhere/at/all")).unwrap();
        }

        /// Nothing can be stored where the marks are.
        pub fn loses_the_marks(&self) {
            let folder = self.data().of_repository(self.checkout()).unwrap();
            let file = folder.join("state.sqlite");
            fs::remove_file(&file).unwrap();
            fs::create_dir(&file).unwrap();
        }

        /// Takes the Repository out of the checkout, or puts it back.
        pub fn hides_the_checkout(&self, is_hidden: bool) {
            let [there, away] = [".git", "away"].map(|name| self.checkout().join(name));
            let (from, to) = if is_hidden {
                (there, away)
            } else {
                (away, there)
            };
            fs::rename(from, to).unwrap();
        }

        /// Starts Orrery. Whoever chooses a folder gets that of the Repository.
        pub fn start(&self) -> Window {
            self.start_with(Hold::none(), Hold::none())
        }

        /// The same, past the description of the Pull request that opens again.
        pub fn start_on_step_1(&self) -> Window {
            let mut window = self.start();
            window.until(|window| window.has_a_button(super::ABOUT));
            window.press(Key::Escape);
            window
        }

        /// The same, with every Pull request that opens held back.
        pub fn start_holding(&self, hold: Arc<Hold>) -> Window {
            self.start_with(hold, Hold::none())
        }

        /// The same, with the folder chooser held open.
        pub fn start_choosing(&self, chooser: Arc<Hold>) -> Window {
            self.start_with(Hold::none(), chooser)
        }

        fn start_with(&self, hold: Arc<Hold>, chooser: Arc<Hold>) -> Window {
            let render_state = create_render_state(
                default_wgpu_setup(),
                egui_wgpu::RendererOptions::PREDICTABLE,
            );
            let woken = Arc::<Woken>::default();
            let (wake, data) = (woken.clone(), self.data());
            let checkout = self.checkout().to_owned();
            let running = Running::start(
                &self.data(),
                |listener| {
                    Service::with_opening(data, listener, move |checkout, head, data| {
                        hold.pass(|| open_pull_request(checkout, head, data))
                    })
                },
                Box::new(move || Ok(Some(chooser.pass(|| checkout.clone())))),
                move || wake.wake(),
            );
            let harness = Harness::builder()
                .with_size(app::wire::WINDOW)
                .with_step_dt(1.0 / 60.0)
                .renderer(WgpuTestRenderer::from_render_state(render_state))
                .with_context_setup(app::wire::set_up)
                .allow_missing_glyphs()
                .build_ui_state(
                    |ui, running: &mut Running| {
                        running.deliver();
                        let all = ui.ctx().content_rect();
                        ui.scope_builder(egui::UiBuilder::new().max_rect(all), |ui| {
                            ui.set_clip_rect(all);
                            running.show(ui);
                        });
                    },
                    running.unwrap(),
                );
            Window { harness, woken }
        }

        /// Connects to the socket.
        pub fn claude(&self) -> Claude {
            let stream = UnixStream::connect(path_in(&self.data())).unwrap();
            stream.set_read_timeout(Some(LIMIT)).unwrap();
            Claude {
                stream: BufReader::new(stream),
                id: self.id(),
            }
        }
    }

    impl Drop for World {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.folder);
        }
    }

    /// A program at the socket.
    pub struct Claude {
        stream: BufReader<UnixStream>,
        id: Value,
    }

    impl Claude {
        /// Sends this, which has to be accepted.
        fn says(&mut self, message: &Value) {
            let answer = self.asks(message);
            assert!(answer.get("answer").is_some(), "{answer}");
        }

        fn asks(&mut self, message: &Value) -> Value {
            writeln!(self.stream.get_mut(), "{message}").unwrap();
            let mut answer = String::new();
            self.stream.read_line(&mut answer).unwrap();
            serde_json::from_str(&answer).unwrap()
        }

        /// All that it can read of the Pull request and its Steps, as it comes.
        pub fn reads_everything(&mut self) -> Vec<String> {
            let steps = (1..=3).map(|step| json!({"message": "step", "step": step}));
            let all = [
                json!({"message": "pull_request"}),
                json!({"message": "steps"}),
            ];
            let all = all.into_iter().chain(steps);
            all.map(|message| {
                writeln!(self.stream.get_mut(), "{message}").unwrap();
                let mut answer = String::new();
                self.stream.read_line(&mut answer).unwrap();
                assert!(answer.contains("\"answer\""), "{answer}");
                answer
            })
            .collect()
        }

        /// Moves the Marker, and gives whether that was accepted.
        pub fn tries_to_move(&mut self, step: u32) -> bool {
            let message = json!({"message": "move_marker", "pull_request": self.id, "step": step});
            self.asks(&message).get("answer").is_some()
        }

        /// Moves the Marker to this Step.
        pub fn moves(&mut self, step: u32) {
            self.says(&json!({"message": "move_marker", "pull_request": self.id, "step": step}));
        }

        /// Explains this Step.
        pub fn explains(&mut self, step: u32, text: &str) {
            self.annotates(step, text, &json!([]));
        }

        /// Says something about this line of the first File of Step 1.
        pub fn notes(&mut self, line: u32) {
            let one = json!({"side": "head", "path": "crates/lending/src/loans.rs",
                "first": line, "last": line, "part": null, "words": "Why."});
            self.annotates(1, "Look.", &json!([one]));
        }

        /// Says this of the first step of `fee`.
        pub fn explains_fee(&mut self, line: &str) {
            self.says_of_fee(line, &json!([]));
        }

        /// The same with the one that calls it.
        pub fn routes_fee(&mut self) {
            let one = json!({"path": "crates/lending-wasm/src/lib.rs", "name": "fee"});
            self.says_of_fee("It counts.", &json!([one]));
        }

        fn says_of_fee(&mut self, line: &str, route: &Value) {
            let fee = json!({"path": "crates/lending/src/loans.rs", "name": "fee"});
            let steps = self.asks(&json!({"message": "function_steps", "function": fee}));
            let step = &steps["answer"]["function_steps"]["inside"]["opened"]["steps"][0];
            let step = json!({"number": step["number"], "name": step["name"]["text"], "line": line,
                "ends": null, "holds": null, "calls": null});
            let of = &self.id;
            self.says(
                &json!({"message": "explain_function", "pull_request": of, "function": fee,
                "steps": [step], "inputs": [], "route": route, "by": "Claude"}),
            );
        }

        fn annotates(&mut self, step: u32, text: &str, annotations: &Value) {
            let of = &self.id;
            self.says(
                &json!({"message": "set_narration", "pull_request": of, "step": step,
                "text": text, "by": "Claude", "annotations": annotations}),
            );
        }
    }

    /// How often the window was woken.
    #[derive(Default)]
    struct Woken {
        times: Mutex<u64>,
        /// What the next wake on the thread of this name hangs on, if any is to.
        hang: Mutex<Option<(&'static str, Arc<Hold>)>>,
        changed: Condvar,
    }

    impl Woken {
        fn wake(&self) {
            let name = thread::current().name().map(ToOwned::to_owned);
            let is_it = |hang: &mut (&str, _)| Some(hang.0) == name.as_deref();
            let hang = self.hang.lock().unwrap().take_if(is_it);
            if let Some((_, hang)) = hang {
                hang.pass(|| ());
            }
            *self.times.lock().unwrap() += 1;
            self.changed.notify_all();
        }

        fn times(&self) -> u64 {
            *self.times.lock().unwrap()
        }

        /// Whether it was woken since then, or is before the limit.
        fn is_after(&self, before: u64, limit: Duration) -> bool {
            let times = self.times.lock().unwrap();
            let waited = self
                .changed
                .wait_timeout_while(times, limit, |now| *now == before);
            !waited.unwrap().1.timed_out()
        }
    }

    /// The window. It draws a frame when it is woken, or when you do something.
    pub struct Window {
        harness: Harness<'static, Running>,
        woken: Arc<Woken>,
    }

    impl Window {
        pub fn app(&mut self) -> &mut Running {
            self.harness.state_mut()
        }

        /// The next wake on a thread of this name hangs, and what was to follow it there, until
        /// this is let go.
        pub fn hang_on_the_next(&self, thread: &'static str, hang: Arc<Hold>) {
            self.woken.hang.lock().unwrap().replace((thread, hang));
        }

        /// Draws a frame each time the window is woken, until this is so.
        pub fn until(&mut self, is_so: impl Fn(&Self) -> bool) {
            let since = Instant::now();
            loop {
                let before = self.woken.times();
                self.draw();
                if is_so(self) {
                    return;
                }
                // One limit for all of it: in a flood another wake always comes.
                let left = LIMIT.saturating_sub(since.elapsed());
                let is_woken = !left.is_zero() && self.woken.is_after(before, left);
                assert!(is_woken, "{:?}", self.told());
            }
        }

        /// How often it is woken in this time, with a frame drawn for each.
        pub fn wakes_in(&mut self, time: Duration) -> u64 {
            let (start, since) = (self.woken.times(), Instant::now());
            while let Some(left) = time.checked_sub(since.elapsed()) {
                let before = self.woken.times();
                self.draw();
                self.woken.is_after(before, left);
            }
            self.woken.times() - start
        }

        /// Goes on as long as something moves. In a flood that never ends, so there is a limit.
        fn draw(&mut self) {
            let _ = self.harness.try_run();
        }

        /// One frame with these.
        pub fn frame(&mut self, events: impl IntoIterator<Item = Event>) {
            self.harness.input_mut().events.extend(events);
            self.harness.step();
        }

        pub fn press(&mut self, key: Key) {
            let event = |pressed| Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: Modifiers::NONE,
            };
            self.frame([event(true), event(false)]);
            self.draw();
        }

        pub fn click(&mut self, button: &str) {
            let button = self.button(button);
            button.click_accesskit();
            self.draw();
        }

        fn button<'a>(&'a self, name: &'a str) -> Node<'a> {
            let mut nodes = self.harness.root().children_recursive();
            let found = nodes.find(|node| {
                let node = node.accesskit_node();
                let is_one = matches!(node.role(), Role::Button | Role::CheckBox);
                is_one && node.label().as_deref() == Some(name)
            });
            found.unwrap_or_else(|| panic!("no button {name} beside {:?}", self.told()))
        }

        pub fn has_a_button(&self, name: &str) -> bool {
            self.harness
                .query_by_role_and_label(Role::Button, name)
                .is_some()
        }

        pub fn middle_of(&self, button: &str) -> Pos2 {
            self.button(button).rect().center()
        }

        /// Writes this in the field, in place of what is there.
        pub fn type_in(&mut self, text: &str) {
            let field = self.harness.get_by_role(Role::TextInput);
            field.focus();
            self.draw();
            let all = Modifiers::COMMAND;
            self.harness.key_press_modifiers(all, Key::A);
            self.draw();
            self.frame([Event::Text(text.to_owned())]);
            self.draw();
        }

        pub fn tab_to(&mut self, name: &str) {
            for _ in 0..20 {
                if self.focused().as_deref() == Some(name) {
                    return;
                }
                self.press(Key::Tab);
            }
            panic!("{name} never has the focus");
        }

        /// The name of what has the focus. In a list it is on a row for whoever can't see it.
        pub fn focused(&self) -> Option<String> {
            let mut nodes = self.harness.root().children_recursive();
            let focused = nodes.find(|node| node.is_focused())?;
            let role = focused.accesskit_node().role();
            if matches!(role, Role::ListBoxOption | Role::Label | Role::TreeItem) {
                let mut around = std::iter::successors(focused.parent(), NodeT::parent);
                let is_list = |node: &Node<'_>| {
                    matches!(node.accesskit_node().role(), Role::ListBox | Role::Tree)
                };
                let list = around.find(is_list);
                return list?.accesskit_node().label();
            }
            focused.accesskit_node().label()
        }

        /// The row that is selected in the list.
        pub fn selected(&self) -> Option<String> {
            let mut rows = self.harness.query_all_by_role(Role::TreeItem);
            let is_it = |row: &Node<'_>| row.accesskit_node().is_selected() == Some(true);
            rows.find(is_it)?.accesskit_node().label()
        }

        /// What the window has of what is said of the first step of the Function on the open map.
        pub fn said_of_the_map(&self) -> Option<String> {
            let said = self.harness.state().shell().said_on_map()?;
            match said.explanation() {
                Explaining::Fits(whole) => Some(whole.steps()[0].line().to_string()),
                _ => None,
            }
        }

        pub fn is_map(&self) -> bool {
            let map = self.harness.query_by_role_and_label(Role::ListBox, "Map");
            map.is_some()
        }

        /// What is on the floor that you are on, in words.
        pub fn things(&self) -> Vec<String> {
            let map = self.harness.get_by_role_and_label(Role::ListBox, "Map");
            let items = map.children_recursive();
            items
                .filter_map(|node| node.accesskit_node().label())
                .collect()
        }

        /// Presses the first row of the list that is told so at its start.
        pub fn press_row(&mut self, start: &str) {
            let mut rows = self.harness.get_all_by_role(Role::TreeItem);
            let is_it = |row: &Node<'_>| row.accesskit_node().label().unwrap().starts_with(start);
            let row = rows.find(is_it);
            row.unwrap_or_else(|| panic!("no {start}"))
                .click_accesskit();
            drop(rows);
            self.draw();
        }

        /// By the keys, to the first File in this row of another Step, which has to open for it.
        pub fn go_to_the_file(&mut self, of: &str) {
            self.tab_to(super::LIST);
            for start in [of, "file "] {
                for _ in 0..20 {
                    self.press(Key::ArrowDown);
                    if self.selected().is_some_and(|it| it.starts_with(start)) {
                        break;
                    }
                }
                let selected = self.selected().unwrap();
                assert!(selected.starts_with(start), "{selected}");
                if start != "file " {
                    self.press(Key::ArrowRight);
                }
            }
        }

        /// The Commits of the list, if it is there.
        pub fn rows(&self) -> Vec<String> {
            let list = self
                .harness
                .query_by_role_and_label(Role::ListBox, "Commits");
            let rows = list.into_iter().flat_map(|list| list.children_recursive());
            rows.filter(|row| row.accesskit_node().role() == Role::ListBoxOption)
                .map(|row| row.accesskit_node().label().unwrap())
                .collect()
        }

        /// Every label in the accessibility tree.
        pub fn told(&self) -> Vec<String> {
            let nodes = self.harness.root().children_recursive();
            let labels = nodes.filter(|node| node.accesskit_node().role() == Role::Label);
            labels.filter_map(|node| node.value()).collect()
        }

        pub fn tells(&self, text: &str) -> bool {
            self.told().iter().any(|told| told == text)
        }

        /// Whether the diff has this line in view.
        pub fn draws(&self, line: &str) -> bool {
            self.told().iter().any(|told| told.contains(line))
        }

        /// Whether the diff of this Step is there.
        pub fn has_diff_of(&self, step: u32) -> bool {
            let name = format!("Diff of Step {step} of 3");
            let group = self.harness.query_by_role_and_label(Role::Group, &name);
            group.is_some() && !self.tells("Reading the diff")
        }
    }
}
