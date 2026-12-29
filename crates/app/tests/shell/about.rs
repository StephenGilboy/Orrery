//! `About this pull request`: the title and the description of a Pull request in the window,
//! without Claude (D-127, D-141).

use app::look;
use core_rules::model::Side;
use core_rules::walk::AnnotationDraft;
use egui::accesskit::{Role, Toggled};
use egui::{Event, Key, Modifiers, PointerButton, Pos2, Rect, pos2, vec2};
use service::api::{Command, PullRequestState};
use service::open::OpenWarning;

use super::answers::{Making, pull_request_565};
use super::changes::{after, step};
use super::open::{on_the_map, state_565, with};
use super::opening::{DIAGNOSTICS, PICK, ROW_129};
use super::window::{PaneAsk, Window, commits};

const ABOUT: &str = "About this pull request";
const TITLE: &str = "Signed claims are for one call";
const TOTALS: &str = "10 files, +184 −35: 1 of code, 5 of tests, 4 of paper trail";
const NONE: &str = "This pull request has no description.";
const GO: &str = "Go to step 1";
const DISMISS: &str = "Dismiss until the next start";

/// A body in the shape of Polyphony's.
const BODY: &str = "Before any heading.\n\nWhat changed\n- One scope a call.\n\nWhy\nA read could \
    be used for a write.\n\nSecurity\n- A captured claim.\n\nTests\nThe proof.\n\nReviews\nAPPROVE";

/// #565 with this under its title.
fn described(body: &str) -> PullRequestState {
    said(&format!("{TITLE} (#565)\n\n{body}"))
}

fn said(message: &str) -> PullRequestState {
    let making = Making {
        title: message.to_owned(),
        ..pull_request_565()
    };
    making.state()
}

fn move_to(number: u32) -> Command {
    Command::MoveMarker(step(number))
}

fn understood(number: u32) -> Command {
    Command::SetUnderstood(step(number))
}

