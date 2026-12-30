//! How a call gets to the Function that is explained.

use super::*;

const TOOLS: &str = "src/shell/tools.ts";
const PAGES: &str = "src/shell/page-tools.ts";

fn run_tool() -> FunctionDraft {
    at(TOOLS, "runTool")
}

fn publish_page() -> FunctionDraft {
    at(PAGES, "publishPage")
}

fn asking() -> FunctionDraft {
    at("src/shell/asking.ts", "asking")
}

/// The three on the way to `publishing` in #710 of Polyphony, shortened by hand.
fn of_710() -> Known {
    Known::new(&[
        (
            &run_tool(),
            "async function runTool(ctx, call) {
               switch (call.tool) {
                 case TOOL_PUBLISH_PAGE:
                   return owned(await publishPage(ctx, args.slug, args.version));
               }
             }",
        ),
        (
            &publish_page(),
            "export async function publishPage(ctx, slug, version) {
               return asking(ctx, slug, [version], (gate) => publishing(ctx, gate, slug));
             }",
        ),
        (
            &asking(),
            "export async function asking(ctx, slug, args, flow) {
               if (ctx.asker === undefined) return cannotWord(\"not_on_the_list\");
               return flow(async (question) => ask(ctx, question));
             }",
        ),
    ])
}

/// Hands in a route to the Function of this name, in the File of `publishPage`.
fn to<F: Functions>(
    name: &str,
    route: Vec<FunctionDraft>,
    functions: &F,
) -> Result<FunctionExplanation, F::Error> {
    let (function, inside) = (id(PAGES, name), compare(Sides::Head(routed())));
    let of = only_head(&function, &inside);
    FunctionExplanation::new(of_route(route), "Claude", &of, functions)
}

#[test]
fn the_way_to_publishing_of_710_is_taken_and_without_publish_page_refused() {
    let known = of_710();
    let route = vec![run_tool(), publish_page(), asking()];
    let taken = to("publishing", route, &known).unwrap();
    let expected = [
        id(TOOLS, "runTool"),
        id(PAGES, "publishPage"),
        id("src/shell/asking.ts", "asking"),
    ];
    assert_eq!(taken.route(), expected);
    assert_eq!(*known.read.borrow(), ["runTool", "publishPage", "asking"]);

    let known = of_710();
    let refused = to("publishing", vec![run_tool(), asking()], &known);
    assert_eq!(refused, Err(wrong_place(2, RouteError::NotNamed)));
    assert_eq!(*known.read.borrow(), ["runTool"]);
}

#[test]
fn the_explained_function_is_named_by_one_before_it_and_has_the_last_place() {
    let known = of_710();
    assert!(to("publishing", vec![publish_page()], &known).is_ok());
    let whole = vec![run_tool(), publish_page(), asking()];
    for (name, route, place) in [
        ("publishing", vec![run_tool()], 2),
        ("publishing", vec![asking()], 2),
        ("ready", whole, 4),
    ] {
        let refused = to(name, route, &known);
        assert_eq!(refused, Err(wrong_place(place, RouteError::NotNamed)));
    }
    // The first needs none before it, and the second does.
    let refused = to("publishing", vec![asking(), publish_page()], &known);
    assert_eq!(refused, Err(wrong_place(2, RouteError::NotNamed)));
}

#[test]
fn each_can_be_a_function_is_another_is_there_and_is_in_it_once() {
    let known = of_710();
    for (wrong, why) in [
        (at("/a.ts", "asking"), RouteError::NotAFunction),
        (at(PAGES, "publishing"), RouteError::IsExplained),
        (run_tool(), RouteError::Twice),
        (at(PAGES, "gone"), RouteError::NoSuchFunction),
    ] {
        for before in [vec![run_tool()], vec![run_tool(), publish_page()]] {
            let place = before.len() + 1;
            let mut route = before;
            // The one behind it is wrong too.
            route.extend([wrong.clone(), at("", "")]);
            let refused = to("publishing", route, &known);
            assert_eq!(refused, Err(wrong_place(place, why)));
        }
        if why != RouteError::Twice {
            let refused = to("publishing", vec![wrong, publish_page()], &known);
            assert_eq!(refused, Err(wrong_place(1, why)));
        }
    }
    // One of the same name in another File is another Function.
    let other = at(TOOLS, "publishing");
    let known = Known::new(&[(&other, "publishing()")]);
    assert!(to("publishing", vec![other], &known).is_ok());
    let (one, two) = (at(TOOLS, "handler"), at(PAGES, "handler"));
    let known = Known::new(&[(&one, "handler()"), (&two, "publishing()")]);
    assert!(to("publishing", vec![one, two], &known).is_ok());
}

