//! From the map to the diff: a Block that is selected brings its lines, and its row has a bar.

use app::look;
use egui::{Rect, pos2};

use super::*;

/// The height of a row.
const ROW: f32 = 18.0;
/// What the words of a row end with in the tree.
pub(super) const SELECTED: &str = ", selected on the map";
/// The Files of [`eight`]. Before the lines of the first one are its path and seven names.
const A: &str = "src/a.rs";
const B: &str = "src/b.rs";

fn file(at: &str) -> BlockId {
    BlockId::file(&path(at))
}

/// The number of the removed line that is the first of this Function of [`eight`]. Each of them
/// takes four lines of the base.
pub(super) fn first_line(function: usize) -> i64 {
    -(4 * function as i64 + 2)
}

impl Window {
    /// Selects this on the map, as the window tells the panes.
    fn select(&mut self, block: &BlockId) {
        let shown = self.harness.state_mut();
        shown.panes.select(block);
        shown.selected = Some(block.clone());
        self.harness.run();
    }

    /// The name at the top of the rows, whether that of a path or of a change.
    pub(super) fn at_the_top(&self) -> String {
        let top = self.below_the_bar();
        let mut nodes = self.diff_pane().children_recursive();
        let is_at_top = |node: &Node<'_>| (node.rect().min.y - top).abs() < 1.0;
        let is_row = |node: &Node<'_>| {
            let role = node.accesskit_node().role();
            matches!(role, Role::Label | Role::Button)
        };
        let found = nodes.find(|node| is_row(node) && is_at_top(node));
        let found = found.unwrap_or_else(|| panic!("{:?}", self.diff()));
        let label = found.accesskit_node().label();
        without_lines(&label.or_else(|| found.value()).unwrap())
    }

    /// Every name in the diff that ends as that of the selected Block.
    fn marked(&self) -> Vec<String> {
        let nodes = self.diff_pane().children_recursive();
        let names = nodes.filter_map(|node| node.accesskit_node().label().or(node.value()));
        let names = names.filter(|name| name.ends_with(SELECTED));
        let mut names: Vec<_> = names.map(|name| without_lines(&name)).collect();
        names.dedup();
        names
    }

    /// From where to where the bar goes at the left of the rows, as drawn on top of all else.
    fn bars(&mut self) -> Vec<[f32; 2]> {
        self.harness.remove_cursor();
        self.harness.run();
        let picture = self.picture();
        let left = (WINDOW[0] - self.harness.state().diff_width) as u32;
        let is = |x: u32, y: u32| picture.get_pixel(left + x, y).0 == look::DONE.to_array();
        let mut bars: Vec<[f32; 2]> = Vec::new();
        for y in 0..picture.height() {
            let across = [0, 1, 2, 3].map(|x| is(x, y));
            if across == [true, true, true, false] {
                let y = y as f32;
                match bars.last_mut() {
                    Some([_, end]) if *end == y => *end = y + 1.0,
                    _ => bars.push([y, y + 1.0]),
                }
            } else {
                assert_eq!(across, [false; 4], "{y}");
            }
        }
        bars
    }

    /// Turns the wheel over the diff.
    fn wheel(&mut self, by: f32) {
        let at = self.diff_pane().rect().center();
        self.harness.hover_at(at);
        self.harness.run();
        self.harness.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -by),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: Modifiers::NONE,
        });
        self.harness.run_steps(30);
    }
}

mod its_lines {
    use super::*;

    #[test]
    fn a_function_brings_its_first_line_to_the_top_and_a_file_its_path() {
        let making = eight();
        let mut window = window_with(&making);
        window.asks();
        let ids = ids(&making);
        let ticks = window.are_open();
        for (at, id) in ids.iter().enumerate().take(7).rev() {
            window.select(id);
            assert_eq!(window.first(), (first_line(at), 0.0));
        }
        window.select(&file(B));
        assert_eq!(window.at_the_top(), format!("file {B}{SELECTED}"));
        window.select(&file(A));
        assert_eq!(window.at_the_top(), format!("file {A}{SELECTED}"));
        // Nothing is read anew, folded or opened.
        assert_eq!(window.asks(), []);
        assert_eq!(window.asked(), []);
        assert_eq!(window.are_open(), ticks);
    }