fn mouse(at: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

impl Window {
    /// Whether the view is there. Then the map and the diff aren't, and the other way round.
    fn is_about(&self) -> bool {
        let is_there = self.has(Role::Group, ABOUT);
        let is_list = self.has(Role::Tree, super::open::LIST);
        let is_map = self.has(Role::ListBox, "Map");
        assert_eq!(
            [is_list, is_map].map(usize::from).iter().sum::<usize>(),
            usize::from(!is_there)
        );
        assert_eq!(self.has(Role::CheckBox, "Whole file"), !is_there);
        is_there
    }

    fn walked(&mut self) -> Vec<Command> {
        let asked = self.panes_asked().into_iter();
        let walks = asked.filter_map(|ask| match ask {
            PaneAsk::Walk(_, command) => Some(command),
            _ => None,
        });
        walks.collect()
    }

    /// The Narrator moves the Marker from this state.
    fn marker_moves(&mut self, state: &PullRequestState, to: u32) {
        let state = after(state, move_to(to));
        self.answer(|shell, _| shell.update(state));
    }

    /// The button of this name under the steps, or the one in the view.
    fn go_button(&self, name: &str, is_in_view: bool) -> Rect {
        let view = self.places(Role::Group, ABOUT);
        let edge = view.first().map_or(f32::INFINITY, |view| view.min.x);
        let mut its = self.places(Role::Button, name);
        its.retain(|place| (place.min.x > edge) == is_in_view);
        assert_eq!(its.len(), 1, "{name}");
        its[0]
    }

    fn press_go(&mut self, name: &str, is_in_view: bool) {
        let at = self.go_button(name, is_in_view).center();
        self.click_at(at);
        self.run();
    }

    fn title_in_view(&self) -> Rect {
        self.places(Role::Heading, TITLE)[0]
    }
}

mod opening {
    use super::*;

    #[test]
    fn with_a_description_and_no_step_understood_the_view_has_the_room_of_the_map_and_the_diff() {
        let mut window = with(&described(BODY));
        assert!(window.is_about());
        let view = window.part(Role::Group, ABOUT);
        let room = Rect::from_min_max(pos2(420.0, 60.0), pos2(1440.0, 900.0));
        assert_eq!(view, room);
        // The steps are beside it as ever, with the focus.
        assert_eq!(window.focused().as_deref(), Some("Steps"));
        assert!(window.tells("Step 1 of 3"));
        assert_eq!(window.walked(), []);
    }

    #[test]
    fn with_a_step_understood_or_without_a_description_it_opens_as_before() {
        for state in [
            after(&described(BODY), understood(1)),
            after(&described(BODY), understood(3)),
            state_565(),
            described(""),
            described(" \n\n\t\n"),
        ] {
            assert!(!with(&state).is_about());
        }
    }

    #[test]
    fn any_body_is_a_description_and_the_step_of_the_marker_is_named() {
        for body in ["x", "Why", "no known\n\nshape"] {
            assert!(with(&described(body)).is_about(), "{body}");
        }
        let window = with(&after(&described(BODY), move_to(2)));
        assert!(window.is_about());
        assert_eq!(window.places(Role::Button, "Go to step 2").len(), 2);
    }

    /// So the lines are there as soon as the view goes.
    #[test]
    fn the_diff_of_the_step_is_read_while_the_view_is_there() {
        let state = described(BODY);
        let mut window = with(&state);
        assert_eq!(window.panes_asked(), [PaneAsk::Diff(state.id().clone(), 1)]);
    }
}

mod what_it_says {
    use super::*;

    #[test]
    fn title_totals_text_and_button_stand_below_each_other_in_the_order_of_the_message() {
        let window = with(&described(BODY));
        let expected = [
            (Role::Heading, TITLE),
            (Role::Label, TOTALS),
            (Role::Label, "Before any heading."),
            (Role::Heading, "What changed"),
            (Role::Label, "• One scope a call."),
            (Role::Heading, "Why"),
            (Role::Label, "A read could be used for a write."),
        ];
        let places: Vec<_> = expected
            .iter()
            .map(|(role, text)| {
                let places = window.places(*role, text);
                assert_eq!(places.len(), 1, "{text}");
                places[0]
            })
            .collect();
        for pair in places.windows(2) {
            assert!(pair[0].max.y <= pair[1].min.y, "{pair:?}");
            assert_eq!(pair[0].min.x, pair[1].min.x);
        }
        let last = window.go_button(GO, true);
        assert!(places[6].max.y < last.min.y && last.max.y < 900.0);
        // In the middle of the room, in a column of 760.
        assert_eq!(places[0].min.x, 420.0 + (1020.0 - 760.0) / 2.0);
        let main = look::MAIN_BUTTON;
        assert_eq!(window.fill_at(last), Some(main));
    }

    #[test]
    fn a_message_in_no_known_shape_is_all_there_and_only_the_first_text_has_no_heading() {
        let body = "Summary\n\nOne.\n\n## Other\nTwo.\n\nWhy\nThree.";
        let window = with(&described(body));
        assert_eq!(window.names(Role::Heading), [TITLE, "Why"]);
        let told = window.told().join("\n");
        for part in ["Summary", "One.", "Other", "Two."] {
            assert!(told.contains(part), "{part}: {told}");
        }
    }

    #[test]
    fn a_heading_with_no_text_is_there_and_nothing_under_it() {
        let window = with(&described("What changed\n\nWhy\nThree."));
        assert_eq!(window.names(Role::Heading), [TITLE, "What changed", "Why"]);
        let below = window.told().into_iter().skip_while(|told| told != TOTALS);
        assert_eq!(below.collect::<Vec<_>>(), [TOTALS, "Three."]);
        assert_eq!(window.count_silent(), 0);
    }

    #[test]
    fn a_title_of_1000_characters_is_whole_in_the_view_and_has_three_rows_in_the_steps() {
        let title = "word ".repeat(200);
        let title = title.trim_end();
        let mut window = with(&said(&format!("{title}\n\nText")));
        for size in [[1440.0, 900.0], app::wire::SMALLEST] {
            window.resize(size);
            let titles = window.drawn_with(title);
            assert_eq!(titles.len(), 2);
            let cut: Vec<_> = titles.iter().map(|(_, is_cut)| *is_cut).collect();
            assert_eq!(cut, [true, false]);
            let steps = window.part(Role::ListBox, "Steps").max.x;
            let room = window.part(Role::Group, ABOUT).x_range();
            assert!(titles[0].0.max.x <= steps && room.contains(titles[1].0.max.x));
        }
    }

    #[test]
    fn a_kind_without_a_file_is_not_in_the_totals() {
        let made = |files: &[(&str, usize, usize)]| {
            let files = files.iter().map(|(path, removed, added)| {
                super::super::answers::Made::counted(path, *removed, *added)
            });
            Making {
                title: "One\n\nText".to_owned(),
                ..Making::of(files.collect())
            }
        };
        let code = ("src/lib.rs", 1, 2);
        let tests = ("tests/one.rs", 0, 3);
        let paper = ("README.md", 4, 0);
        for (files, totals) in [
            (&[code][..], "1 file, +2 −1: 1 of code"),
            (
                &[tests, paper],
                "2 files, +3 −4: 1 of tests, 1 of paper trail",
            ),
            (
                &[code, paper],
                "2 files, +2 −5: 1 of code, 1 of paper trail",
            ),
        ] {
            let window = with(&made(files).state());
            assert!(window.tells(totals), "{totals}: {:?}", window.told());
        }
    }

    #[test]
    fn without_a_description_it_says_so_when_you_ask_for_it() {
        let mut window = with(&state_565());
        window.click(ABOUT);
        assert!(window.is_about());
        assert!(window.tells(NONE) && window.tells(TOTALS));
        assert_eq!(window.names(Role::Heading), [TITLE]);
        window.press_go(GO, true);
        assert!(!window.is_about());
    }

    #[test]
    fn it_matches_the_stored_image() {
        let body = "The pass for one call carries one permission, and no other.\n\nWhat changed\n\
            - `claims_for_routed` puts in the scope that the called tool requires,\n  and leaves \
            out every other scope that the caller has.\n- The check and the claims still come \
            from **one** place.\n\nWhy\nA pass that was captured from a read could be used for a \
            write, because it\nheld all that the caller may do. Nobody needs that: a tool names \
            the one\nscope that it asks for.\n\nSecurity\n- A captured pass is refused.\n\n\
            Tests\nBoth ways in, in Rust and at the edge.\n\nReviews\nCode review: APPROVE";
        let mut window = with(&described(body));
        window.click("Tests");
        window.tab_to("Steps");
        window.assert_matches_stored("about");
    }
}

mod folding {
    use super::*;

    const RECORD: [&str; 3] = ["Security", "Tests", "Reviews"];

    fn open(window: &Window) -> Vec<bool> {
        let open = RECORD.iter().map(|name| window.expanded(name).unwrap());
        open.collect()
    }

    #[test]
    fn security_tests_and_reviews_are_folded_at_first_below_each_other() {
        let window = with(&described(BODY));
        assert_eq!(open(&window), [false; 3]);
        for text in ["A captured claim.", "The proof.", "APPROVE"] {
            assert!(!window.told().iter().any(|told| told.contains(text)));
            assert!(
                !window
                    .drawn()
                    .iter()
                    .any(|(drawn, ..)| drawn.contains(text))
            );
        }
        let rows = RECORD.map(|name| window.part(Role::Button, name));
        assert_eq!(rows.map(|row| row.height()), [35.0; 3]);
        assert_eq!(rows[0].max.y, rows[1].min.y);
        assert_eq!(rows[1].max.y, rows[2].min.y);
        assert_eq!(rows[2].width(), 760.0);
        assert!(rows[2].max.y < window.go_button(GO, true).min.y);
        // The others are open and nothing folds them.
        assert_eq!(window.names(Role::Heading), [TITLE, "What changed", "Why"]);
    }

    #[test]
    fn a_click_space_and_return_open_and_fold_one_and_leave_the_others() {
        for key in [None, Some(Key::Space), Some(Key::Enter)] {
            let mut window = with(&described(BODY));
            if key.is_some() {
                window.tab_to("Tests");
            }
            for is_open in [true, false, true] {
                match key {
                    // Anywhere on the row.
                    None => {
                        let row = window.part(Role::Button, "Tests");
                        window.click_at(row.right_center() - vec2(3.0, 0.0));
                        window.run();
                    }
                    Some(key) => window.press(key),
                }
                assert_eq!(open(&window), [false, is_open, false], "{key:?}");
                assert_eq!(window.tells("The proof."), is_open);
                assert_eq!(window.focused().as_deref(), Some("Tests"));
                assert!(window.has_a_ring());
            }
            let texts = window.part(Role::Label, "The proof.");
            assert!(texts.min.y > window.part(Role::Button, "Tests").max.y);
            assert!(texts.max.y < window.part(Role::Button, "Reviews").min.y);
            assert!(window.is_about());
            assert_eq!(window.walked(), []);
        }
    }

    #[test]
    fn a_key_that_is_held_down_counts_once() {
        for key in [Key::Space, Key::Enter] {
            let mut window = with(&described(BODY));
            window.tab_to("Security");
            window.hold(key, 9);
            assert_eq!(open(&window), [true, false, false], "{key:?}");
        }
    }

    #[test]
    fn each_is_one_stop_and_comes_into_view() {
        let lines = "One.\n\n".repeat(200);
        let mut window = with(&described(&format!("{lines}{BODY}")));
        window.focus_view();
        let view = window.part(Role::Group, ABOUT);
        for name in RECORD {
            window.press(Key::Tab);
            assert_eq!(window.focused().as_deref(), Some(name));
            assert!(
                view.contains_rect(window.part(Role::Button, name)),
                "{name}"
            );
        }
        window.press(Key::Tab);
        assert_eq!(window.focused().as_deref(), Some(GO));
        // The keys of the view work there too.
        window.tab_to("Tests");
        let at = window.part(Role::Button, "Tests").min.y;
        window.press(Key::ArrowUp);
        assert_eq!(window.part(Role::Button, "Tests").min.y, at + 54.0);
        window.press(Key::ArrowRight);
        assert!(!window.is_about());
        assert_eq!(window.focused().as_deref(), Some("Steps"));
    }

    #[test]
    fn what_is_open_stays_so_until_another_pull_request_opens() {
        let mut window = with(&described(BODY));
        window.click("Reviews");
        window.press(Key::Escape);
        window.click(ABOUT);
        assert_eq!(open(&window), [false, false, true]);
        window.click(PICK);
        let asked = window.list_asked();
        window.list(asked, Ok(commits(30)));
        let asked = window.open_row(ROW_129);
        let another = Making {
            title: format!("{TITLE}\n\n{BODY}"),
            head: 'c',
            ..pull_request_565()
        };
        let another = another.state();
        window.pull_request(asked, Ok(another));
        assert_eq!(open(&window), [false; 3]);
    }

    #[test]
    fn one_that_folds_at_the_end_leaves_no_room_below_it() {
        let lines = "One.\n\n".repeat(200);
        let mut window = with(&described(&format!("Text\n\nTests\n{lines}")));
        window.tab_to("Tests");
        window.press(Key::Space);
        window.press_at_once(&[Key::PageDown; 50]);
        assert!(window.part(Role::Button, "Tests").max.y < 0.0);
        window.press(Key::Space);
        let title = window.title_in_view();
        assert_eq!(title.min.y, 88.0);
        assert!(window.go_button(GO, true).max.y < 900.0);
    }

    #[test]
    fn one_without_a_text_has_nothing_to_open() {
        let window = with(&described("Text\n\nSecurity\n\nTests\n\nReviews\nAPPROVE"));
        assert_eq!(window.names(Role::Heading), [TITLE, "Security", "Tests"]);
        assert_eq!(window.expanded("Reviews"), Some(false));
    }

    #[test]
    fn a_folded_one_counts_for_the_limit() {
        let window = with(&described(&format!(
            "Text\n\nTests\n{}",
            "é".repeat(100_000)
        )));
        assert_eq!(window.expanded("Tests"), Some(false));
        assert!(window.tells("4 more characters are not shown."));
    }
}

/// The breaks of a message after some 72 letters aren't seen.
#[test]
fn lines_are_joined_in_the_view_and_a_narration_has_its_own() {
    let state = described("One\ntwo\n- three\n  four\n\nRefs: a\nSee: b");
    let narration = Command::SetNarration {
        step: step(1),
        text: "Five\nsix".to_owned(),
        annotations: vec![],
        by: "Claude".to_owned(),
    };
    let window = with(&after(&state, narration));
    assert!(window.is_about());
    assert!(window.tells("One two\n• three four\n\nRefs: a\nSee: b"));
    assert!(window.tells("Five\nsix"));
}

mod the_steps_pane {
    use super::*;

    /// The diff has the room of the view then, or nothing of the note would be seen.
    #[test]
    fn go_through_the_code_puts_the_view_away() {
        let narration = Command::SetNarration {
            step: step(1),
            text: "What changed".to_owned(),
            annotations: vec![AnnotationDraft {
                side: Side::Head,
                path: "crates/counterpoint/src/calls.rs".to_owned(),
                first: 470,
                last: 470,
                part: None,
                words: "Here.".to_owned(),
            }],
            by: "Claude".to_owned(),
        };
        let mut window = with(&after(&described(BODY), narration));
        assert!(window.is_about());
        window.click("Go through the code (1)");
        assert!(!window.is_about());
    }

    #[test]
    fn it_has_no_tiles_and_no_totals_and_the_row_of_the_button_takes_36_of_their_room() {
        let window = with(&state_565());
        assert!(!window.told().iter().any(|told| {
            told.contains("Code: ") || told.contains("Tests: ") || told.contains("+184")
        }));
        let title = window.place_of(TITLE);
        let button = window.part(Role::Button, ABOUT);
        assert_eq!(button.height(), 24.0);
        assert_eq!(button.min, pos2(24.0, title.max.y + 12.0));
        let next = window.place_of("Step 1 of 3");
        assert!((next.min.y - button.max.y - 12.0).abs() <= 2.0, "{next}");
    }

    #[test]
    fn the_button_shows_the_view_and_puts_it_away_and_says_which() {
        let mut window = with(&state_565());
        let toggled = |window: &Window| window.toggled(ABOUT);
        assert_eq!(toggled(&window), Some(Toggled::False));
        let button = window.part(Role::Button, ABOUT);
        assert_eq!(window.fill_at(button), Some(look::PANE));
        for how in ["click", "Space", "Return"] {
            for is_there in [true, false] {
                match how {
                    "click" => window.click(ABOUT),
                    "Space" => window.hold(Key::Space, 9),
                    _ => window.hold(Key::Enter, 9),
                }
                assert_eq!(window.is_about(), is_there, "{how}");
                assert_eq!(toggled(&window), Some(Toggled::from(is_there)));
                assert_eq!(window.focused().as_deref(), Some(ABOUT));
                let fill = if is_there { look::TEXT } else { look::PANE };
                assert_eq!(window.fill_at(button), Some(fill));
            }
        }
        assert_eq!(window.walked(), []);
    }
}

/// How the view is put away.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Way {
    Button,
    GoBelowTheSteps,
    GoInTheView,
    Right,
    Escape,
    CurrentRow,
    OtherRow,
    Narrator,
}

