//! The code beside the map.

use std::sync::Arc;

use app::follow::code::{At, Code, Shown};
use core_rules::model::{
    CommitId, Function, FunctionId, FunctionLines, LineRange, PullRequestId, QualifiedName,
    RepoPath,
};
use egui::{Color32, Shape, Stroke, pos2};
use service::api::queries::FunctionSource;

use super::*;

const PANE: Vec2 = vec2(500.0, 400.0);
const TITLE: f32 = 46.0;
const ROW: f32 = 18.0;

fn lines(first: usize, last: usize) -> LineRange {
    LineRange::new(first as u32, last as u32).unwrap()
}

/// A Function that starts at line 100 of its File, with these lines changed.
fn source(text: &str, side: Side, changed: &[(usize, usize)]) -> Arc<FunctionSource> {
    source_from(100, text, side, changed)
}

fn source_from(
    first: usize,
    text: &str,
    side: Side,
    changed: &[(usize, usize)],
) -> Arc<FunctionSource> {
    let commit = |c: &str| CommitId::new(&c.repeat(40)).unwrap();
    let last = first - 1 + text.lines().count().max(1);
    Arc::new(FunctionSource {
        pull_request: PullRequestId {
            base: commit("a"),
            head: commit("b"),
        },
        side,
        function: Function {
            id: FunctionId {
                path: RepoPath::new("src/shell/page-tools.ts").unwrap(),
                name: QualifiedName::new("publishing").unwrap(),
            },
            lines: FunctionLines::new(None, None, Some(lines(first, last))).unwrap(),
            is_test: false,
        },
        text: text.to_owned(),
        changed: changed.iter().map(|(a, b)| lines(*a, *b)).collect(),
    })
}

/// What the pane is given in each frame.
struct Beside {
    code: Code,
    shown: Given,
    step: Option<InnerPath>,
    lit: Option<LineRange>,
    names: Vec<String>,
}

enum Given {
    Code(Arc<FunctionSource>),
    NotIn(Side),
    Unreadable,
}

struct Pane {
    harness: Harness<'static, Beside>,
}

impl Pane {
    fn new(source: Arc<FunctionSource>, size: Vec2) -> Self {
        Self::of(Given::Code(source), size)
    }

    fn of(shown: Given, size: Vec2) -> Self {
        let beside = Beside {
            code: Code::default(),
            shown,
            step: None,
            lit: None,
            names: vec![],
        };
        let mut harness = Harness::builder()
            .with_size(size)
            .with_context_setup(|context| context.set_fonts(look::fonts()))
            .allow_missing_glyphs()
            .build_ui_state(Self::show, beside);
        harness.run();
        Self { harness }
    }

    fn show(ui: &mut egui::Ui, beside: &mut Beside) {
        let all = ui.ctx().content_rect();
        let mut place = ui.new_child(UiBuilder::new().max_rect(all).id_salt("place"));
        let shown = match &beside.shown {
            Given::Code(source) => Shown::Code(source),
            Given::NotIn(side) => Shown::NotIn(*side),
            Given::Unreadable => Shown::Unreadable,
        };
        let names = beside.names.iter().map(String::as_str).collect();
        let at = beside.step.as_ref().zip(beside.lit);
        let at = at.map(|(step, lines)| At {
            step,
            lines,
            names: &names,
        });
        beside.code.show(&mut place, shown, at);
    }

    /// Goes to another step, which has these lines.
    fn lights(&mut self, lit: LineRange, names: &[&str]) {
        let beside = self.harness.state_mut();
        let last = beside.step.as_ref();
        let last = last.map_or(0, |step| step.numbers()[0].get());
        beside.step = path(&[last + 1]);
        beside.lit = Some(lit);
        beside.names = names.iter().map(|it| (*it).to_owned()).collect();
        self.harness.run();
    }

    /// The number of each line whose number is in view, with the top of its row.
    fn numbers(&self) -> Vec<(usize, f32)> {
        let texts = self.texts().into_iter();
        let numbers =
            texts.filter_map(|(text, at)| Some((text.parse().ok()?, at.center().y - 9.0)));
        numbers.filter(|(_, top)| *top >= TITLE - 0.5).collect()
    }

    fn texts(&self) -> Vec<(String, Rect)> {
        let shapes = self.harness.output().shapes.iter();
        let texts = shapes.filter_map(|clipped| match &clipped.shape {
            Shape::Text(text) => {
                let at = text.galley.rect.translate(text.pos.to_vec2());
                Some((text.galley.text().to_owned(), at))
            }
            _ => None,
        });
        texts.collect()
    }