    #[test]
    fn near_the_end_it_comes_as_near_to_the_top_as_the_pane_scrolls() {
        let making = Making::of(vec![functions(A, "one", 12)]);
        let mut window = window_with(&making);
        let ids = ids(&making);
        window.select(&ids[11]);
        let last = window.first();
        assert!(last.0.abs() < first_line(11).abs(), "{last:?}");
        window.press(Key::PageDown);
        assert_eq!(window.first(), last, "it is the end");
        // All of this one fits in the pane.
        let making = Making::of(vec![functions(A, "one", 2)]);
        let mut window = window_with(&making);
        window.select(&super::ids(&making)[1]);
        assert_eq!(window.at_the_top(), format!("file {A}"));
    }

    #[test]
    fn a_folded_one_brings_its_own_row_and_stays_folded() {
        let making = eight();
        let mut window = window_with(&making);
        let ids = ids(&making);
        let (name, _) = window.arrows().swap_remove(2);
        window.switch(&name);
        window.serve_diff(&making);
        window.select(&ids[6]);
        window.asks();
        window.select(&ids[2]);
        assert_eq!(window.at_the_top(), format!("{name}{SELECTED}"));
        assert_eq!(window.asks(), []);
        assert!(!window.are_open()[2]);
    }

    #[test]
    fn one_whose_lines_are_missing_brings_its_own_row() {
        let making = eight();
        let mut window = window(making.state());
        let mut diff = making.diff(1);
        diff.files[0].lines = FileLines::TooMuch;
        window.read(diff);
        window.select(&ids(&making)[4]);
        let name = &window.arrows()[4].0;
        assert_eq!(&window.at_the_top(), name);
        assert!(name.starts_with("function one_4, "), "{name}");
    }

    #[test]
    fn a_block_of_another_step_or_a_package_leaves_the_diff_where_it_is() {
        let making = eight();
        let mut with_tests = making.clone();
        with_tests.files.push(functions("tests/c.rs", "two", 3));
        let state = with_tests.state();
        assert_eq!(state.walkthrough.steps().len(), 2);
        let mut window = window(state);
        window.read(with_tests.diff(1));
        window.select(&ids(&making)[3]);
        let of_a_test = with_tests.diff(2).files[0].changes[0].id.clone();
        for other in [file("tests/c.rs"), of_a_test, file("src/none.rs")] {
            window.select(&other);
            assert_eq!(window.first(), (first_line(3), 0.0), "{other}");
            assert_eq!(window.marked(), Vec::<String>::new());
            assert_eq!(window.bars(), Vec::<[f32; 2]>::new());
        }
    }

    #[test]
    fn it_is_remembered_until_you_scroll_and_the_same_again_brings_it_back() {
        let making = eight();
        let mut window = window_with(&making);
        let id = &ids(&making)[5];
        window.select(id);
        for _ in 0..2 {
            window.whole_box().click_accesskit();
            window.harness.run();
            window.serve_diff(&making);
            assert_eq!(window.first(), (first_line(5), 0.0));
        }
        window.focus_diff();
        window.press(Key::PageDown);
        assert_ne!(window.first(), (first_line(5), 0.0));
        window.select(id);
        assert_eq!(window.first(), (first_line(5), 0.0));
        window.wheel(-60.0);
        assert_ne!(window.first(), (first_line(5), 0.0));
        window.select(id);
        assert_eq!(window.first(), (first_line(5), 0.0));
    }
}

mod its_row {
    use super::*;

    /// The place of the row of a change or a path.
    fn row(window: &Window, name: &str) -> [f32; 2] {
        let mut nodes = window.diff_pane().children_recursive();
        let node = nodes.find(|node| {
            let label = node.accesskit_node().label().or(node.value());
            label.is_some_and(|label| without_lines(&label) == name)
        });
        let at: Rect = node.unwrap().rect();
        [at.min.y, at.max.y]
    }