mod going_away {
    use super::*;

    impl Window {
        fn put_away(&mut self, way: Way, state: &PullRequestState) {
            match way {
                Way::Button => self.click(ABOUT),
                Way::GoBelowTheSteps => self.press_go(GO, false),
                Way::GoInTheView => self.press_go(GO, true),
                Way::Right => self.press(Key::ArrowRight),
                Way::Escape => self.press(Key::Escape),
                Way::CurrentRow => {
                    self.click_row("1, counterpoint, What changed: 1 file, +10 −14");
                }
                Way::OtherRow => self.click_row("2, The proof, 5 files, +76 −18"),
                Way::Narrator => self.marker_moves(state, 2),
            }
        }
    }

    #[test]
    fn each_way_puts_it_away_and_leaves_or_gives_the_focus() {
        let state = described(BODY);
        let steps = Some("Steps");
        for (way, from_list, from_view) in [
            (Way::Button, Some(ABOUT), Some(ABOUT)),
            (Way::GoBelowTheSteps, Some("Next step"), Some("Next step")),
            (Way::GoInTheView, steps, steps),
            (Way::Right, steps, steps),
            (Way::Escape, steps, steps),
            (Way::CurrentRow, steps, steps),
            (Way::OtherRow, steps, steps),
            (Way::Narrator, steps, steps),
        ] {
            for (is_in_view, after) in [(false, from_list), (true, from_view)] {
                let mut window = with(&state);
                if is_in_view {
                    window.focus_view();
                }
                window.put_away(way, &state);
                assert!(!window.is_about(), "{way:?}");
                assert_eq!(window.focused().as_deref(), after, "{way:?}, {is_in_view}");
                let walked = match way {
                    Way::OtherRow => vec![move_to(2)],
                    _ => vec![],
                };
                assert_eq!(window.walked(), walked, "{way:?}");
            }
        }
    }

