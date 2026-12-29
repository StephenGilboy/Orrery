//! What the buttons of the notes say and where they lead: before you have been at a note, at one,
//! at the last and at the only one (D-182, D-202).

use core_rules::walk::AnnotationDraft;
use egui::vec2;

use super::notes::{explained, explanation, note, two_functions};
use super::place::Line;
use super::start::{on_the_tests, two_steps};
use super::*;

/// So many notes, all of them in view from the top.
fn so_many(notes: u32) -> Vec<AnnotationDraft> {
    (0..notes)
        .map(|at| note(21 + at, 21 + at, "Here."))
        .collect()
}

/// In a window that shows seven.
fn opened(making: &Making, notes: &[AnnotationDraft]) -> Window {
    let mut window = window_of(making.state(), [1440.0, 1_600.0]);
    window.serve_diff(making);
    window.explain_at(notes, making);
    window
}

fn first(of: usize) -> String {
    if of == 1 {
        "Start here, to note 1".to_owned()
    } else {
        format!("Start at 1 of {of}, to note 1")
    }
}

fn go_on(number: usize) -> String {
    format!("Go on from here, to note {number}")
}

/// What is written on the buttons of the notes, for whoever sees them.
fn written(window: &Window) -> Vec<String> {
    let is_it = |text: &String| {
        let starts = ["Start", "Go on", "Next", "Back"];
        text != "Next change" && starts.iter().any(|start| text.starts_with(start))
    };
    let x = window.diff_pane().rect().min.x;
    let drawn = window.drawn().into_iter();
    let its = drawn.filter(|(text, place)| place.min.x > x && is_it(text));
    its.map(|(text, _)| text).collect()
}

impl Window {
    /// The places of the buttons of the notes with this name, from the top down.
    fn buttons_named(&self, name: &str) -> Vec<Rect> {
        let pane = self.diff_pane();
        let nodes = pane.children_recursive();
        let its = nodes.filter(|node| node.accesskit_node().label().as_deref() == Some(name));
        let mut its: Vec<_> = its.map(|node| node.rect()).collect();
        its.sort_by(|one, other| one.min.y.total_cmp(&other.min.y));
        its
    }

    fn focus_on(&mut self, name: &str) {
        {
            let nodes = self.diff_pane().children_recursive();
            let is_it = |node: &Node<'_>| node.accesskit_node().label().as_deref() == Some(name);
            nodes.into_iter().find(is_it).unwrap().focus();
        }
        self.harness.run();
    }

    /// Whether it does something, as a reader hears it.
    fn is_dim_in_the_diff(&self, name: &str) -> bool {
        let pane = self.diff_pane();
        let mut nodes = pane.children_recursive();
        let is_it = |node: &Node<'_>| node.accesskit_node().label().as_deref() == Some(name);
        nodes.find(is_it).unwrap().accesskit_node().is_disabled()
    }

    /// The one that it has behind its name.
    fn colour_of(&mut self, name: &str) -> [u8; 4] {
        let its = self.its_button(name);
        // Where no letter and no edge is.
        let [x, y] = [its.min.x + 5.0, its.center().y].map(|at| at.round() as u32);
        self.picture().get_pixel(x, y).0
    }
}

mod before_you_have_been_at_one {
    use super::*;

    #[test]
    fn each_leads_to_the_first_and_says_so() {
        let making = two_functions();
        for (all, shown) in [
            (1, "Start here"),
            (2, "Start at 1 of 2"),
            (7, "Start at 1 of 7"),
        ] {
            let notes = so_many(all as u32);
            let mut window = opened(&making, &notes);
            assert_eq!(window.its_buttons(), vec![first(all); all]);
            assert_eq!(written(&window), vec![shown; all]);
            assert_eq!(window.at(), None);
            assert_eq!(window.lit(), Vec::<Line>::new());
            let button = window.buttons_named(&first(all)).pop().unwrap();
            window.click_at(button.center());
            assert_eq!(window.at(), Some(1), "from the last of {all}");
            assert_eq!(window.lit(), [21]);
        }
    }