    fn color_of(&self, words: &str) -> Color32 {
        let mut shapes = self.harness.output().shapes.iter();
        let its = shapes.find_map(|clipped| match &clipped.shape {
            Shape::Text(text) if text.galley.text() == words => Some(text),
            _ => None,
        });
        its.unwrap().galley.job.sections[0].format.color
    }

    /// The places filled with this colour.
    fn filled(&self, color: Color32) -> Vec<Rect> {
        let shapes = self.harness.output().shapes.iter();
        let places = shapes.filter_map(|clipped| match &clipped.shape {
            Shape::Rect(rect) if rect.fill == color => Some(rect.rect),
            _ => None,
        });
        places.collect()
    }

    /// The rows of the code as drawn, without their numbers and signs.
    fn drawn_code(&self) -> Vec<String> {
        let mut rows: Vec<(f32, String)> = vec![];
        for (text, at) in self.texts() {
            let is_beside = text.parse::<u32>().is_ok() || ["+", "-", " "].contains(&&*text);
            if at.center().y < TITLE || is_beside {
                continue;
            }
            match rows.last_mut() {
                Some((y, row)) if (*y - at.center().y).abs() < 6.0 => row.push_str(&text),
                _ => rows.push((at.center().y, text)),
            }
        }
        rows.into_iter().map(|(_, row)| row).collect()
    }

    fn shows(&mut self, source: Arc<FunctionSource>) {
        self.harness.state_mut().shown = Given::Code(source);
        self.harness.run();
    }

    fn presses(&mut self, key: Key) {
        self.harness.key_press(key);
        self.harness.run();
    }

    fn has_a_ring(&self) -> bool {
        self.harness.output().shapes.iter().any(|clipped| {
            matches!(&clipped.shape, Shape::Rect(rect)
                if rect.stroke == Stroke::new(2.0, look::TEXT) && rect.rect.width() > PANE.x - 10.0)
        })
    }

    fn focused(&self) -> Option<String> {
        let mut nodes = self.harness.root().children_recursive();
        let focused = nodes.find(|node| node.is_focused())?;
        focused.accesskit_node().label()
    }

    fn told(&self) -> Vec<String> {
        let nodes = self.harness.root().children_recursive();
        let nodes = nodes.filter(|node| node.accesskit_node().role() == Role::Label);
        let told = nodes.map(|node| node.value().or_else(|| node.accesskit_node().label()));
        told.map(Option::unwrap).collect()
    }
}

/// Behind a name that counts.
const NAME: Color32 = Color32::from_rgb(0xFF, 0xCC, 0x33);

const SHORT: &str = "async function f(slug) {\n  const next = g(slug);\n  return next;\n}\n";

#[test]
fn each_line_has_its_number_and_the_changed_ones_their_sign() {
    for (side, behind, sign) in [
        (Side::Base, look::REMOVED, "-"),
        (Side::Head, look::ADDED, "+"),
    ] {
        let pane = Pane::new(source(SHORT, side, &[(101, 101), (103, 103)]), PANE);
        let tops: Vec<_> = (0..4)
            .map(|at| (100 + at, TITLE + at as f32 * 18.0))
            .collect();
        let numbers = pane.numbers();
        assert_eq!(numbers.len(), 4);
        for ((number, top), (at, expected)) in numbers.iter().zip(&tops) {
            assert_eq!(number, at);
            assert!((top - expected).abs() < 1.0, "{top} {expected}");
        }
        let changed: Vec<_> = pane.filled(behind).iter().map(|at| at.min.y).collect();
        assert_eq!(changed, [TITLE + 18.0, TITLE + 54.0]);
        assert!(pane.filled(look::LIT).is_empty());
        // A number is whole, and beside its sign.
        let texts = pane.texts();
        let left = |words: &str| texts.iter().find(|(its, _)| its == words).unwrap().1;
        assert!(left("101").min.x >= 7.0 && left("101").max.x < left(sign).min.x);
        let of_text = if side == Side::Base {
            look::REMOVED_TEXT
        } else {
            look::ADDED_TEXT
        };
        assert_eq!(pane.color_of("}"), of_text);
        assert_eq!(pane.color_of("  return next;"), look::TEXT);
        let told = [
            "publishing, src/shell/page-tools.ts".to_owned(),
            "100  async function f(slug) {".to_owned(),
            format!("101{sign}   const next = g(slug);"),
            "102    return next;".to_owned(),
            format!("103{sign} }}"),
        ];
        assert_eq!(pane.told(), told);
        let texts = pane.texts();
        let signs = texts.iter().filter(|(text, _)| text == sign).count();
        assert_eq!(signs, 2);
        for text in ["publishing", "src/shell/page-tools.ts", "  return next;"] {
            assert!(texts.iter().any(|(its, _)| its == text), "{text}");
        }
    }
}

