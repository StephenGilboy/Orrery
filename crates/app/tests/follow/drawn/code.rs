//! The code beside the map.

use std::sync::Arc;

use app::follow::code::{Code, Shown};
use core_rules::model::{
    CommitId, Function, FunctionId, FunctionLines, LineRange, PullRequestId, QualifiedName,
    RepoPath,
};
use egui::{Color32, Shape};
use service::api::queries::FunctionSource;

use super::*;

const PANE: Vec2 = vec2(500.0, 400.0);
const TITLE: f32 = 46.0;

fn lines(first: usize, last: usize) -> LineRange {
    LineRange::new(first as u32, last as u32).unwrap()
}

/// A Function that starts at line 100 of its File, with these lines changed.
fn source(text: &str, side: Side, changed: &[(usize, usize)]) -> Arc<FunctionSource> {
    let commit = |c: &str| CommitId::new(&c.repeat(40)).unwrap();
    let last = 99 + text.lines().count();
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
            lines: FunctionLines::new(None, None, Some(lines(100, last))).unwrap(),
            is_test: false,
        },
        text: text.to_owned(),
        changed: changed.iter().map(|(a, b)| lines(*a, *b)).collect(),
    })
}

struct Beside {
    code: Code,
    source: Option<Arc<FunctionSource>>,
    lit: Option<LineRange>,
    names: Vec<String>,
}

struct Pane {
    harness: Harness<'static, Beside>,
}

impl Pane {
    fn new(source: Option<Arc<FunctionSource>>, size: Vec2) -> Self {
        let beside = Beside {
            code: Code::default(),
            source,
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
        let shown = beside.source.as_ref();
        let shown = shown.map_or(Shown::None("The code can't be read."), Shown::Code);
        let names = beside.names.iter().map(String::as_str).collect();
        beside.code.show(&mut place, shown, beside.lit, &names);
    }

    fn lights(&mut self, lit: LineRange, names: &[&str]) {
        let beside = self.harness.state_mut();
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

    /// The places filled with this colour.
    fn filled(&self, color: Color32) -> Vec<Rect> {
        let shapes = self.harness.output().shapes.iter();
        let places = shapes.filter_map(|clipped| match &clipped.shape {
            Shape::Rect(rect) if rect.fill == color => Some(rect.rect),
            _ => None,
        });
        places.collect()
    }

    fn told(&self) -> Vec<String> {
        let nodes = self.harness.root().children_recursive();
        let nodes = nodes.filter(|node| node.accesskit_node().role() == Role::Label);
        let told = nodes.map(|node| node.value().or_else(|| node.accesskit_node().label()));
        told.map(Option::unwrap).collect()
    }
}

const SHORT: &str = "async function f(slug) {\n  const next = g(slug);\n  return next;\n}\n";

#[test]
fn each_line_has_its_number_and_the_changed_ones_their_sign() {
    for (side, behind, sign) in [
        (Side::Base, look::REMOVED, "-"),
        (Side::Head, look::ADDED, "+"),
    ] {
        let pane = Pane::new(Some(source(SHORT, side, &[(101, 101), (103, 103)])), PANE);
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

/// The names are boxes behind the letters, in the lit lines alone.
#[test]
fn the_lines_of_a_stop_are_lit_and_the_names_in_them_more() {
    let name = Color32::from_rgb(0xFF, 0xCC, 0x33);
    let mut pane = Pane::new(Some(source(SHORT, Side::Head, &[(101, 101)])), PANE);
    pane.lights(lines(101, 102), &["next", "slug"]);
    let lit = pane.filled(look::LIT);
    let tops: Vec<_> = lit.iter().map(|at| at.min.y).collect();
    assert_eq!(tops, [TITLE + 18.0, TITLE + 36.0]);
    assert!(pane.filled(look::ADDED).is_empty());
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
    let names = pane.filled(name);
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
    assert!(pane.filled(name).is_empty() && pane.filled(look::LIT).is_empty());
}

/// What is lit is always in view, its first line first, and nothing moves if it was in view.
#[test]
fn the_code_moves_only_to_show_the_lines_of_a_stop() {
    let long = |at: usize| "word ".repeat(if at.is_multiple_of(3) { 30 } else { 2 });
    let text: String = (0..60).map(|at| format!("x{at} {}\n", long(at))).collect();
    let mut pane = Pane::new(Some(source(&text, Side::Head, &[])), PANE);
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
    }
    assert!((20..60).contains(&moves), "{moves}");
}

#[test]
fn at_another_width_the_line_at_the_top_stays() {
    let text: String = (0..80)
        .map(|at| format!("{at} {}\n", "word ".repeat(20)))
        .collect();
    let mut pane = Pane::new(Some(source(&text, Side::Head, &[])), PANE);
    pane.lights(lines(150, 150), &[]);
    let top = pane.numbers()[0];
    for width in [300.0, 900.0, 220.0, 500.0] {
        pane.harness.set_size(vec2(width, PANE.y));
        pane.harness.run();
        let now = pane.numbers()[0];
        assert!(now.0.abs_diff(top.0) <= 1, "{width}: {now:?} {top:?}");
        let texts = pane.texts();
        assert!(texts.iter().all(|(_, at)| at.max.x <= width), "{width}");
    }
}

#[test]
fn keys_scroll_it_while_it_has_the_focus() {
    let text = "a line\n".repeat(200);
    let mut pane = Pane::new(Some(source(&text, Side::Head, &[])), PANE);
    let first = |pane: &Pane| pane.numbers()[0].0;
    let press = |pane: &mut Pane, key: Key| {
        pane.harness.key_press(key);
        pane.harness.run();
    };
    press(&mut pane, Key::ArrowDown);
    assert_eq!(first(&pane), 100);
    let code = pane
        .harness
        .get_by_role_and_label(Role::Group, "Code of publishing");
    code.click();
    pane.harness.run();
    for (key, expected) in [
        (Key::ArrowDown, 103),
        (Key::ArrowDown, 106),
        (Key::ArrowUp, 103),
        (Key::PageDown, 120),
        (Key::PageUp, 103),
    ] {
        press(&mut pane, key);
        assert!(first(&pane).abs_diff(expected) <= 1, "{}", first(&pane));
    }
}

#[test]
fn without_code_it_says_why_and_any_text_can_be_code() {
    let pane = Pane::new(None, PANE);
    assert_eq!(pane.told(), ["The code can't be read."]);
    let windows = source("a\r\n\tb\r\n", Side::Head, &[]);
    let pane = Pane::new(Some(windows), PANE);
    assert_eq!(pane.told()[1..], ["100  a", "101      b"]);
    let mixed = source("a\r\nb\u{202E}\n", Side::Head, &[]);
    let pane = Pane::new(Some(mixed), PANE);
    assert_eq!(pane.told()[1..], ["100  a[U+000D]", "101  b[U+202E]"]);
    for text in ["\n", "no newline", "字字\u{301}\n"] {
        let pane = Pane::new(Some(source(text, Side::Head, &[])), vec2(60.0, 50.0));
        assert!(!pane.told().is_empty());
    }
}
