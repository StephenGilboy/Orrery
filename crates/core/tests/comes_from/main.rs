//! Which Function of the base a new one comes from (D-183, D-192).
#![cfg(test)]

mod any_file;
mod file;
mod time;

use core_rules::change::lines::LinesError;
use core_rules::change::origins::{FileSide, comes_from};
use core_rules::model::{Content, FileChange, FileStatus, Hunk, LineRange};
use file::{File, file, path, read, told};

/// The origins in a File that both Commits have, told as `new moved from old`. A line more at its
/// end is new, so that there is always a Hunk.
fn origins(rows: &str) -> Vec<String> {
    told(&file(&format!("{rows}\n+ }} @")))
}

/// `publishing` with this many of its ten lines from `publishPage`, which has none of them left.
fn with_shared(shared: usize, more: &str) -> Vec<String> {
    let rows = (0..10).map(|at| match at < shared {
        true => format!("= line {at}; @ -publishPage.body +publishing.body\n"),
        false => format!("+ other {at}; @ publishing.body\n"),
    });
    origins(&(rows.collect::<String>() + more))
}

const MOVED: [&str; 1] = ["publishing moved from publishPage"];
const NONE: [&str; 0] = [];

/// `publishPage` becomes one line that calls `publishing`, which has its body and a question.
#[test]
fn given_a_file_like_page_tools_of_710_then_publishing_is_moved_from_publish_page() {
    let rows = "
        = import { asking } from './asking';       @
        = /** Publishes a page. */                 @ -publishPage.doc +publishing.doc
        + async function publishing(gate, slug) {  @ publishing.sig
        - export async function publishPage(slug) { @ publishPage.sig
        =   const read = await ready();            @ -publishPage.body +publishing.body
        =   if ('result' in read) return read;     @ -publishPage.body +publishing.body
        =   const next = nextIndex(read, slug);    @ -publishPage.body +publishing.body
        =   if (!next.ok) return refused(next);    @ -publishPage.body +publishing.body
        +   const stop = await gate(next);         @ publishing.body
        +   if (stop !== undefined) return stop;   @ publishing.body
        =   const done = await swap(next);         @ -publishPage.body +publishing.body
        =   return answer(slug, done);             @ -publishPage.body +publishing.body
        = }                                        @ -publishPage.body +publishing.body
        +                                          @
        + export async function publishPage(slug) { @ publishPage.sig
        +   return asking(slug, (gate) => publishing(gate, slug)); @ publishPage.body
        + }                                        @ publishPage.body
        = export const other = 1;                  @
    ";
    assert_eq!(origins(rows), MOVED);
}

#[test]
fn a_function_comes_from_the_one_that_half_of_its_lines_were_in() {
    assert_eq!(with_shared(10, ""), MOVED);
    assert_eq!(with_shared(5, ""), MOVED);
    assert_eq!(with_shared(4, ""), NONE);
    assert_eq!(with_shared(0, ""), NONE);
    let one_of = |all: usize| {
        let more = (1..all).map(|at| format!("+ other {at}; @ new.body\n"));
        let more = more.collect::<String>();
        origins(&format!("= line; @ -old.body +new.body\n{more}"))
    };
    assert_eq!(one_of(1), ["new moved from old"]);
    assert_eq!(one_of(2), ["new moved from old"]);
    assert_eq!(one_of(3), NONE);
}

#[test]
fn lines_without_a_letter_or_a_digit_and_the_doc_comment_change_neither_number() {
    for passed_over in ["", "   ", "});", "_ => {", "// ---", "\u{2026}"] {
        let shared = format!("= {passed_over} @ -publishPage.body +publishing.body\n").repeat(3);
        assert_eq!(with_shared(4, &shared), NONE, "{passed_over:?} from there");
        let new = format!("+ {passed_over} @ publishing.body\n").repeat(3);
        assert_eq!(with_shared(5, &new), MOVED, "{passed_over:?} new");
    }
    for counted in ["x", "7", "é", "\u{663}", "字", "// a word"] {
        let shared = format!("= {counted} @ -publishPage.body +publishing.body\n").repeat(2);
        assert_eq!(with_shared(4, &shared), MOVED, "{counted:?} from there");
        let new = format!("+ {counted} @ publishing.body\n");
        assert_eq!(with_shared(5, &new), NONE, "{counted:?} new");
    }
    let doc = |rows: &str, shared: usize| {
        let lines = (0..10).map(|at| match at < shared {
            true => format!("= line {at}; @ -publishPage.body +publishing.body\n"),
            false => format!("+ other {at}; @ publishing.body\n"),
        });
        origins(&(rows.to_owned() + &lines.collect::<String>()))
    };
    let shared = "= /// A word. @ -publishPage.doc +publishing.doc\n".repeat(3);
    assert_eq!(doc(&shared, 4), NONE);
    assert_eq!(doc("+ /// A word. @ publishing.doc\n", 5), MOVED);
}

/// The signature counts as the body does.
#[test]
fn lines_of_the_signature_count() {
    let rows = "
        = fn     @ -old.sig +new.sig
        = name() @ -old.sig +new.sig
        + one    @ new.body
        + two    @ new.body
        = {      @ -old.body +new.body
    ";
    assert_eq!(origins(rows), ["new moved from old"]);
    let rows = "
        + fn     @ new.sig
        + name() @ new.sig
        = one    @ -old.body +new.body
    ";
    assert_eq!(origins(rows), NONE);
}

/// D-192, 2.
#[test]
fn a_line_from_a_doc_comment_counts_for_the_new_one_and_came_from_none() {
    let rows = "
        = a word   @ -old.doc +new.body
        = one      @ -old.body +new.body
    ";
    assert_eq!(origins(rows), ["new moved from old"]);
    let rows = "
        = a word   @ -old.doc +new.body
        = and more @ -old.doc +new.body
        = one      @ -old.body +new.body
    ";
    assert_eq!(origins(rows), NONE);
}

#[test]
fn a_line_that_was_outside_every_function_came_from_none() {
    let rows = "
        = one   @ +new.body
        = two   @ +new.body
        = three @ -old.body +new.body
    ";
    assert_eq!(origins(rows), NONE);
}

#[test]
fn text_that_is_not_utf_8_counts_by_its_letters() {
    let with = |bytes: &[u8]| {
        let mut file = file("= XX @ -old.body +new.body\n+ YY @ new.body\n+ ZZ @ new.body\n");
        for text in [&mut file.base.text, &mut file.head.text] {
            text.splice(0..2, bytes.iter().copied());
        }
        // Of three lines that count one is from there, and of two when the others have no letter.
        let end = file.head.text.len() - 3;
        file.head.text[end..end + 2].copy_from_slice(b"\xff\xfe");
        told(&file)
    };
    assert_eq!(with(b"\xffa\xfe"), ["new moved from old"]);
    assert_eq!(with(b"\xff\xfe"), NONE);
}

#[test]
fn of_two_that_fit_the_one_with_more_lines_wins() {
    let rows = |first: usize, second: usize| {
        let one = "= line; @ -one.body +new.body\n".repeat(first);
        let two = "= line; @ -two.body +new.body\n".repeat(second);
        origins(&(one + &two))
    };
    assert_eq!(rows(3, 2), ["new moved from one"]);
    assert_eq!(rows(2, 3), ["new moved from two"]);
    assert_eq!(rows(2, 2), ["new moved from one"]);
}

#[test]
fn with_as_many_lines_the_one_that_starts_first_wins() {
    // By name it would be the other one.
    let rows = "
        = line; @ -z.body +new.body
        = line; @ -a.body +new.body
    ";
    assert_eq!(origins(rows), ["new moved from z"]);
    // It starts with its doc comment.
    let rows = "
        - /// Of z.  @ z.doc
        - fn a() {   @ a.body
        = line 1;    @ -a.body +new.body
        - }          @ a.body
        - between    @
        = line 2;    @ -z.body +new.body
    ";
    let mut file = file(rows);
    file.base.functions.reverse();
    assert_eq!(told(&file), ["new moved from z"]);
}

/// D-192, 3.
#[test]
fn of_two_that_start_on_one_line_the_outer_one_wins_and_then_the_first_by_name() {
    let rows = "
        = line 1; @ -inner.body -outer.body +new.body
        = line 2; @ -outer.body +new.body
    ";
    assert_eq!(origins(rows), ["new moved from outer"]);
    // Both are on one line, so all of it is the inner one's, the last by name.
    let rows = "= line 1; @ -a.body -a::b.body +new.body";
    assert_eq!(origins(rows), ["new moved from a::b"]);
}

/// Neither has half, though both together have more.
#[test]
fn lines_from_two_functions_are_not_added_up() {
    let rows = "
        = one   @ -one.body +new.body
        = two   @ -one.body +new.body
        = three @ -two.body +new.body
        = four  @ -two.body +new.body
        + five  @ new.body
    ";
    assert_eq!(origins(rows), NONE);
}

#[test]
fn two_new_functions_can_come_from_the_same_one_and_stand_in_the_order_of_the_file() {
    let rows = "
        = one   @ -old.body +z.body
        + }     @
        = two   @ -old.body +a.body
        + }     @
    ";
    let mut file = file(rows);
    file.head.functions.reverse();
    assert_eq!(told(&file), ["z moved from old", "a moved from old"]);
}