/// It has its own name in its text, so another one with the same last part passes (D-201).
#[test]
fn a_function_with_the_same_last_part_passes_behind_one() {
    let (page, book) = (at(TOOLS, "Page.save"), at(TOOLS, "Book.save"));
    let known = Known::new(&[(&page, "save() {}"), (&book, "save() { publishing() }")]);
    assert!(to("publishing", vec![page, book], &known).is_ok());
}

#[test]
fn it_has_8_functions_at_most() {
    let names = (1..=9).map(|number| at(TOOLS, &format!("f{number}")));
    let names: Vec<_> = names.collect();
    let text = "f1 f2 f3 f4 f5 f6 f7 f8 f9 publishing";
    let known: Vec<_> = names.iter().map(|name| (name, text)).collect();
    let known = Known::new(&known);
    let taken = to("publishing", names[..8].to_vec(), &known).unwrap();
    assert_eq!(taken.route().len(), 8);
    let over = ExplanationError::RouteTooLong { functions: 9 };
    assert_eq!(to("publishing", names, &known), Err(over));
}

#[derive(Debug, PartialEq)]
enum Why {
    Refused(ExplanationError),
    NoDisk,
}

impl From<ExplanationError> for Why {
    fn from(error: ExplanationError) -> Self {
        Self::Refused(error)
    }
}

/// Has every Function but `gone`, and can read none.
struct Broken;

impl Functions for Broken {
    type Error = Why;

    fn has(&self, function: &FunctionId) -> bool {
        function.name.as_str() != "gone"
    }

    fn text(&self, _: &FunctionId) -> Result<String, Why> {
        Err(Why::NoDisk)
    }
}

#[test]
fn a_text_that_cannot_be_read_is_the_error_of_whoever_reads_it() {
    assert_eq!(to("f", vec![run_tool()], &Broken), Err(Why::NoDisk));
    let gone = Why::Refused(wrong_place(1, RouteError::NoSuchFunction));
    assert_eq!(to("f", vec![at(TOOLS, "gone")], &Broken), Err(gone));
}

#[test]
fn a_stored_one_fits_while_each_of_them_is_there() {
    let route = vec![run_tool(), publish_page(), asking()];
    let taken = to("publishing", route.clone(), &of_710()).unwrap();
    let (function, inside) = (id(PAGES, "publishing"), compare(Sides::Head(routed())));
    let of = only_head(&function, &inside);
    let known = of_710();
    assert!(taken.fits(&of, |one| known.has(one)));
    assert!(known.read.borrow().is_empty());
    for gone in route {
        let mut known = of_710();
        known.texts.remove(&id(&gone.path, &gone.name)).unwrap();
        assert!(!taken.fits(&of, |one| known.has(one)), "{gone:?}");
    }
    // Of a Function that only the base has too.
    let inside = compare(Sides::Base(routed()));
    let of = Explained {
        function: Sides::Base(&function),
        inside: &inside,
    };
    let draft = of_route(vec![run_tool(), publish_page(), asking()]);
    let taken = FunctionExplanation::new(draft, "Claude", &of, &known).unwrap();
    assert!(taken.fits(&of, |one| known.has(one)));
    assert!(!taken.fits(&of, |_| false));
}

/// Whether a Function of this name counts as called in this text.
fn is_named(name: &str, text: &str) -> bool {
    let entry = at("src/entry.ts", "entry");
    let known = Known::new(&[(&entry, text)]);
    let taken = to(name, vec![entry], &known);
    if let Err(why) = &taken {
        assert_eq!(*why, wrong_place(2, RouteError::NotNamed));
    }
    taken.is_ok()
}

#[test]
fn a_name_is_looked_for_as_a_whole_word() {
    for text in [
        "save",
        "save()",
        "a.save(b)",
        "this.save",
        "store::save(x)",
        "map(save)",
        "[save]",
        "a.#save",
        "r#save()",
        "\"save\"",
        "// save",
        "…save…",
        "saved save",
        "save\n",
        "resave.save",
        "-save-",
    ] {
        assert!(is_named("save", text), "{text}");
    }
    let others = "sav|saved|resave|save_all|_save|$save|save$|save2|2save|Save|SAVE|saveé|ésave|\
         sa ve|保save|resave saved save_|";
    for text in others.split('|') {
        assert!(!is_named("save", text), "{text}");
    }
}

