//! A new Function that came from another is opened beside that one (SVC-0015, D-183, D-206).

use std::fmt::Write as _;

use service::api::FunctionId;
use service::api::inside::{ComparedWith, Presence};
use service::api::queries::FunctionSource;

use super::Change::{OnlyBase, OnlyHead, Same};
use super::*;

/// `publishPage` before #710 of Polyphony, but for the types.
const BEFORE: &str = r#"async function publishPage(ctx: Ctx, slug: string, version: string): Promise<Answer> {
  const r = await ready(ctx);
  if ("result" in r) return r;
  const text = await bytesFor(ctx, indexOf(r.read), slug, version);
  if (typeof text !== "string") return text;
  const next = publishPageIndex(indexOf(r.read), { slug, version, text }, ctx.config);
  if (!next.ok) return nextRefusedAnswer(next.error);
  if (next.value.status.unchanged) return pagePublishedAnswer(slug, next.value.status);
  const done = await signAndSwap(ctx, r, next.value, () => ctx.store.putPage(version, text));
  if (typeof done !== "number") return done;
  await ctx.store.recordListed(slug, version, ctx.now, done, "page");
  await ctx.store.dropDraftIf(slug, version, "page");
  return pagePublishedAnswer(slug, next.value.status);
}
"#;

/// The same after it: the code went into `publishing`, with a question to the owner in between.
fn after() -> String {
    let asks = "  const stop = await gate(nextPageIndexQuestion(next.value), generationOf(r.read));
  if (stop !== undefined) return stop;
  const done";
    let moved = BEFORE
        .replace("publishPage(ctx: Ctx,", "publishing(ctx: Ctx, gate: Gate,")
        .replace("  const done", asks);
    let stays = "async function publishPage(ctx: Ctx, slug: string, version: string) {
  return asking(ctx, slug, (gate) => publishing(ctx, gate, slug, version));
}
";
    format!("{stays}\n{moved}")
}

/// Lines that stay, so that git sees a File again and a Hunk ends.
fn rest() -> String {
    "// A line that stays.\n".repeat(20)
}

fn from(path: &str, name: &str, hides_a_change: bool) -> Option<Arc<ComparedWith>> {
    let function = Arc::new(FunctionId {
        path: RepoPath::new(path).unwrap(),
        name: QualifiedName::new(name).unwrap(),
    });
    Some(Arc::new(ComparedWith {
        function,
        hides_a_change,
    }))
}

impl World {
    fn compared_with(&self, path: &str, name: &str) -> Option<Arc<ComparedWith>> {
        self.service.inside(&id(path, name)).unwrap().compared_with
    }

    /// The name and the text in each Commit.
    fn code(&self, path: &str, name: &str) -> Sides<(String, String)> {
        let sources = self.service.function_sources(&id(path, name)).unwrap();
        sources.map(|source: FunctionSource| {
            let id = source.function.id;
            (format!("{} {}", id.path, id.name), source.text)
        })
    }
}

/// `old` with this signature and this at the end, which becomes `new` with that signature and that.
/// Eight more calls stay, and `old` goes.
fn moved(old: (&str, &str), new: (&str, &str)) -> (String, String) {
    let body = "    a();\n    b();\n    c();\n    d();\n    e();\n    f();\n    g();\n    h();\n";
    let of = |(signature, end): (&str, &str)| format!("{signature} {{\n{body}{end}}}\n");
    (of(old), of(new))
}

/// The answer for `new` when `a.rs` has these.
fn answer(base: &str, head: &str) -> InsideAnswer {
    let (fixture, ends) = change(&[("a.rs", base)], &[("a.rs", head)]);
    let world = World::at(&fixture, &ends.head);
    world.service.inside(&id("a.rs", "new")).unwrap()
}