    #[test]
    fn a_change_or_a_path_has_the_bar_and_the_words_and_nothing_else_has() {
        let making = pull_request_565();
        let mut window = window_with(&making);
        assert_eq!(window.marked(), Vec::<String>::new());
        assert_eq!(window.bars(), Vec::<[f32; 2]>::new());
        let ids = ids(&making);
        for (id, name) in [
            (&ids[0], CALL),
            (&ids[1], ROUTED),
            (&file(CALLS), CALLS_TOLD),
        ] {
            window.select(id);
            // Its first line is at the top, and its row above that.
            window.focus_diff();
            window.press(Key::PageUp);
            let name = format!("{name}{SELECTED}");
            assert_eq!(window.marked(), std::slice::from_ref(&name));
            let at = row(&window, &name);
            let is_path = id == &file(CALLS);
            assert_eq!(at[1] - at[0], if is_path { ROW } else { 2.0 * ROW });
            assert_eq!(window.bars(), [at]);
        }
    }

    /// The lines outside any function have the id of their File.
    #[test]
    fn a_file_has_it_at_its_path_and_not_at_its_lines_outside_any_function() {
        let making = eight();
        let mut window = window_with(&making);
        assert_eq!(ids(&making)[7], file(B));
        window.select(&file(B));
        assert_eq!(window.marked(), [format!("file {B}{SELECTED}")]);
        assert_eq!(window.bars().len(), 1);
    }

    #[test]
    fn the_only_change_of_a_step_has_it_too() {
        let making = Making::of(vec![functions(A, "one", 1)]);
        let mut window = window_with(&making);
        window.select(&ids(&making)[0]);
        let name = format!("function one_0, its code changed, +1 −1{SELECTED}");
        assert_eq!(window.marked(), std::slice::from_ref(&name));
        // The bar is beside what happened to it too.
        let at = row(&window, &name);
        assert_eq!(at[1] - at[0], 2.0 * ROW);
        assert_eq!(window.bars(), [at]);
    }

    #[test]
    fn an_arrow_out_of_view_has_the_words() {
        let making = eight();
        let mut window = window_with(&making);
        window.select(&ids(&making)[6]);
        assert!(window.arrows()[6].0.ends_with(SELECTED));
        assert_eq!(window.bars(), Vec::<[f32; 2]>::new());
        assert_eq!(window.first(), (first_line(6), 0.0));
    }

    #[test]
    fn it_is_as_high_as_a_long_path_or_a_long_name() {
        let at = format!("src/{}a.rs", "a_folder/".repeat(18));
        let making = Making::of(vec![
            functions(&at, &"name".repeat(40), 2),
            functions(B, "two", 9),
        ]);
        let mut window = window_with(&making);
        for id in [file(&at), ids(&making)[1].clone()] {
            window.select(&id);
            window.focus_diff();
            window.press_at_once(Key::PageUp, 5);
            let bars = window.bars();
            assert_eq!(bars.len(), 1, "{id}: {:?}", window.diff());
            let height = bars[0][1] - bars[0][0];
            assert!(height >= 3.0 * ROW && height % ROW == 0.0, "{height}");
        }
    }

    /// The bar of the pane is over the rows, and so nothing of theirs is over it.
    #[test]
    fn a_row_that_is_partly_scrolled_away_has_only_what_is_in_view() {
        let making = eight();
        let mut window = window_with(&making);
        window.select(&file(A));
        window.wheel(5.0);
        let top = window.below_the_bar();
        assert_eq!(window.bars(), [[top, top + ROW - 5.0]]);
    }

    #[test]
    fn the_line_around_what_has_the_focus_leaves_all_of_it() {
        let making = eight();
        let mut window = window_with(&making);
        window.select(&ids(&making)[1]);
        window.focus_diff();
        window.press(Key::PageUp);
        let at = row(&window, &window.arrows()[1].0.clone());
        assert!(window.ring().is_some());
        assert_eq!(window.bars(), [at]);
        let name = window.arrows()[1].0.clone();
        window.arrow(&name).focus();
        window.harness.run();
        let ring = window.ring().unwrap();
        assert!(ring.contains(pos2(ring.center().x, (at[0] + at[1]) / 2.0)));
        assert_eq!(window.bars(), [at]);
    }
}

mod while_the_diff_is_read {
    use super::*;