/// Also if the last number has more digits than the first.
#[test]
fn the_numbers_have_room_beside_the_bar() {
    let pane = Pane::new(source_from(98, SHORT, Side::Head, &[]), PANE);
    let numbers = pane
        .texts()
        .into_iter()
        .filter(|(text, _)| text.parse::<u32>().is_ok());
    let lefts: Vec<_> = numbers.map(|(_, at)| at.min.x.round()).collect();
    assert_eq!(lefts.len(), 4);
    assert!(lefts.iter().all(|left| *left >= 8.0), "{lefts:?}");
}

/// The names are boxes behind the letters, in the lit lines alone.
#[test]
fn the_lines_of_a_stop_are_lit_and_the_names_in_them_more() {
    let mut pane = Pane::new(source(SHORT, Side::Head, &[(101, 101)]), PANE);
    pane.lights(lines(101, 102), &["next", "slug"]);
    let lit = pane.filled(look::LIT);
    let tops: Vec<_> = lit.iter().map(|at| at.min.y).collect();
    assert_eq!(tops, [TITLE + 18.0, TITLE + 36.0]);
    assert!(pane.filled(look::ADDED).is_empty());
    // A dark bar at the left of both, and the sign keeps its colour.
    let bars = pane.filled(look::TEXT);
    let bars: Vec<_> = bars.iter().map(|at| (at.min, at.size())).collect();
    let bar = |top| (pos2(0.0, TITLE + top), vec2(3.0, 18.0));
    assert_eq!(bars, [bar(18.0), bar(36.0)]);
    assert_eq!(pane.color_of("+"), look::ADDED_TEXT);
    assert_eq!(pane.color_of("  const next = g(slug);"), look::TEXT);
    let texts = pane.texts();
    let line = texts
        .iter()
        .find(|(text, _)| text.contains("const next"))
        .unwrap();
    let cell = line.1.width() / 23.0;
    let of = |from: usize, count: usize| {
        let left = line.1.min.x + from as f32 * cell;
        (left - 1.0, left + count as f32 * cell + 1.0)
    };
    let names = pane.filled(NAME);
    let expected = [of(8, 4), of(17, 4), of(9, 4)];
    assert_eq!(names.len(), 3);
    for (at, (left, right)) in names.iter().zip(expected) {
        assert!(
            (at.min.x - left).abs() < 1.0 && (at.max.x - right).abs() < 1.0,
            "{at}"
        );
    }
    pane.harness.state_mut().lit = None;
    pane.harness.run();
    assert!(pane.filled(NAME).is_empty() && pane.filled(look::LIT).is_empty());
}

/// What is lit is always in view, its first line first, and nothing moves if it was in view.
#[test]
fn the_code_moves_only_to_show_the_lines_of_a_stop() {
    let long = |at: usize| "word ".repeat(if at.is_multiple_of(3) { 30 } else { 2 });
    let text: String = (0..60).map(|at| format!("x{at} {}\n", long(at))).collect();
    let mut pane = Pane::new(source(&text, Side::Head, &[]), PANE);
    let mut moves = 0;
    for step in 0..60_usize {
        let first = 100 + step * 37 % 60;
        let last = (first + step % 13).min(159);
        let before = pane.numbers();
        pane.lights(lines(first, last), &[]);
        let after = pane.numbers();
        let lit = pane.filled(look::LIT);
        let [top, .., end] = [lit[0].min.y, lit[lit.len() - 1].max.y];
        let was = |line: usize| before.iter().find(|(its, _)| *its == line);
        assert!(after.iter().any(|(line, _)| *line == first), "{first}");
        assert!(top >= TITLE - 0.1);
        let was_whole = was(first).is_some_and(|(_, at)| at + end - top <= PANE.y + 0.1);
        assert!(!was_whole || before == after, "{first} to {last}");
        assert!(end <= PANE.y + 0.1 || (top - TITLE).abs() < 0.1);
        moves += usize::from(before != after);
        // Down it goes no further than it has to.
        let is_down = before[0].0 < after[0].0 && end - top < PANE.y - TITLE;
        assert!(!is_down || (end - PANE.y).abs() < 0.1, "{first} to {last}");
    }
    assert!((20..60).contains(&moves), "{moves}");
}