    #[test]
    fn it_leads_there_with_return_and_space_too() {
        let making = two_functions();
        for key in [Key::Enter, Key::Space] {
            let mut window = opened(&making, &so_many(7));
            window.focus_on(&first(7));
            window.press(key);
            assert_eq!(window.at(), Some(1));
            assert_eq!(window.focused().as_deref(), Some("Next, to note 2"));
        }
    }

    /// The number is that of the notes that are there.
    #[test]
    fn another_explanation_has_its_own_number() {
        let making = two_functions();
        let mut window = opened(&making, &so_many(7));
        window.explain_at(&so_many(2), &making);
        assert_eq!(window.its_buttons(), vec![first(2); 2]);
        window.explain_at(&so_many(1), &making);
        assert_eq!(window.its_buttons(), [first(1)]);
    }

    #[test]
    fn it_stands_inside_the_frame_in_a_narrow_pane_too() {
        let making = two_functions();
        let mut window = explained(&making, &so_many(7));
        for width in [120.0, 280.0, 330.0, 440.0] {
            window.resize(900.0, width);
            let its = window.notes().remove(0);
            let frame = its.rows.shrink2(vec2(5.0, 4.0));
            let button = window.buttons_named(&first(7)).remove(0);
            assert!(frame.contains_rect(button), "{width}: {button} in {frame}");
        }
    }
}

mod once_you_have_been_at_one {
    use super::*;

    #[test]
    fn the_others_go_on_from_there() {
        let making = two_functions();
        let mut window = opened(&making, &so_many(3));
        window.go_through(3);
        let next = "Next, to note 2".to_owned();
        let all = ["Back".to_owned(), next, go_on(2), go_on(3)];
        assert_eq!(window.its_buttons(), all);
        assert!(window.is_dim_in_the_diff("Back"));
        assert!(!window.is_dim_in_the_diff("Next, to note 2"));
        // You are at none, and still you have been.
        window.explain_at(&[note(30, 30, "One."), note(31, 31, "Two.")], &making);
        assert_eq!(window.at(), None);
        assert_eq!(window.its_buttons(), [1, 2].map(go_on));
    }

    /// Also while its notes are gone, and in the other Step it is the first time.
    #[test]
    fn it_stays_so_for_this_step_alone() {
        let making = two_steps();
        let other = [on_the_tests(20), on_the_tests(21)];
        let mut window = start::opened(&making, &so_many(2), &other);
        window.go_through(2);
        window.explain_at(&[], &making);
        window.explain_at(&so_many(3), &making);
        for _ in 0..2 {
            let its = window.its_buttons();
            assert!(!its.is_empty() && its.iter().all(|name| name.starts_with("Go on")));
            window.go(Key::ArrowRight, &making);
            assert_eq!(window.its_buttons(), vec![first(2); 2]);
            window.go(Key::ArrowLeft, &making);
        }
        window.go(Key::ArrowRight, &making);
        window.go_through(2);
        window.go(Key::ArrowLeft, &making);
        window.go(Key::ArrowRight, &making);
        assert_eq!(window.its_buttons()[..2], ["Back", "Next, to note 2"]);
    }

    /// There is nothing to go on to from the only one.
    #[test]
    fn a_single_one_that_you_are_not_at_says_start_here() {
        let making = two_functions();
        let mut window = opened(&making, &so_many(2));
        window.go_through(2);
        window.explain_at(&[note(30, 30, "One.")], &making);
        assert_eq!(window.at(), None);
        assert_eq!(window.its_buttons(), [first(1)]);
        window.click(&first(1));
        assert_eq!((window.at(), window.lit()), (Some(1), vec![30]));
    }
}

mod at_the_last {
    use super::*;