    /// From the button in the view the focus has nowhere to stay.
    #[test]
    fn the_button_in_the_view_gives_the_focus_to_the_list_by_key_too() {
        for key in [Key::Space, Key::Enter] {
            let mut window = with(&described(BODY));
            window.focus_view();
            window.press(Key::Tab);
            window.tab_to(GO);
            window.hold(key, 9);
            assert!(!window.is_about());
            assert_eq!(window.focused().as_deref(), Some("Steps"));
            assert_eq!(window.walked(), []);
        }
    }

    #[test]
    fn escape_counts_wherever_the_focus_is_and_leaves_it_there_while_it_is_held() {
        let state = with_warning(described(BODY));
        for name in [
            ABOUT,
            "Copy the message",
            "Back",
            "Understood",
            DIAGNOSTICS,
            PICK,
            DISMISS,
        ] {
            let mut window = with(&state);
            window.focus(name);
            window.hold(Key::Escape, 9);
            assert!(!window.is_about(), "{name}");
            assert_eq!(window.focused().as_deref(), Some(name));
        }
    }

    #[test]
    fn escape_with_another_key_does_nothing_and_without_the_view_it_does_what_it_did() {
        let mut window = with(&described(BODY));
        window.press_with(Modifiers::SHIFT, Key::Escape);
        assert!(window.is_about());
        window.press(Key::Escape);
        assert!(!window.is_about());
        window.press(Key::Escape);
        assert!(!window.is_about());
        assert_eq!(window.focused(), None);
    }