#[test]
fn at_another_width_the_line_at_the_top_stays() {
    let text: String = (0..80)
        .map(|at| format!("{at} {}\n", "word ".repeat(20)))
        .collect();
    let mut pane = Pane::new(source(&text, Side::Head, &[]), PANE);
    pane.lights(lines(150, 150), &[]);
    // A reader hears the line that has only a part of a row in view too.
    let first = |pane: &Pane| pane.told()[1].split(' ').next().unwrap().to_owned();
    for height in [PANE.y, PANE.y + ROW] {
        pane.harness.set_size(vec2(PANE.x, height));
        pane.lights(lines(100, 100), &[]);
        pane.lights(lines(150, 150), &[]);
        let told = first(&pane);
        pane.harness.set_size(vec2(400.0, height));
        pane.harness.run();
        assert_eq!(first(&pane), told, "{height}");
    }
    pane.harness.set_size(PANE);
    pane.lights(lines(100, 100), &[]);
    pane.lights(lines(150, 150), &[]);
    let top = pane.numbers()[0];
    for width in [300.0, 900.0, 220.0, 500.0] {
        pane.harness.set_size(vec2(width, PANE.y));
        pane.harness.run();
        let now = pane.numbers()[0];
        assert!(now.0.abs_diff(top.0) <= 1, "{width}: {now:?} {top:?}");
        let texts = pane.texts();
        assert!(texts.iter().all(|(_, at)| at.max.x <= width), "{width}");
        // Nor does a step lead away from there if its lines are in view.
        pane.harness.set_size(vec2(600.0, PANE.y));
        pane.lights(lines(now.0 + 1, now.0 + 1), &[]);
        let after = pane.numbers()[0].0;
        assert!(after.abs_diff(now.0) <= 1, "{width}: {after} {now:?}");
    }
}

#[test]
fn keys_scroll_it_while_it_has_the_focus() {
    let text = "a line\n".repeat(200);
    let mut pane = Pane::new(source(&text, Side::Head, &[]), PANE);
    let first = |pane: &Pane| pane.numbers()[0].0;
    pane.presses(Key::ArrowDown);
    assert_eq!(first(&pane), 100);
    assert!(!pane.has_a_ring());
    pane.presses(Key::Tab);
    assert_eq!(pane.focused().as_deref(), Some("Code of publishing"));
    assert!(pane.has_a_ring());
    for (key, expected) in [
        (Key::ArrowDown, 103),
        (Key::ArrowDown, 106),
        (Key::ArrowUp, 103),
        (Key::PageDown, 120),
        (Key::PageUp, 103),
    ] {
        pane.presses(key);
        assert!(first(&pane).abs_diff(expected) <= 1, "{}", first(&pane));
    }
    // A click gives it the focus too.
    let mut pane = Pane::new(source(&text, Side::Head, &[]), PANE);
    pane.harness.hover_at(pos2(200.0, 200.0));
    pane.harness.drag_at(pos2(200.0, 200.0));
    pane.harness.drop_at(pos2(200.0, 200.0));
    pane.harness.run();
    assert!(pane.has_a_ring());
    pane.presses(Key::ArrowDown);
    assert!(first(&pane) > 100);
}

#[test]
fn without_code_it_says_why_and_can_still_be_reached() {
    for (given, why) in [
        (
            Given::NotIn(Side::Base),
            "This function isn't in the version before.",
        ),
        (
            Given::NotIn(Side::Head),
            "This function isn't in the version after.",
        ),
        (
            Given::Unreadable,
            "The code of this function can't be read.",
        ),
    ] {
        let mut pane = Pane::of(given, PANE);
        assert_eq!(pane.told(), [why]);
        assert!(pane.texts().iter().any(|(text, _)| text == why));
        pane.presses(Key::Tab);
        assert_eq!(pane.focused().as_deref(), Some("Code"));
    }
}