#[test]
fn of_publishing_only_what_really_changed_is_new_and_the_base_has_publish_page() {
    let (fixture, ends) = change(&[("a.ts", BEFORE)], &[("a.ts", &after())]);
    let world = World::at(&fixture, &ends.head);
    let expected = [
        one(Same, "ready"),
        one(Same, "\"result\" in r"),
        one(Same, "indexOf"),
        one(Same, "bytesFor"),
        one(Same, "typeof text !== \"string\""),
        one(Same, "indexOf"),
        one(Same, "publishPageIndex"),
        one(Same, "!next.ok"),
        one(Same, "next.value.status.unchanged"),
        one(OnlyHead, "nextPageIndexQuestion"),
        one(OnlyHead, "generationOf"),
        one(OnlyHead, "gate"),
        one(OnlyHead, "stop !== undefined"),
        one(Same, "signAndSwap"),
        one(Same, "typeof done !== \"number\""),
        one(Same, "recordListed"),
        one(Same, "dropDraftIf"),
        one(Same, "pagePublishedAnswer"),
    ];
    assert_eq!(world.steps("a.ts", "publishing"), expected);
    let InsideInPlace { list, placed } = world.whole("a.ts", "publishing");
    let takes = list.takes.iter().map(|input| {
        let sides = input.sides();
        let one = sides.head().or(sides.base()).unwrap();
        (input.change(), one.name.to_string())
    });
    let expected = [
        one(Same, "ctx"),
        one(OnlyHead, "gate"),
        one(Same, "slug"),
        one(Same, "version"),
    ];
    assert_eq!(takes.collect::<Vec<_>>(), expected);
    let new = placed.steps.iter().filter(|step| step.change == OnlyHead);
    assert_eq!(new.count(), 4);

    let compared = from("a.ts", "publishPage", false);
    assert_eq!(world.compared_with("a.ts", "publishing"), compared);
    let code = world.code("a.ts", "publishing");
    let own = after().split_once("}\n\n").unwrap().1.to_owned();
    let expected = Sides::Both {
        base: ("a.ts publishPage".to_owned(), BEFORE.to_owned()),
        head: ("a.ts publishing".to_owned(), own),
    };
    assert_eq!(code, expected);
}

/// The old one is still there, and is compared with itself. Nor does one that isn't new have an
/// origin.
#[test]
fn one_that_the_base_has_too_is_compared_with_itself_and_with_no_other() {
    let (fixture, ends) = change(&[("a.ts", BEFORE)], &[("a.ts", &after())]);
    let world = World::at(&fixture, &ends.head);
    assert_eq!(world.compared_with("a.ts", "publishPage"), None);
    let steps = world.steps("a.ts", "publishPage");
    let is = |change| steps.iter().filter(|(it, _)| *it == change).count();
    assert_eq!((is(OnlyBase), is(Same), is(OnlyHead)), (14, 0, 1));
    let code = world.code("a.ts", "publishPage");
    assert_eq!(code.base().unwrap().1, BEFORE);
}

/// Each has half of it, in a File that has another path now.
#[test]
fn two_that_came_from_one_in_a_renamed_file_are_each_compared_with_it() {
    let calls = ["a", "b", "c", "d", "e", "f", "g", "h"];
    let of = |name: &str, calls: &[&str]| {
        let calls = calls.iter().map(|call| format!("    {call}();\n"));
        format!("fn {name}() {{\n{}}}\n", calls.collect::<String>())
    };
    let old = of("old", &calls);
    let (first, second) = (of("first", &calls[..4]), of("second", &calls[4..]));
    let base = format!("{old}{}", rest());
    let head = format!("{first}\n{second}{}", rest());
    let (fixture, ends) = change(&[("old.rs", &base)], &[("new.rs", &head)]);
    let world = World::at(&fixture, &ends.head);
    for (name, own) in [("first", 0..4), ("second", 4..8)] {
        let expected = calls.iter().enumerate().map(|(at, call)| {
            let change = if own.contains(&at) { Same } else { OnlyBase };
            one(change, call)
        });
        assert_eq!(world.steps("new.rs", name), expected.collect::<Vec<_>>());
        let compared = from("old.rs", "old", false);
        assert_eq!(world.compared_with("new.rs", name), compared);
        let code = world.code("new.rs", name);
        let expected = ("old.rs old".to_owned(), old.clone());
        assert_eq!(code.base(), Some(&expected));
    }
}

