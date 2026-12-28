//! What happened to a File and to a Function, and their lines.

use super::*;
use core_rules::model::FunctionEdit;

/// The list below the row of the root, with one Package that has all Files.
fn below_the_root(files: &[AFile]) -> Vec<String> {
    PullRequest::of(&[], files).told().split_off(1)
}

#[test]
fn a_file_says_what_happened_to_it_and_its_lines() {
    let binary = AFile::new("e.png", FileStatus::Modified, Content::Binary, &[]);
    let files = [
        added("a.rs", 7),
        deleted("b.rs", 5),
        changed("c.rs"),
        moved("old/d.rs", "d.rs", &[ONE_TO_TWO]),
        binary,
        moved("old/f.rs", "f.rs", &[]),
    ];
    assert_eq!(
        below_the_root(&files),
        [
            "    step 1, Code, +11 -7",
            "      a.rs new +7 -0",
            "      b.rs removed +0 -5",
            "      c.rs changed +2 -1",
            "      d.rs moved from old/d.rs +2 -1",
            "      e.png changed +0 -0",
            "      f.rs moved from old/f.rs +0 -0",
        ]
    );
}

#[test]
fn a_function_says_what_happened_to_it_and_lines_outside_count_for_the_file_alone() {
    // A doc comment, a signature and a body, of a line each.
    let parts = |name: &str, first: u32| {
        let line = |at| range(Some((at, at)));
        let lines = FunctionLines::new(line(first), line(first + 1), line(first + 2)).unwrap();
        (name.to_owned(), lines)
    };
    let same = |at| (Some((at, at)), Some((at, at)));
    let hunks = [
        same(1),
        same(6),
        same(12),
        same(19),
        (Some((30, 32)), None),
        (None, Some((41, 43))),
    ];
    let mut file = changed_at("a.rs", &hunks);
    let both = [parts("doc", 6), parts("signature", 11), parts("body", 17)];
    file.base = [&both[..], &[parts("gone", 30)]].concat();
    file.head = [&both[..], &[parts("new", 41)]].concat();
    let list = PullRequest::of(&[], &[file]);
    assert_eq!(
        list.told()[1..],
        [
            "    step 1, Code, +7 -7",
            "      a.rs changed +7 -7",
            "        doc DocOnly +1 -1",
            "        signature Signature +1 -1",
            "        body Body +1 -1",
            "        gone Removed +0 -3",
            "        new Added +3 -0",
        ]
    );
    let first = &list.touched().unwrap().root.steps[0].files[0].functions[0];
    assert_eq!(first.change.edit(), FunctionEdit::DocOnly);
}

#[test]
fn files_of_tests_and_documents_come_after_the_code_and_have_no_functions() {
    let function = [("f", 3, 5)];
    let with = |file: AFile| file.with(&function, &function);
    let files = [
        with(changed("a.md")),
        with(changed("b.test.ts")),
        with(changed("tests/c.rs")),
        with(changed("z.rs")),
    ];
    assert_eq!(
        below_the_root(&files),
        [
            "    step 1, Code, +2 -1",
            "      z.rs changed +2 -1",
            "        f Body +2 -1",
            "    step 2, Tests, +4 -2",
            "      b.test.ts changed +2 -1",
            "      tests/c.rs changed +2 -1",
            "    step 3, PaperTrail, +2 -1",
            "      a.md changed +2 -1",
        ]
    );
}