/// D-95: marks and blanks that aren't seen are named, and a carriage return is left out only if
/// each line that ends has one.
#[test]
fn any_text_can_be_code() {
    let none = "No newline at the end of the file";
    for (text, told, drawn) in [
        (
            "a\r\n\tb\r\n",
            vec!["100  a", "101      b"],
            vec!["a", "    b"],
        ),
        (
            "a\r\nb\n",
            vec!["100  a[U+000D]", "101  b"],
            vec!["a[U+000D]", "b"],
        ),
        ("a\rb\n", vec!["100  a[U+000D]b"], vec!["a[U+000D]b"]),
        (
            "a\u{202E}b\u{7}\n",
            vec!["100  a[U+202E]b[U+0007]"],
            vec!["a[U+202E]b[U+0007]"],
        ),
        ("", vec![], vec![]),
        ("a\nb", vec!["100  a", "101  b", none], vec!["a", "b", none]),
        (
            "a\r\nb",
            vec!["100  a", "101  b", none],
            vec!["a", "b", none],
        ),
        (
            "a\r\nb\r",
            vec!["100  a", "101  b[U+000D]", none],
            vec!["a", "b[U+000D]", none],
        ),
        ("a\r", vec!["100  a[U+000D]", none], vec!["a[U+000D]", none]),
    ] {
        let pane = Pane::new(source(text, Side::Head, &[]), PANE);
        assert_eq!(pane.told()[1..], told, "{text:?}");
        assert_eq!(pane.drawn_code(), drawn, "{text:?}");
    }
    for text in ["\n", "", "字字\u{301}\n"] {
        for size in [PANE, vec2(8.0, 50.0), vec2(60.0, 50.0)] {
            let mut pane = Pane::new(source(text, Side::Head, &[]), size);
            pane.lights(lines(100, 100), &["字"]);
            assert!(!pane.told().is_empty());
        }
    }
}

#[test]
fn the_name_and_the_path_can_be_any_text_too() {
    let its = |name: &str, path: &str| {
        let mut source = Arc::unwrap_or_clone(source(SHORT, Side::Head, &[]));
        source.function.id = FunctionId {
            path: RepoPath::new(path).unwrap(),
            name: QualifiedName::new(name).unwrap(),
        };
        Pane::new(Arc::new(source), PANE)
    };
    let mut pane = its("a\u{202E}b", "src/\u{7}x.ts");
    assert_eq!(pane.told()[0], "a[U+202E]b, src/[U+0007]x.ts");
    let texts = pane.texts();
    for text in ["a[U+202E]b", "src/[U+0007]x.ts"] {
        assert!(texts.iter().any(|(its, _)| its == text), "{texts:?}");
    }
    pane.presses(Key::Tab);
    assert_eq!(pane.focused().as_deref(), Some("Code of a[U+202E]b"));
    // What is too long loses its start.
    let long = format!("src/{}/end.ts", "long".repeat(60));
    let texts = its(&"name".repeat(60), &long).texts();
    let is_cut = |text: &str| text.starts_with('…');
    let cut: Vec<_> = texts.iter().filter(|(text, _)| is_cut(text)).collect();
    assert_eq!(cut.len(), 2);
    assert!(cut[0].0.ends_with("name") && cut[1].0.ends_with("/end.ts"));
    assert!(cut.iter().all(|(_, at)| at.max.x <= PANE.x));
}

/// An answer that doesn't fit marks what is in the text and nothing else.
#[test]
fn lines_outside_the_text_are_not_marked() {
    for (from, to, expected) in [
        (1, 99, 0..0),
        (90, 101, 0..2),
        (102, 900, 2..4),
        (104, 900, 0..0),
        (1, 900, 0..4),
    ] {
        let mut pane = Pane::new(source(SHORT, Side::Head, &[(from, to)]), PANE);
        let tops: Vec<_> = expected.map(|at| TITLE + at as f32 * 18.0).collect();
        let marked = |pane: &Pane, color| -> Vec<f32> {
            pane.filled(color).iter().map(|at| at.min.y).collect()
        };
        assert_eq!(marked(&pane, look::ADDED), tops, "{from} to {to}");
        pane.lights(lines(from, to), &["slug"]);
        assert_eq!(marked(&pane, look::LIT), tops, "{from} to {to}");
    }
}

/// What was lit before leaves nothing behind.
#[test]
fn the_same_step_can_have_other_names() {
    let mut pane = Pane::new(source(SHORT, Side::Head, &[]), PANE);
    pane.lights(lines(101, 101), &["next"]);
    let first = pane.filled(NAME);
    pane.harness.state_mut().names = vec!["slug".to_owned()];
    pane.harness.run();
    let second = pane.filled(NAME);
    assert_eq!((first.len(), second.len()), (1, 1));
    assert!(second[0].min.x > first[0].max.x);
    pane.harness.state_mut().names.clear();
    pane.harness.run();
    assert_eq!(pane.filled(NAME), []);
}