    #[test]
    fn the_last_one_of_the_step_counts() {
        let mut making = eight();
        making.files.push(functions("tests/c.rs", "two", 3));
        let mut window = window(making.state());
        let ids = ids(&making);
        window.select(&ids[2]);
        window.select(&ids[5]);
        // Neither a Package, which no Step has, nor a Block of Step 2.
        window.select(&file("src/none.rs"));
        window.select(&file("tests/c.rs"));
        window.serve_diff(&making);
        assert_eq!(window.first(), (first_line(5), 0.0));
        // The lines of the choice before are still there while another one is read.
        window.whole_box().click_accesskit();
        window.harness.run();
        window.select(&ids[1]);
        window.select(&ids[3]);
        assert_eq!(window.first(), (first_line(5), 0.0), "it waits");
        window.serve_diff(&making);
        assert_eq!(window.first(), (first_line(3), 0.0));
    }

    /// A window in which other lines are being read, and this Function was selected since then.
    fn selected(making: &Making, function: usize) -> Window {
        let mut window = window_with(making);
        window.focus_diff();
        window.whole_box().click_accesskit();
        window.harness.run();
        window.select(&ids(making)[function]);
        window
    }

    #[test]
    fn a_scroll_that_moves_the_lines_calls_it_off() {
        let making = eight();
        for by_wheel in [false, true] {
            let mut window = selected(&making, 5);
            if by_wheel {
                window.wheel(ROW);
            } else {
                window.diff_pane().focus();
                window.harness.run();
                window.press(Key::ArrowDown);
            }
            window.serve_diff(&making);
            // One row down is the first change, and three rows its first line.
            let expected = if by_wheel {
                window.arrows()[0].0.clone()
            } else {
                " fn one_0() {".to_owned()
            };
            assert_eq!(window.at_the_top(), expected);
        }
        // At the start Up moves nothing.
        let mut window = selected(&making, 5);
        window.diff_pane().focus();
        window.harness.run();
        window.press(Key::ArrowUp);
        window.serve_diff(&making);
        assert_eq!(window.first(), (first_line(5), 0.0));
    }

    /// The mouse takes hold of the bar at the right and pulls it down.
    #[test]
    fn a_drag_of_the_scroll_bar_calls_it_off() {
        let making = eight();
        let mut window = selected(&making, 5);
        let right = WINDOW[0] - 4.0;
        let top = window.below_the_bar() + 20.0;
        let button = |at, pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        window.harness.hover_at(pos2(right, top));
        window.harness.run();
        window.harness.event(button(pos2(right, top), true));
        window.harness.run();
        window.harness.hover_at(pos2(right, top + 30.0));
        window.harness.run();
        window.harness.event(button(pos2(right, top + 30.0), false));
        window.harness.run();
        assert!(!window.tells(&format!("file {A}")), "it is scrolled");
        window.serve_diff(&making);
        assert_ne!(window.first(), (first_line(5), 0.0));
    }

    #[test]
    fn an_arrow_or_unfold_all_calls_it_off_too() {
        let making = eight();
        let mut window = selected(&making, 5);
        let (name, _) = window.arrows().swap_remove(0);
        window.switch(&name);
        window.serve_diff(&making);
        assert_eq!(window.at_the_top(), format!("file {A}"));
        window.whole_box().click_accesskit();
        window.harness.run();
        window.select(&ids(&making)[5]);
        window.click("Unfold all");
        window.serve_diff(&making);
        assert_eq!(window.at_the_top(), format!("file {A}"));
    }

    #[test]
    fn next_change_goes_to_its_own_place() {
        let making = eight();
        let mut window = selected(&making, 5);
        window.click("Previous change");
        window.serve_diff(&making);
        assert_eq!(window.first(), (11, 0.0));
        // And the other way round.
        window.click("Unfold all");
        window.serve_diff(&making);
        window.click("Previous change");
        window.select(&file(A));
        window.serve_diff(&making);
        assert_eq!(window.at_the_top(), format!("file {A}{SELECTED}"));
    }