    #[test]
    fn an_escape_that_is_held_since_the_diagnostics_leaves_the_view_there() {
        let mut window = with(&described(BODY));
        window.click(DIAGNOSTICS);
        window.hold(Key::Escape, 9);
        assert!(window.is_about());
    }

    #[test]
    fn the_map_and_the_diff_come_back_as_they_were_left() {
        let mut window = on_the_map(&state_565());
        window.serve_diff();
        window.go_into("library Counterpoint");
        window.select("calls.rs");
        window.press(Key::Plus);
        window.focus("function claims_for_call, only the comment above it changed, +7 −6");
        window.press(Key::Space);
        window.tab_to("Diff of Step 1 of 3");
        window.press(Key::ArrowDown);
        let drawn = |window: &Window| {
            let mut all = window.drawn();
            all.retain(|(text, ..)| text != ABOUT);
            all
        };
        window.click(ABOUT);
        window.press(Key::Escape);
        let left = drawn(&window);
        assert!(window.tells("2 changes, 1 folded"));
        let selected = window.on_map();
        window.click(ABOUT);
        window.press(Key::PageDown);
        window.click(ABOUT);
        assert_eq!(window.on_map(), selected);
        assert_eq!(drawn(&window), left);
        assert_eq!(window.panes_asked(), []);
    }

    #[test]
    fn a_narration_leaves_it_there() {
        let state = described(BODY);
        let mut window = with(&state);
        let narration = Command::SetNarration {
            step: step(1),
            text: "What it is.".to_owned(),
            annotations: vec![],
            by: "Claude".to_owned(),
        };
        window.answer(|shell, _| shell.update(after(&state, narration)));
        assert!(window.is_about() && window.tells("What it is."));
    }
}

mod the_buttons_below_the_steps {
    use super::*;

    #[test]
    fn the_main_one_goes_to_the_step_of_the_marker_and_back_and_understood_do_nothing() {
        for number in [1, 2, 3] {
            let mut window = with(&after(&described(BODY), move_to(number)));
            for name in ["Back", "Understood"] {
                assert!(window.is_disabled(name), "{name}");
                window.click(name);
                window.press(Key::Space);
                window.press(Key::Enter);
            }
            window.press(Key::ArrowLeft);
            assert!(window.is_about());
            assert!(!window.has(Role::Button, "Next step"));
            let main = window.go_button(&format!("Go to step {number}"), false);
            assert_eq!(window.fill_at(main), Some(look::MAIN_BUTTON));
            window.press_go(&format!("Go to step {number}"), false);
            assert!(!window.is_about());
            assert_eq!(window.walked(), []);
            assert!(window.tells(&format!("Step {number} of 3")));
        }
    }

    #[test]
    fn a_step_that_is_understood_can_not_be_cleared_from_there() {
        let mut window = with(&after(&described(BODY), understood(1)));
        window.click(ABOUT);
        assert_eq!(window.toggled("Understood"), Some(Toggled::True));
        window.click("Understood");
        assert_eq!(window.walked(), []);
    }

    #[test]
    fn one_press_never_passes_the_step_however_long_it_is() {
        for key in [Key::Space, Key::Enter, Key::ArrowRight] {
            for is_in_view in [false, true] {
                let mut window = with(&described(BODY));
                if is_in_view {
                    window.focus_view();
                    if key != Key::ArrowRight {
                        window.press(Key::Tab);
                        window.tab_to(GO);
                    }
                } else if key != Key::ArrowRight {
                    window.tab_to(GO);
                }
                window.hold(key, 9);
                assert!(!window.is_about(), "{key:?}");
                assert_eq!(window.walked(), [], "{key:?}, {is_in_view}");
            }
        }
        // The next one goes on.
        let mut window = with(&described(BODY));
        window.press(Key::ArrowRight);
        window.press(Key::ArrowRight);
        assert_eq!(window.walked(), [move_to(2)]);
    }