/// The box is behind the letters of the name, whatever stands before it, and on both rows if the
/// name is on two.
#[test]
fn a_name_has_its_box_behind_its_letters() {
    let name = "slug";
    for before in ["", "\t\t", "a\u{202E}", "字字 ", "\u{7}字\t"] {
        let text = format!("{before}{name} = x.slug;\n");
        let mut pane = Pane::new(source(&text, Side::Head, &[]), PANE);
        pane.lights(lines(100, 100), &[name]);
        let boxes = pane.filled(NAME);
        assert_eq!(boxes.len(), 1, "{before:?}");
        // It is in the last piece of the row.
        let texts = pane.texts();
        let (piece, at) = texts.iter().find(|(text, _)| text.contains(name)).unwrap();
        let cell = at.width() / piece.chars().count() as f32;
        let left = at.min.x + piece.find(name).unwrap() as f32 * cell;
        assert!((boxes[0].min.x + 1.0 - left).abs() < 1.0, "{before:?}");
        assert!((boxes[0].width() - 2.0 - 4.0 * cell).abs() < 1.0);
    }
    let long = "n".repeat(100);
    let mut pane = Pane::new(source(&format!("{long}\n"), Side::Head, &[]), PANE);
    pane.lights(lines(100, 100), &[&long]);
    let boxes = pane.filled(NAME);
    assert_eq!(boxes.len(), 2);
    assert!(boxes[1].min.y > boxes[0].min.y);
    assert_eq!(boxes[1].min.x, boxes[0].min.x);
    assert!(pane.texts().iter().all(|(_, at)| at.max.x <= PANE.x - 5.0));
}

/// A changed line that is lit too shows both, and is said once however many rows it has.
#[test]
fn a_reader_hears_which_lines_are_of_the_step() {
    let text = format!("a\n{}\nc\n", "word ".repeat(40));
    let mut pane = Pane::new(source(&text, Side::Head, &[(101, 101)]), PANE);
    pane.lights(lines(101, 101), &[]);
    let told = pane.told();
    assert!(told[2].starts_with("101+ word") && told[2].ends_with(", of this step"));
    let of_it = told.iter().filter(|it| it.ends_with("of this step"));
    assert_eq!(of_it.count(), 1);
    assert!(pane.texts().iter().any(|(text, _)| text == "+"));
    // As much of a line is told as in the diff.
    let long = format!("{}\n", "x".repeat(20_000));
    let told = Pane::new(source(&long, Side::Head, &[]), PANE).told();
    assert_eq!(told[1], format!("100  {}…", "x".repeat(10_000)));
}

/// So `f` and `g` in `g(f(slug))` can be told apart, and you can look around at each.
#[test]
fn it_goes_to_a_step_once_and_to_another_on_the_same_lines_too() {
    let text: String = (0..200).map(|at| format!("line {at}\n")).collect();
    let mut pane = Pane::new(source(&text, Side::Head, &[]), PANE);
    let top = |pane: &Pane| pane.numbers()[0].0;
    let to_the_top = |pane: &mut Pane| {
        for _ in 0..30 {
            pane.presses(Key::PageUp);
        }
        assert_eq!(top(pane), 100);
    };
    let is_there = |pane: &Pane| pane.numbers().iter().any(|(line, _)| *line == 200);
    pane.lights(lines(200, 201), &[]);
    assert!(is_there(&pane));
    pane.presses(Key::Tab);
    to_the_top(&mut pane);
    // Nor does a lower pane bring them.
    pane.harness.set_size(vec2(PANE.x, 200.0));
    pane.harness.run();
    assert_eq!(top(&pane), 100);
    pane.lights(lines(200, 201), &[]);
    assert!(is_there(&pane));
    to_the_top(&mut pane);
    // Another text with the same step.
    pane.shows(source(&text, Side::Base, &[]));
    assert!(is_there(&pane));
    // Without a step nothing moves and nothing is lit.
    let before = top(&pane);
    pane.harness.state_mut().step = None;
    pane.shows(source(&text, Side::Head, &[]));
    assert_eq!(top(&pane), before);
    assert_eq!(pane.filled(look::LIT), []);
}