#[test]
fn a_line_in_a_function_within_a_function_counts_for_the_inner_one_alone() {
    // The new one is inside: the outer one, which both have, has nothing to do with it.
    let rows = "
        = one   @ outer.body
        = two   @ outer.body +outer::new.body
        = three @ outer.body +outer::new.body
        = four  @ outer.body
    ";
    assert_eq!(origins(rows), ["outer::new moved from outer"]);
    // The old one is inside.
    let rows = "
        - one   @ outer.body
        = two   @ -outer.body -outer::old.body +new.body
        = three @ -outer.body -outer::old.body +new.body
        - four  @ outer.body
    ";
    assert_eq!(origins(rows), ["new moved from outer::old"]);
    // Of the outer new one only the first line counts, and that came from none.
    let rows = "
        + one   @ new.body
        = two   @ -old.body +new.body +new::inner.body
        = three @ -old.body +new.body +new::inner.body
        = }     @ -old.body +new.body
    ";
    assert_eq!(origins(rows), ["new::inner moved from old"]);
    // The doc comment of the inner one isn't the outer one's.
    let rows = "
        + one    @ new.body
        = /// a  @ -old.body +new.body +new::inner.doc
        = /// b  @ -old.body +new.body +new::inner.doc
        + two    @ new.body +new::inner.body
        + }      @ new.body
    ";
    assert_eq!(origins(rows), NONE);
}