    #[test]
    fn space_on_the_map_whole_file_and_tab_do_not_call_it_off() {
        let making = eight();
        let ids = ids(&making);
        let mut window = selected(&making, 5);
        window.harness.state_mut().panes.switch(&ids[5]);
        window.harness.run();
        window.serve_diff(&making);
        assert_eq!(window.at_the_top(), window.arrows()[5].0);
        window.harness.state_mut().panes.switch(&ids[5]);
        window.select(&ids[4]);
        window.whole_box().click_accesskit();
        window.harness.run();
        window.serve_diff(&making);
        assert_eq!(window.first(), (first_line(4), 0.0));

        // In a pane so low that Tab brings another arrow into view.
        let mut window = selected(&making, 6);
        window.harness.set_size([WINDOW[0], 260.0].into());
        window.harness.run();
        for _ in 0..20 {
            window.press(Key::Tab);
            if window.focused().unwrap().starts_with("function one_6") {
                break;
            }
        }
        assert!(window.focused().unwrap().starts_with("function one_6"));
        assert!(!window.tells(&format!("file {A}")), "it is scrolled");
        window.serve_diff(&making);
        assert_eq!(window.first(), (first_line(6), 0.0));
    }

    #[test]
    fn a_change_that_is_folded_when_its_lines_come_leads_to_its_own_row() {
        let making = Making::of(vec![functions(A, "one", 40), functions(B, "two", 9)]);
        let mut window = window_with(&making);
        window.whole(&making);
        for _ in 0..3 {
            window.click("Next change");
        }
        let third = ids(&making).swap_remove(2);
        window.harness.state_mut().panes.switch(&third);
        window.harness.run();
        window.serve_diff(&making);
        assert!(window.are_open().iter().all(|is| !is));
        assert_eq!(window.at_the_top(), window.arrows()[2].0);
    }

    #[test]
    fn a_failed_read_keeps_it_for_try_again() {
        let making = eight();
        let mut window = selected(&making, 5);
        let wanted = window.harness.state().asked.last.clone().unwrap();
        window.fail(&wanted);
        window.select(&ids(&making)[4]);
        window.click("Try again");
        window.serve_diff(&making);
        assert_eq!(window.first(), (first_line(4), 0.0));
    }
}

/// The window selects what `Next change` goes to on the map, which is no press there.
mod to_the_map {
    use super::*;

    impl Window {
        /// Goes on with this button, and selects the Block that it leads to. Gives that.
        fn go_on(&mut self, name: &str) -> Vec<BlockId> {
            self.button(name).focus();
            self.harness.run();
            self.press(Key::Enter);
            let shown = self.harness.state_mut();
            let went_to = std::mem::take(&mut shown.to_select);
            shown.selected = went_to.last().cloned();
            self.harness.run();
            assert_eq!(self.focused().as_deref(), Some(name));
            went_to
        }
    }

    #[test]
    fn next_change_and_previous_change_give_the_block_that_they_go_to() {
        let making = eight();
        let mut window = window_with(&making);
        let ids = ids(&making);
        assert_eq!(ids[7], file(B), "lines outside any function are the File's");
        for id in &ids {
            assert_eq!(window.go_on("Next change"), std::slice::from_ref(id));
        }
        for id in ids[..7].iter().rev() {
            assert_eq!(window.go_on("Previous change"), std::slice::from_ref(id));
        }
        // Nothing else that is pressed in the diff selects anything.
        let (name, _) = window.arrows().swap_remove(3);
        window.switch(&name);
        window.press_whole();
        window.click("Unfold all");
        window.serve_diff(&making);
        window.focus_diff();
        window.press(Key::PageDown);
        assert_eq!(window.harness.state().to_select, []);
    }

    #[test]
    fn its_first_line_is_at_the_top_and_stays_there_when_its_block_is_selected() {
        let making = eight();
        for is_read_first in [false, true] {
            let mut window = window_with(&making);
            window.select(&file(B));
            window.click("Previous change");
            if is_read_first {
                window.serve_diff(&making);
            }
            window.harness.state_mut().selected = Some(file(B));
            window.harness.run();
            if !is_read_first {
                window.serve_diff(&making);
            }
            assert_eq!(window.first(), (11, 0.0));
            // The bar is at its path, above that.
            window.focus_diff();
            window.press(Key::PageUp);
            assert_eq!(window.marked(), [format!("file {B}{SELECTED}")]);
        }
    }

    #[test]
    fn where_they_go_depends_on_what_is_shown_and_not_on_what_is_selected() {
        let making = eight();
        let ids = ids(&making);
        let mut window = window_with(&making);
        window.select(&ids[4]);
        assert_eq!(window.go_on("Next change"), [ids[0].clone()]);
        window.select(&ids[4]);
        assert_eq!(window.go_on("Next change"), [ids[1].clone()]);
    }
}