/// The version that you come back to is laid out for the width of now.
#[test]
fn both_versions_have_their_rows_at_every_width() {
    let text = |word: &str| -> String {
        let line = |at| format!("{word} {at} {}\n", "word ".repeat(12));
        (0..30).map(line).collect()
    };
    let [base, head] = [(Side::Base, "old"), (Side::Head, "new")]
        .map(|(side, word)| source(&text(word), side, &[]));
    let mut pane = Pane::new(Arc::clone(&head), PANE);
    for width in [PANE.x, 300.0, 420.0] {
        pane.harness.set_size(vec2(width, PANE.y));
        for source in [&base, &head] {
            pane.shows(Arc::clone(source));
            let fresh = Pane::new(Arc::clone(source), vec2(width, PANE.y));
            assert_eq!(pane.drawn_code(), fresh.drawn_code(), "{width}");
            assert_eq!(pane.told(), fresh.told());
        }
    }
    // On another screen the letters have other widths.
    for scale in [1.0, 1.13, 1.37, 2.0] {
        let size = vec2(300.0, PANE.y);
        let mut fresh = Pane::new(Arc::clone(&head), size);
        for pane in [&mut pane, &mut fresh] {
            pane.harness.set_size(size);
            pane.harness.set_pixels_per_point(scale);
            pane.shows(Arc::clone(&head));
        }
        fresh.harness.state_mut().code = Code::default();
        fresh.harness.run();
        assert_eq!(pane.drawn_code(), fresh.drawn_code(), "{scale}");
    }
}

/// One line that is a File by itself. Its names are found on the rows in view.
#[test]
fn a_line_that_goes_on_and_on_has_its_names_where_you_are() {
    let text = format!("{}\n", "slug.slug .. x ".repeat(4_000));
    let mut pane = Pane::new(source(&text, Side::Head, &[]), PANE);
    pane.lights(lines(100, 100), &["slug"]);
    pane.presses(Key::Tab);
    let mut seen = BTreeSet::new();
    for _ in 0..30 {
        let count = pane.filled(NAME).len();
        // Every second one is a field. The row at the edge has its boxes and isn't in the text.
        let whole = pane.drawn_code().concat().matches("slug.slug").count();
        assert!(count.abs_diff(whole) <= 6 && count > 40, "{count} {whole}");
        seen.insert(pane.filled(look::LIT)[0].min.y as i32);
        pane.presses(Key::PageDown);
    }
    assert_eq!(seen.len(), 30);
}