/// `new` has four lines of `old`, and the head's `old` has these.
fn still_there(lines: &[&str]) -> Vec<String> {
    let moved = ["one", "two", "three", "four"];
    let moved = moved.map(|line| format!("= {line}; @ -old.body +new.body\n"));
    let left = lines.iter().map(|line| format!("+ {line} @ old.body\n"));
    origins(&(moved.concat() + "+ } @\n" + &left.collect::<String>()))
}

#[test]
fn it_is_a_copy_if_the_old_name_still_has_half_of_the_lines() {
    let (copied, moved) = (["new copied from old"], ["new moved from old"]);
    assert_eq!(still_there(&["one;", "two;", "three;", "four;"]), copied);
    assert_eq!(still_there(&["four;", "one;"]), copied);
    assert_eq!(still_there(&["one;", "2;", "3;", "4;"]), moved);
    assert_eq!(still_there(&["return new();"]), moved);
    assert_eq!(still_there(&[]), moved);
    // Other lines beside them don't matter.
    assert_eq!(
        still_there(&["a", "one;", "b", "two;", "c", "d", "e"]),
        copied
    );
    // A line that has another in it is another.
    assert_eq!(still_there(&["one; two;", "three; four;"]), moved);
}

/// D-192, 4.
#[test]
fn spaces_at_the_ends_of_a_line_are_not_looked_at() {
    let copied = ["new copied from old"];
    assert_eq!(still_there(&["        one;", "\ttwo;  \r"]), copied);
    assert_eq!(still_there(&["o ne;", "t wo;"]), ["new moved from old"]);
    // The last line of the File has no newline.
    let mut file = file("= one @ -old.body +new.body\n+ } @\n+ one @ old.body\n");
    assert_eq!(file.head.text.pop(), Some(b'\n'));
    assert_eq!(told(&file), copied);
}

#[test]
fn a_line_that_is_there_twice_counts_twice_only_if_both_have_it_twice() {
    let rows = |shared: &[&str], left: &[&str]| {
        let shared = shared.iter();
        let shared = shared.map(|line| format!("= {line}; @ -old.body +new.body\n"));
        let left = left.iter().map(|line| format!("+ {line}; @ old.body\n"));
        let left = left.collect::<String>();
        origins(&(shared.collect::<String>() + "+ } @\n" + &left))
    };
    let (copied, moved) = (["new copied from old"], ["new moved from old"]);
    assert_eq!(rows(&["a", "a", "b", "c"], &["a", "a"]), copied);
    assert_eq!(rows(&["a", "a", "b", "c"], &["a"]), moved);
    assert_eq!(rows(&["a", "b", "c", "d"], &["a", "a", "a"]), moved);
}