    #[test]
    fn back_to_1_leads_to_the_first_and_is_not_orange() {
        let making = two_functions();
        let mut window = opened(&making, &so_many(2));
        window.go_through(2);
        let orange = window.colour_of("Next, to note 2");
        window.press(Key::Enter);
        assert_eq!(window.at(), Some(2));
        let last = "Back to 1, to note 1";
        assert_eq!(window.focused().as_deref(), Some(last));
        window.press_at_once(Key::PageUp, 9);
        assert_eq!(
            window.its_buttons(),
            [go_on(1).as_str(), "Back, to note 1", last]
        );
        assert_eq!(written(&window), ["Go on from here", "Back", "Back to 1"]);
        assert!(!window.is_dim_in_the_diff("Back, to note 1") && !window.is_dim_in_the_diff(last));
        let plain = window.colour_of("Back, to note 1");
        assert_ne!(orange, plain);
        assert_eq!(window.colour_of(last), plain);
        window.click(last);
        assert_eq!((window.at(), window.lit()), (Some(1), vec![21]));
        assert_eq!(window.focused().as_deref(), Some("Next, to note 2"));
    }

    /// `Next` has its place, so whoever is on it stays there when there is one more or one fewer.
    #[test]
    fn it_takes_the_place_of_next_and_gives_it_back() {
        let making = two_functions();
        let mut window = opened(&making, &so_many(3));
        window.go_through(3);
        window.click("Next, to note 2");
        window.explain_at(&so_many(2), &making);
        assert_eq!(window.focused().as_deref(), Some("Back to 1, to note 1"));
        window.explain_at(&so_many(3), &making);
        assert_eq!(window.focused().as_deref(), Some("Next, to note 3"));
    }
}

mod at_the_only_one {
    use super::*;

    #[test]
    fn it_has_back_alone_which_does_nothing_and_keeps_the_focus() {
        let making = two_functions();
        let mut window = opened(&making, &[note(33, 33, "One.")]);
        window.go_through(1);
        assert_eq!(window.its_buttons(), ["Back"]);
        assert!(window.is_dim_in_the_diff("Back"));
        assert_eq!(written(&window), ["Back"]);
        assert_eq!(window.focused().as_deref(), Some("Back"));
        let place = window.first();
        let at = window.its_button("Back").center();
        window.harness.hover_at(at);
        window.harness.drag_at(at);
        window.harness.step();
        window.up_at(at);
        window.press(Key::Enter);
        assert_eq!((window.first(), window.at()), (place, Some(1)));
    }

    /// `run` fails if a frame asks for the next one over and over.
    #[test]
    fn nothing_is_drawn_again_and_again() {
        let making = two_functions();
        let mut window = opened(&making, &[note(33, 33, "One.")]);
        window.go_through(1);
        assert_eq!(window.focused().as_deref(), Some("Back"));
        window.harness.step();
        let viewports = &window.harness.output().viewport_output;
        assert!(viewports.values().all(|its| !its.repaint_delay.is_zero()));
    }

    /// It was on `Next`, which isn't there any more.
    #[test]
    fn it_gets_the_focus_when_the_others_go() {
        let making = two_functions();
        for name in ["Next, to note 2", "Back"] {
            let mut window = opened(&making, &so_many(2));
            window.go_through(2);
            window.focus_on(name);
            window.explain_at(&so_many(1), &making);
            assert_eq!(window.at(), Some(1));
            assert_eq!(window.focused().as_deref(), Some("Back"), "{name}");
            // And its line goes, so that you are at none.
            window.explain_at(&[note(30, 30, "One.")], &making);
            assert_eq!(window.focused(), Some(first(1)), "{name}");
        }
    }

    #[test]
    fn with_more_notes_there_is_next() {
        let making = two_functions();
        let mut window = opened(&making, &so_many(1));
        window.go_through(1);
        window.someone_else_does(explanation(&so_many(1)));
        window.explain_at(&so_many(2), &making);
        assert_eq!(window.at(), Some(1));
        let all = ["Back".to_owned(), "Next, to note 2".to_owned(), go_on(2)];
        assert_eq!(window.its_buttons(), all);
        assert_eq!(window.focused().as_deref(), Some("Back"));
    }
}