/// A part of `publishing` of #710, at a stop of `slug`, whose names are lit.
#[test]
fn it_matches_the_stored_image() {
    let text = "\
/** Publishes this version of the page, if nothing stands in the way. */
export async function publishing(ctx: ToolContext, slug: string): Promise<ToolAnswer> {
  const ready = await readyToPublish(ctx);
  if (\"answer\" in ready) return ready.answer;
  const text = await bytesFor(ctx, slug, version, ready.pages.indexOf(slug));
  if (typeof text !== \"string\") return text.answer;
  const next = await publishPageIndex(ctx, {
    slug,
    version,
  });
  if (!next.ok) return nextRefusedAnswer(next);
  return pagePublishedAnswer(slug, version, next.value);
}
";
    let beside = Beside {
        code: Code::default(),
        shown: Given::Code(source(text, Side::Head, &[(104, 109)])),
        step: path(&[4]),
        lit: Some(lines(106, 109)),
        names: vec!["slug".to_owned(), "text".to_owned()],
    };
    let size = vec2(420.0, 330.0);
    super::stored::assert_matches_stored(beside, Pane::show, size, &[], "code");
}

#[test]
fn a_reader_hears_the_rows_in_view_and_no_others() {
    let text = format!("{}the end", "a line\n".repeat(60));
    // Ten rows, and ten and a half.
    for (rows, expected) in [(180.0, 10), (189.0, 11)] {
        let mut pane = Pane::new(source(&text, Side::Head, &[]), vec2(PANE.x, TITLE + rows));
        assert_eq!(pane.told().len(), 1 + expected);
        pane.presses(Key::Tab);
        for _ in 0..20 {
            pane.presses(Key::PageDown);
        }
        // The last row says that the text just ends.
        let told = pane.told();
        assert_eq!(told[told.len() - 2], "160  the end");
        assert_eq!(told[told.len() - 1], "No newline at the end of the file");
        let last = pane.texts().pop().unwrap().1;
        assert!(last.max.y <= TITLE + rows, "{last}");
    }
}

/// What is there from the first frame on is in view from the first frame on.
#[test]
fn it_goes_by_how_high_it_is_now() {
    let text = "a line\n".repeat(60);
    let its = |last: usize| {
        let mut pane = Pane::new(source(&text, Side::Head, &[]), PANE);
        let beside = pane.harness.state_mut();
        beside.code = Code::default();
        beside.step = path(&[1]);
        beside.lit = Some(lines(last, last));
        pane.harness.step();
        pane
    };
    assert_eq!(its(110).numbers()[0].0, 100);
    let mut pane = its(140);
    assert_eq!(pane.filled(look::LIT)[0].max.y, PANE.y);
    // Lower, and at another step in the same frame.
    pane.harness.set_size(vec2(PANE.x, 200.0));
    pane.lights(lines(139, 139), &[]);
    assert_eq!(pane.filled(look::LIT)[0].max.y, 200.0);
    // Lines that aren't in the text lead nowhere.
    let before = pane.numbers();
    for (first, last) in [(1, 99), (160, 900)] {
        pane.lights(lines(first, last), &[]);
        assert_eq!(pane.numbers(), before);
    }
}

/// Another text on the same side is another one, and so is the same after a while without any.
#[test]
fn a_new_text_is_laid_out_and_gone_through_anew() {
    let long: String = (0..60)
        .map(|at| format!("{at} {}\n", "word ".repeat(at)))
        .collect();
    let mut pane = Pane::new(source(SHORT, Side::Head, &[]), PANE);
    let head = source(&long, Side::Head, &[]);
    pane.shows(Arc::clone(&head));
    let fresh = Pane::new(Arc::clone(&head), PANE);
    assert_eq!(pane.drawn_code(), fresh.drawn_code());
    pane.lights(lines(150, 150), &[]);
    pane.presses(Key::Tab);
    for _ in 0..30 {
        pane.presses(Key::PageUp);
    }
    assert_eq!(pane.filled(look::LIT), []);
    pane.harness.state_mut().shown = Given::NotIn(Side::Base);
    pane.harness.run();
    pane.shows(head);
    assert!(!pane.filled(look::LIT).is_empty());
}

/// Rows end in the middle of words here. Wherever you are, the boxes are those that a pane has
/// which shows the whole line.
#[test]
fn names_across_the_edge_of_the_view_are_found_as_in_the_whole_line() {
    let words = "longlongslug.longlonglong_slug;r#slug,slugr#slug;a.slug,..slug;slugs,$slug;_slug,ete\u{e9};slug#a,#slug;b$c,b_c;x..b_c;xslug,slug.slug;";
    let names = [
        "r#slug",
        "the_name_at_the_end",
        "slug",
        "ete\u{e9}",
        "b$c",
        "b_c",
        "#slug",
        "$slug",
        "_slug",
    ];
    let text = format!("{}the_name_at_the_end\n", words.repeat(12));
    let source = source(&text, Side::Head, &[]);
    let widths = [101.0, 108.0, 122.0, 136.0];
    // With one name alone no other makes the part longer that is looked at.
    let all = widths.map(|width| (width, &names[..]));
    let one = widths.map(|width| (width, &["slug"][..]));
    for (width, names) in all.into_iter().chain(one) {
        let boxes = |height: f32| {
            let mut pane = Pane::new(Arc::clone(&source), vec2(width, height));
            pane.lights(lines(100, 100), names);
            pane.presses(Key::Tab);
            let mut seen = BTreeSet::new();
            for _ in 0..200 {
                let top = pane.filled(look::LIT)[0].min.y;
                let at = |it: &Rect| {
                    let of = [it.min.x, it.min.y - top, it.width()];
                    of.map(|it| it.round() as i32)
                };
                let its: BTreeSet<_> = pane.filled(NAME).iter().map(at).collect();
                seen.insert((((TITLE - top) / 18.0).round() as i32, its));
                pane.presses(Key::ArrowDown);
            }
            seen
        };
        let whole = boxes(9_000.0);
        assert_eq!(whole.len(), 1);
        let whole = &whole.first().unwrap().1;
        assert!(whole.len() > 30);
        let parts = boxes(TITLE + 36.0);
        assert!(parts.len() > 20);
        for (first, part) in parts {
            let is_in = |it: &&[i32; 3]| {
                let row = it[1] / 18;
                (first..first + 2).contains(&row)
            };
            let expected: BTreeSet<_> = whole.iter().filter(is_in).copied().collect();
            assert_eq!(part, expected, "{width}, from row {first}");
        }
    }
}