    #[test]
    fn two_presses_in_one_frame_are_one() {
        let mut window = with(&described(BODY));
        window.press_at_once(&[Key::ArrowRight, Key::ArrowRight]);
        assert!(!window.is_about());
        assert_eq!(window.walked(), []);
        let mut window = with(&described(BODY));
        window.press_at_once(&[Key::Escape, Key::ArrowRight]);
        assert!(!window.is_about());
        assert_eq!(window.walked(), []);
    }

    /// The view was asked for in the frame before, and comes with this one.
    #[test]
    fn a_key_does_nothing_to_a_view_that_was_not_drawn_yet() {
        for key in [Key::ArrowRight, Key::ArrowLeft] {
            let mut window = with(&described(BODY));
            window.press(Key::Escape);
            let at = window.part(Role::Button, ABOUT).center();
            window.frame([Event::PointerMoved(at)]);
            window.frame([mouse(at, true)]);
            window.frame([mouse(at, false)]);
            window.press(key);
            assert!(window.is_about(), "{key:?}");
            assert_eq!(window.walked(), []);
        }
    }

    /// The view goes under a Right that stays down.
    #[test]
    fn a_right_that_was_meant_for_the_view_does_nothing_until_it_is_let_go() {
        let state = described(BODY);
        let mut window = with(&state);
        let moved = after(&state, move_to(2));
        window.answer_undrawn(|shell, _| shell.update(moved));
        window.hold(Key::ArrowRight, 9);
        assert!(!window.is_about());
        assert_eq!(window.walked(), []);
        window.press(Key::ArrowRight);
        assert_eq!(window.walked(), [move_to(3)]);
    }

    /// The Marker moves and nothing is drawn before the key comes.
    #[test]
    fn a_key_for_the_view_that_just_went_does_not_pass_the_step_the_marker_moved_to() {
        for key in [Key::ArrowRight, Key::ArrowLeft, Key::Space] {
            let state = described(BODY);
            let mut window = with(&state);
            if key == Key::Space {
                window.tab_to(GO);
            }
            let moved = after(&state, move_to(2));
            window.answer_undrawn(|shell, _| shell.update(moved));
            window.press(key);
            assert!(!window.is_about());
            assert_eq!(window.walked(), [], "{key:?}");
            window.press(key);
            assert_eq!(window.walked().len(), 1, "{key:?}");
        }
    }

    #[test]
    fn a_press_that_the_view_comes_or_goes_under_does_nothing() {
        for name in [GO, "Understood", "Back"] {
            for way in ["marker", "Escape", "Right"] {
                let state = described(BODY);
                let mut window = with(&state);
                let at = if name == GO {
                    window.go_button(GO, false).center()
                } else {
                    window.part(Role::Button, name).center()
                };
                window.frame([Event::PointerMoved(at)]);
                window.frame([mouse(at, true)]);
                match way {
                    "marker" => window.marker_moves(&state, 2),
                    "Escape" => window.press(Key::Escape),
                    _ => window.press(Key::ArrowRight),
                }
                assert!(!window.is_about());
                window.frame([mouse(at, false)]);
                window.run();
                assert_eq!(window.walked(), [], "{name}, {way}");
                window.click("Next step");
                assert_eq!(window.walked().len(), 1);
            }
        }
        // And the other way round: it comes by key while the mouse is down.
        for name in ["Next step", "Understood"] {
            let mut window = with(&after(&described(BODY), understood(3)));
            let at = window.part(Role::Button, name).center();
            window.frame([Event::PointerMoved(at)]);
            window.frame([mouse(at, true)]);
            window.focus(ABOUT);
            window.press(Key::Space);
            assert!(window.is_about());
            window.frame([mouse(at, false)]);
            window.run();
            assert!(window.is_about(), "{name}");
            assert_eq!(window.walked(), [], "{name}");
        }
    }

    /// Else a press to put the view away would show it again.
    #[test]
    fn a_press_on_the_button_of_the_view_that_just_went_does_not_bring_it_back() {
        let state = described(BODY);
        let mut window = with(&state);
        let at = window.part(Role::Button, ABOUT).center();
        window.frame([Event::PointerMoved(at)]);
        window.frame([mouse(at, true)]);
        window.marker_moves(&state, 2);
        window.frame([mouse(at, false)]);
        window.run();
        assert!(!window.is_about());
    }

    #[test]
    fn every_button_is_whole_in_the_smallest_window() {
        let files = (0..23).map(|i| format!("crates/package-{i:02}"));
        let packages: Vec<_> = files.map(|folder| (folder.clone(), folder)).collect();
        let made = |(folder, _): &(String, String)| {
            super::super::answers::Made::counted(&format!("{folder}/src/lib.rs"), 1, 2)
        };
        let making = Making {
            title: "Many\n\nText".to_owned(),
            files: packages.iter().map(made).collect(),
            packages: packages.clone(),
            ..Making::of(vec![])
        };
        let state = after(&after(&making.state(), move_to(23)), understood(23));
        let mut window = with(&state);
        window.resize(app::wire::SMALLEST);
        window.click(ABOUT);
        assert!(window.is_about());
        let steps = window.part(Role::Group, ABOUT).min.x;
        let main = window.go_button("Go to step 23", false);
        let last = window.part(Role::Button, "Understood");
        assert!(window.drawn_with("✓ Understood")[0].0.max.x < last.max.x);
        assert!(main.max.x < last.min.x && last.max.x <= steps, "{last}");
        assert_eq!(window.assert_buttons_whole(), 7);
    }
}