#[test]
fn only_its_own_lines_that_count_are_still_there() {
    let moved = ["new moved from old"];
    let with = |rows: &str| {
        let shared = "= one @ -old.body +new.body\n= } @ -old.body +new.body\n+ } @\n";
        origins(&(shared.to_owned() + rows))
    };
    assert_eq!(with("+ one @ old.body\n"), ["new copied from old"]);
    // In the doc comment, in a Function within it, in another one, in none, and a sign alone.
    assert_eq!(with("+ one @ old.doc\n+ two @ old.body\n"), moved);
    assert_eq!(
        with("+ two @ old.body\n+ one @ old.body inner.body\n"),
        moved
    );
    assert_eq!(with("+ two @ old.body\n+ one @ other.body\n"), moved);
    assert_eq!(with("+ two @ old.body\n+ one @\n"), moved);
    assert_eq!(with("+ } @ old.body\n"), moved);
}

/// Half of those that came from there, not of all that the new one has.
#[test]
fn a_copy_needs_half_of_the_lines_that_came_from_the_old_one() {
    let left = |lines: usize| (0..lines).map(|at| format!("+ line {at}; @ publishPage.body\n"));
    let copied = ["publishing copied from publishPage"];
    assert_eq!(with_shared(5, &left(3).collect::<String>()), copied);
    assert_eq!(with_shared(5, &left(2).collect::<String>()), MOVED);
}

/// A line in the old Function's place that didn't change can be what is still there too.
#[test]
fn unchanged_lines_that_the_old_name_has_in_the_head_are_still_there() {
    let rows = "
        = one @ -old.body +new.body
        = two @ -old.body +new.body
        + }   @
        = one @ old.body
    ";
    assert_eq!(origins(rows), ["new copied from old"]);
}

#[test]
fn only_a_new_function_comes_from_another() {
    // Both have the name, though its lines were in another one.
    let rows = "
        = one @ -old.body +both.body
        = two @ -old.body +both.body
        - six @ both.body
    ";
    assert_eq!(origins(rows), NONE);
    // Only the base has it.
    assert_eq!(origins("- one @ old.body\n= two @ old.body\n- } @"), NONE);
    assert_eq!(origins("- one @ old.body\n= two @ -old.body"), NONE);
    // It has no line that counts.
    assert_eq!(origins("= } @ -old.body +new.body\n+ } @ new.body"), NONE);
}

#[test]
fn a_file_that_one_commit_has_has_no_origins() {
    let mut added = file("+ one @ new.body\n+ two @ new.body");
    added.status = FileStatus::Added;
    assert_eq!(told(&added), NONE);
    let mut deleted = file("- one @ old.body\n- two @ old.body");
    deleted.status = FileStatus::Deleted;
    assert_eq!(told(&deleted), NONE);
}

#[test]
fn in_a_renamed_file_the_functions_of_the_old_path_count() {
    let mut renamed = file("= one @ -old.body +new.body\n+ two @ new.body");
    renamed.status = FileStatus::Renamed {
        from: path("src/before.ts"),
    };
    assert_eq!(told(&renamed), ["new moved from old"]);
}

/// D-75: then the bytes are the same or one side isn't text.
#[test]
fn a_file_without_hunks_has_no_origins_and_its_text_is_not_looked_at() {
    let mut same = file("= one @ -old.body +new.body");
    assert_eq!(same.hunks, []);
    assert_eq!(told(&same), NONE);
    same.head.text = b"another\ntext\n".to_vec();
    assert_eq!(told(&same), NONE);
}

#[test]
fn texts_that_the_hunks_do_not_fit_are_refused() {
    let fits = || file("= one @ -old.body +new.body\n+ two @ new.body\n= six @");
    assert!(read(&fits()).is_ok());
    let refused = |change: fn(&mut File)| {
        let mut file = fits();
        change(&mut file);
        read(&file).unwrap_err()
    };
    let other = LinesError::OtherText(path("src/a.ts"));
    assert_eq!(refused(|file| file.base.text[0] = b'O'), other);
    assert_eq!(refused(|file| file.head.text[0] = b'O'), other);
    assert_eq!(refused(|file| file.base.text.extend(b"more\n")), other);
    let past = LinesError::RangeOutsideFile {
        path: path("src/a.ts"),
        hunk: 1,
    };
    assert_eq!(refused(|file| file.head.text.clear()), past);

    let file = fits();
    let change = FileChange::new(
        path("src/a.ts"),
        FileStatus::Modified,
        Content::Text,
        vec![Hunk::new(None, Some(LineRange::new(2, 2).unwrap())).unwrap()],
    );
    let side = |functions, text| FileSide { functions, text };
    let base = side(&file.base.functions, &file.base.text);
    let head = side(&file.head.functions, &file.head.text);
    assert_eq!(comes_from(&change.unwrap(), head, base), Err(other));
}