#[test]
fn a_change_that_is_not_drawn_is_told_and_another_name_is_none() {
    let plain = ("fn old()", "    1\n");
    for (new, hides) in [
        (("fn new()", "    1\n"), false),
        (("fn new()", "    2\n"), true),
        (("async fn new()", "    1\n"), true),
        // What is drawn as changed hides nothing.
        (("fn new()", "    i();\n    2\n"), false),
    ] {
        let (base, head) = moved(plain, new);
        let answer = answer(&base, &head);
        assert_eq!(answer.compared_with, from("a.rs", "old", hides), "{new:?}");
    }
    // The call of an error is left out, and named below the steps.
    let left_out = |name: &str| format!("    if a {{ return Err({name}()); }}\n    1\n");
    let (old, new) = (left_out("One"), left_out("Two"));
    let (base, head) = moved(("fn old()", &old), ("fn new()", &new));
    assert!(answer(&base, &head).compared_with.unwrap().hides_a_change);
}

mod one_that_cannot_be_compared {
    use super::*;

    /// All is as for a Function that is new, and no answer is in part.
    fn assert_as_new(world: &World, expected: OpenedFunction) {
        let answer = world.service.inside(&id("a.rs", "new")).unwrap();
        assert_eq!(answer.compared_with, None);
        assert_eq!(*answer.function, expected);
        let state = world.service.pull_request().unwrap();
        let origin = state.opened.origins.of(&id("a.rs", "new"));
        assert_eq!(origin.unwrap().function.name.as_str(), "old");
    }

    #[test]
    fn if_the_old_one_or_the_new_one_cannot_be_taken_apart_it_is_as_for_a_new_one() {
        let (base, head) = moved(("fn old()", "    1\n"), ("fn new()", "    2\n"));
        let (fixture, ends) = change(&[("a.rs", &base)], &[("a.rs", &head)]);
        let opened = in_place(Sides::Head(called("new")));
        let refused = OpenedFunction::Refused(Sides::Head(NotOpened::TooDeep));
        for (word, asked, expected) in [
            ("fn old", 2, OpenedFunction::Whole(opened)),
            // Then there is nothing to compare, so the old one isn't read at all.
            ("fn new", 1, refused),
        ] {
            let says = Says::new(&[(word, Some(NotOpened::TooDeep))]);
            let world = World::with(&fixture, &ends.head, says.clone());
            assert_as_new(&world, expected);
            assert_eq!(says.given.lock().unwrap().len(), asked);
            // Its code is there all the same. The window shows what was compared.
            let code = world.code("a.rs", "new");
            assert_eq!(code.base().unwrap().1, base);
        }
    }

    #[test]
    fn an_old_one_with_too_many_steps_is_one() {
        let mut many = String::new();
        for step in 0..2_001 {
            writeln!(many, "    a{step}();").unwrap();
        }
        let few = many.split_inclusive('\n').take(1_990).collect::<String>();
        let (base, head) = (
            format!("fn old() {{\n{many}}}\n"),
            format!("fn new() {{\n{few}}}\n"),
        );
        let (fixture, ends) = change(&[("a.rs", &base)], &[("a.rs", &head)]);
        let world = World::at(&fixture, &ends.head);
        let steps = world.steps("a.rs", "new");
        assert_eq!(steps.len(), 1_990);
        assert!(steps.iter().all(|(change, _)| *change == OnlyHead));
        assert_eq!(world.compared_with("a.rs", "new"), None);
    }
}

#[test]
fn one_without_steps_before_and_after_is_compared_too() {
    let of = |name: &str| format!("fn {name}() {{\n    // One.\n    // Two.\n    // Three.\n}}\n");
    let answer = answer(&of("old"), &of("new"));
    assert_eq!(answer.compared_with, from("a.rs", "old", false));
    let expected = in_place(Sides::Both {
        base: called_nothing(),
        head: called_nothing(),
    });
    let OpenedFunction::Whole(inside) = &*answer.function else {
        panic!("it opens");
    };
    assert_eq!(inside.placed, expected.placed);
}

fn called_nothing() -> Inside {
    let mut parts = claims_for_routed();
    (parts.takes, parts.left_out, parts.steps) = (vec![], vec![], vec![]);
    (parts.gives, parts.text) = (None, insides::text(""));
    Inside::new(lines(1, 1), parts).unwrap()
}