mod scrolling_and_the_focus {
    use super::*;

    fn long() -> PullRequestState {
        said(&long_message())
    }

    fn long_message() -> String {
        let lines: Vec<_> = (0..300).map(|line| format!("Line {line}.\n\n")).collect();
        format!("{TITLE} (#565)\n\n{}", lines.concat())
    }

    #[test]
    fn tab_goes_from_the_steps_to_the_view_and_then_to_its_button_which_comes_into_view() {
        let mut window = with(&long());
        let mut stops = Vec::new();
        for _ in 0..10 {
            stops.push(window.focused().unwrap());
            assert!(window.has_a_ring(), "{stops:?}");
            window.press(Key::Tab);
        }
        let below = ["Copy the message", "Back", GO, "Understood", ABOUT, GO];
        let bar = [DIAGNOSTICS, PICK, ABOUT];
        let expected = [&["Steps"][..], &below, &bar].concat();
        assert_eq!(stops, expected);

        let mut window = with(&long());
        window.focus_view();
        let top = window.title_in_view().min.y;
        window.press(Key::PageDown);
        assert_eq!(window.title_in_view().min.y, top - (840.0 - 36.0));
        window.press(Key::PageUp);
        window.press(Key::Tab);
        let button = window.go_button(GO, true);
        assert!(window.part(Role::Group, ABOUT).contains_rect(button));
    }

    #[test]
    fn a_click_on_the_text_gives_the_view_the_focus() {
        for text in [TITLE, "Before any heading.", "Why"] {
            let mut window = with(&described(BODY));
            let role = if text.starts_with("Before") {
                Role::Label
            } else {
                Role::Heading
            };
            let at = window.places(role, text)[0].center();
            window.click_at(at);
            window.run();
            assert_eq!(window.focused_role(), Some((Role::Group, ABOUT.to_owned())));
            assert!(window.is_about());
        }
    }

    #[test]
    fn the_wheel_and_each_key_scroll_to_the_end_at_every_size() {
        for size in [
            [1440.0, 900.0],
            app::wire::SMALLEST,
            [600.0, 300.0],
            [300.0, 200.0],
        ] {
            for key in [Some(Key::ArrowDown), Some(Key::PageDown), None] {
                let mut window = with(&long());
                window.resize(size);
                let view = window.part(Role::Group, ABOUT);
                let mut texts = window.galleys();
                texts.retain(|(at, _)| at.min.x > view.min.x && at.min.y > view.min.y);
                assert!(texts.len() > 2 && !texts.iter().any(|(_, text)| text.elided));
                window.focus_view();
                match key {
                    Some(key) => (0..30).for_each(|_| window.press_at_once(&[key; 20])),
                    None => {
                        let at = window.part(Role::Group, ABOUT).center();
                        window.wheel(at, 100_000.0);
                    }
                }
                window.run();
                let view = window.part(Role::Group, ABOUT);
                let button = window.go_button(GO, true);
                assert!(
                    button.max.y <= view.max.y,
                    "{size:?}, {key:?}: {button} in {view}"
                );
                assert!(button.max.y > view.max.y - 40.0);
                if size[0] < 1440.0 {
                    assert_eq!(button.min.x, view.min.x + 24.0, "{size:?}");
                }
                window.press(Key::ArrowUp);
                assert_eq!(window.go_button(GO, true).min.y, button.min.y + 54.0);
            }
        }
    }

    #[test]
    fn it_stays_where_you_scrolled_it() {
        let mut window = with(&long());
        window.focus_view();
        window.press(Key::PageDown);
        let at = window.title_in_view();
        window.press(Key::Escape);
        window.click(ABOUT);
        assert_eq!(window.title_in_view(), at);
    }

    #[test]
    fn another_pull_request_begins_at_its_top() {
        let mut window = with(&long());
        window.resize([1440.0, 400.0]);
        let title = window.title_in_view();
        window.focus_view();
        window.press(Key::PageDown);
        assert_ne!(window.title_in_view(), title);
        window.press(Key::Escape);
        window.click(PICK);
        let asked = window.list_asked();
        window.list(asked, Ok(commits(30)));
        let asked = window.open_row(ROW_129);
        let another = Making {
            title: long_message(),
            head: 'c',
            ..pull_request_565()
        };
        let another = another.state();
        window.pull_request(asked, Ok(another));
        assert_eq!(window.title_in_view(), title);
    }

    #[test]
    fn it_can_be_drawn_in_a_window_of_any_size() {
        let mut window = with(&described(BODY));
        for size in [[1.0, 1.0], [40.0, 900.0], [500.0, 61.0], [3_000.0, 200.0]] {
            window.resize(size);
            window.press(Key::PageDown);
            assert!(window.has(Role::Group, ABOUT), "{size:?}");
        }
    }