#[test]
fn of_a_name_the_last_part_is_looked_for() {
    for (name, text, is_there) in [
        // Rust, by D-77.
        ("store::Page::save", "page.save()", true),
        ("store::Page::save", "store::Page", false),
        ("From<a::B> for T::from", "B::from(t)", true),
        ("save#2", "save()", true),
        ("save#12", "save()", true),
        ("save#2", "2", false),
        ("save::inner#2", "inner()", true),
        ("save::inner#2", "save()", false),
        ("r#type", "r#type()", true),
        ("r#type", "a.type", true),
        ("Page::r#move#3", "page.r#move()", true),
        ("r#type", "retype", false),
        // TypeScript, by D-83.
        ("app.get", "app.get()", true),
        ("app.get", "app.post()", false),
        ("Page.#secret", "this.#secret()", true),
        ("Page.#secret", "this.secret()", false),
        ("Page.#secret", "this.#secrets()", false),
        ("jobs.my key", "jobs[\"my key\"]()", true),
        ("jobs.my key", "jobs[\"my keys\"]()", false),
        ("jobs.[Symbol.iterator]", "jobs[Symbol.iterator]()", true),
        // A sign at an end is no part of a word, so a letter can be next to it.
        ("jobs.[key]", "jobs[key]()", true),
        ("jobs.[key]", "this[key]()", true),
        ("jobs.[key]", "jobs[key]in", true),
        ("jobs.[key]", "jobs[keys]()", false),
        ("jobs.[key]", "jobs.key()", false),
        ("jobs.[\"x\"]", "jobs[\"x\"]()", true),
        ("jobs.[f(x)]", "jobs[f(x)]()", true),
        ("jobs.-a", "b-a", true),
        ("jobs.-a", "b-ab", false),
        ("jobs.a-", "a-b", true),
        ("jobs.a-", "ba-b", false),
        ("jobs.a::b.save", "jobs[\"a::b\"].save()", true),
        ("jobs.a.b::save", "save()", true),
        ("$", "$(\"a\")", true),
        ("$", "$a", false),
        ("_", "_(\"a\")", true),
        ("lager.öffne", "lager.öffne()", true),
        ("lager.öffne", "ffne()", false),
        ("保存", "保存()", true),
        ("保存", "保存する", false),
        // Overlapping, where only the second is a word.
        ("a a", "xa a a", true),
        ("a a", "xa a", false),
        // Nothing that could be a word, and what only looks like a number.
        ("jobs. ", "a b", false),
        ("jobs.", "jobs.", false),
        ("jobs.-", "a - b", false),
        ("jobs.#2", "a.#2", true),
        ("jobs.a#", "a", false),
        ("jobs.a#b", "a", false),
    ] {
        assert_eq!(is_named(name, text), is_there, "{name} in {text}");
    }
}

/// A name of 1,000 bytes that nearly stands at each second place, in 200 KB for each of a route
/// of 8.
#[test]
fn a_long_text_made_for_it_is_gone_through_in_time() {
    let name = format!("{}b", "a ".repeat(499));
    let text = format!("{} f1 f2 f3 f4 f5 f6 f7 f8", "a ".repeat(100_000));
    let route = (1..=8).map(|number| at(TOOLS, &format!("f{number}")));
    let route: Vec<_> = route.collect();
    let known: Vec<_> = route.iter().map(|one| (one, text.as_str())).collect();
    let refused = to(&name, route.clone(), &Known::new(&known));
    assert_eq!(refused, Err(wrong_place(9, RouteError::NotNamed)));
}

proptest! {
    /// Against a slower rule: a name of letters stands there if it is one of the words that are
    /// left when all else is a gap.
    #[test]
    fn for_any_text_a_name_of_letters_is_one_of_its_words(
        name in "[ab_$é]{1,3}",
        text in "[ab_$é .#(\n]{0,12}",
    ) {
        let is_gap = |letter: char| " .#(\n".contains(letter);
        let is_word = text.split(is_gap).any(|word| word == name);
        prop_assert_eq!(is_named(&name, &text), is_word);
    }
}