#[test]
fn asked_for_again_it_is_compared_with_the_same_and_nothing_is_read() {
    let (base, head) = moved(("fn old()", "    1\n"), ("fn new()", "    2\n"));
    let (fixture, ends) = change(&[("a.rs", &base)], &[("a.rs", &head)]);
    let world = World::at(&fixture, &ends.head);
    let first = world.service.inside(&id("a.rs", "new")).unwrap();
    assert_eq!(first.compared_with, from("a.rs", "old", true));
    fs::remove_dir_all(fixture.folder().join(".git/objects")).unwrap();
    let again = world.service.inside(&id("a.rs", "new")).unwrap();
    assert_eq!(first, again);
    // The old one by its own id is another answer.
    world.service.inside(&id("a.rs", "old")).unwrap_err();
}

/// Each of the two is half a million bytes long, so there is room for one.
#[test]
fn a_kept_answer_weighs_what_both_do() {
    let long = format!("    /* {} */\n", "-".repeat(400_000));
    let (base, head) = moved(("fn old()", &long), ("fn new()", &long));
    let paths = ["a.rs", "b.rs"];
    let (fixture, ends) = change(&paths.map(|at| (at, &*base)), &paths.map(|at| (at, &*head)));
    let says = Says::default();
    let world = World::with(&fixture, &ends.head, says.clone());
    let read = |path: &str| {
        world.open(path, "new").unwrap();
        std::mem::take(&mut *says.given.lock().unwrap()).len()
    };
    assert_eq!([read("a.rs"), read("a.rs")], [2, 0]);
    assert_eq!([read("b.rs"), read("b.rs"), read("a.rs")], [2, 0, 2]);
}

/// Though the new one could be read. The next call tries again.
#[test]
fn an_old_one_that_is_gone_is_an_error_and_not_a_new_function() {
    let (base, head) = moved(("fn old()", "    1\n"), ("fn new()", "    2\n"));
    let (fixture, ends) = change(&[("a.rs", &base)], &[("a.rs", &head)]);
    let world = World::at(&fixture, &ends.head);
    let state = world.service.pull_request().unwrap();
    let file = state.opened.base.file(&RepoPath::new("a.rs").unwrap());
    let blob = file.unwrap().blob().as_str().to_owned();
    fixture.remove(&ObjectId::new(&blob)).unwrap();
    let gone = OpenFunctionError::Repo(RepoError::MissingObject(blob));
    assert_eq!(world.open("a.rs", "new"), Err(gone.clone()));
    let sources = world.service.function_sources(&id("a.rs", "new"));
    assert_eq!(sources, Err(gone));
    fixture.object(ObjectKind::Blob, base.as_bytes()).unwrap();
    assert_eq!(
        world.compared_with("a.rs", "new"),
        from("a.rs", "old", true)
    );
}

/// The World says what the Pull request did, and that this one is new.
#[test]
fn on_the_map_it_stays_a_function_that_only_the_head_has() {
    let (fixture, ends) = change(&[("a.ts", BEFORE)], &[("a.ts", &after())]);
    let world = World::at(&fixture, &ends.head);
    let map = world.service.world().unwrap();
    let function = map.function(&id("a.ts", "publishing")).unwrap();
    assert_eq!(function.function.thing.presence, Presence::OnlyHead);
}

/// It is found by its id, and not by where it stands in the File.
#[test]
fn it_is_compared_with_the_one_it_came_from_and_not_with_the_first_or_the_last_of_its_file() {
    let (base, head) = moved(("fn old()", ""), ("fn new()", ""));
    let first = "fn first() {\n    z();\n}\n";
    let last = "fn last() {\n    y();\n}\n";
    let [base, head] = [base, head].map(|text| format!("{first}{text}{last}"));
    let (fixture, ends) = change(&[("a.rs", &base)], &[("a.rs", &head)]);
    let world = World::at(&fixture, &ends.head);
    let steps = ["a", "b", "c", "d", "e", "f", "g", "h"].map(|name| one(Same, name));
    assert_eq!(world.steps("a.rs", "new"), steps);
    assert_eq!(
        world.compared_with("a.rs", "new"),
        from("a.rs", "old", false)
    );
    let code = world.code("a.rs", "new");
    let (name, text) = code.base().unwrap();
    assert_eq!(name, "a.rs old");
    assert!(text.starts_with("fn old() {\n    a();"), "{text}");
}