    /// All of it, in view or not: a screen reader reads it in one go.
    #[test]
    fn a_screen_reader_has_the_whole_text_also_what_is_out_of_view() {
        let window = with(&long());
        let told = window.told();
        let text = told
            .iter()
            .find(|told| told.starts_with("Line 0."))
            .unwrap();
        assert!(text.contains("Line 299."));
        assert!(!told.iter().any(|told| told == NONE));
    }
}

/// `development/review/abuse-cases.md`: the message is text from the Repository.
mod security {
    use super::*;

    #[test]
    fn nothing_in_a_message_can_be_pressed_or_gets_the_focus() {
        let body = "[Go to step 1](https://example.com)\n\nGo to step 1\n\n<button>Understood\
            </button>\n\n![Next step](x.png)\n\nhttps://example.com\n\nWhy\n**Go to step 1**";
        let plain = with(&described("Text"));
        let mut window = with(&described(body));
        assert_eq!(window.buttons(), plain.buttons());
        for link in [
            "[Go to step 1](https://example.com)",
            "<button>",
            "![Next step](x.png)",
        ] {
            assert!(
                window.told().iter().any(|told| told.contains(link)),
                "{link}"
            );
        }
        assert!(!window.has(Role::Link, "Go to step 1"));
        // Not at any place of the text.
        let view = window.part(Role::Group, ABOUT);
        let button = window.go_button(GO, true);
        for y in (view.min.y as u32 + 5..button.min.y as u32).step_by(9) {
            for x in [600.0, 700.0] {
                window.click_at(pos2(x, y as f32));
                assert!(window.is_about(), "{x}, {y}");
                assert_eq!(window.focused_role(), Some((Role::Group, ABOUT.to_owned())));
            }
        }
        assert_eq!(window.walked(), []);
    }

    #[test]
    fn marks_that_turn_text_around_or_cannot_be_seen_stand_as_numbers() {
        let window = with(&said(
            "Safe\u{202e}title\u{200b}\n\nText\u{202e}and\u{feff}\n\nWhy\n`a\u{2066}b`",
        ));
        let number = "Safe[U+202E]title[U+200B]";
        assert_eq!(window.names(Role::Heading), [number, "Why"]);
        for told in [number, "Text[U+202E]and[U+FEFF]", "a[U+2066]b"] {
            assert!(window.tells(told), "{told}: {:?}", window.told());
        }
        let odd = |c: char| "\u{202e}\u{200b}\u{feff}\u{2066}".contains(c);
        assert!(!window.drawn().iter().any(|(text, ..)| text.contains(odd)));
        assert_eq!(window.drawn_with(number).len(), 2);
    }

    #[test]
    fn a_message_of_more_than_100_000_characters_says_how_many_are_missing() {
        let one = "é".repeat(60_000);
        for (more, words) in [
            (40_000, None),
            (40_001, Some("1 more character is not shown.")),
            (52_345, Some("12,345 more characters are not shown.")),
        ] {
            let two = "ü".repeat(more);
            let body = format!("{one}\n\nWhy\n{two}\n\n");
            let window = with(&described(&body));
            let told = window.told();
            let count = |c| {
                told.iter()
                    .map(|told| told.matches(c).count())
                    .sum::<usize>()
            };
            assert_eq!((count('é'), count('ü')), (60_000, 40_000));
            let last = told.iter().find(|told| told.contains("more character"));
            assert_eq!(last.map(String::as_str), words);
        }
    }

    /// Each text that is drawn before and after is the very same one, not one like it.
    #[test]
    fn a_huge_message_is_laid_out_once_and_not_again_when_it_is_scrolled() {
        let lines: Vec<_> = (0..12_000).map(|line| format!("{line}\n\n")).collect();
        for body in [
            "word ".repeat(20_000),
            "```\ncode\n```\n".repeat(6_000),
            lines.concat(),
            "x".repeat(1_900_000),
        ] {
            let mut window = with(&described(&body));
            window.focus_view();
            let first = &body.trim_start_matches(['`', '\n'])[..1];
            let of_the_view = |window: &Window| {
                let mut all = window.galleys();
                all.retain(|(at, text)| at.min.x > 420.0 && text.text().starts_with(first));
                all
            };
            let before = of_the_view(&window);
            assert!(!before.is_empty());
            // What is out of view isn't drawn.
            assert!(window.count_shapes() < 200, "{}", window.count_shapes());
            // To the end, where nothing of it is in view, and back.
            for key in [Key::PageDown, Key::PageUp] {
                window.press_at_once(&[key; 1_000]);
            }
            let after = of_the_view(&window);
            assert_eq!(before.len(), after.len());
            for ((_, before), (_, after)) in before.iter().zip(&after) {
                assert!(std::sync::Arc::ptr_eq(before, after));
            }
        }
    }
}

#[test]
fn it_is_back_when_you_come_from_the_list() {
    let mut window = with(&described(BODY));
    window.click(PICK);
    window.press(Key::Escape);
    let asked = window.asked();
    assert_eq!(asked.len(), 1);
    window.click("Back to #565");
    assert!(window.is_about());
}

fn with_warning(state: PullRequestState) -> PullRequestState {
    let opened = service::open::OpenedPullRequest {
        warnings: vec![OpenWarning::StateSetAside("/data/damaged".into())],
        ..service::open::OpenedPullRequest::clone(&state.opened)
    };
    PullRequestState {
        opened: std::sync::Arc::new(opened),
        ..state
    }
}
