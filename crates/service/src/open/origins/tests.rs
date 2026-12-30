use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use core_rules::model::QualifiedName;
use git::fixtures::{Fixture, FixtureFile};
use git::repo::{ByteCount, Repository};

use super::*;
use crate::open::{OpenedPullRequest, open_pull_request};

/// A folder of the test's own, removed with it.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        loop {
            let name = format!("orrery-origins{}", NEXT.fetch_add(1, Ordering::Relaxed));
            let path = std::env::temp_dir().join(name);
            match fs::create_dir(&path) {
                // An earlier run that was stopped may have left this one.
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                made => {
                    made.unwrap();
                    return Self(path);
                }
            }
        }
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

type Texts<'a> = &'a [(&'a str, &'a str)];

/// A Pull request whose base and head have these Files, opened.
fn open(base: Texts<'_>, head: Texts<'_>) -> (Fixture, OpenedPullRequest) {
    let mut repository = Fixture::new().unwrap();
    let [base, head] = [base, head].map(|files| {
        let files = files.iter();
        let files = files.map(|(path, text)| FixtureFile::file(path, text));
        files.collect::<Vec<_>>()
    });
    let base = repository.commit(&[], "base", &base).unwrap();
    let head = repository.commit(&[&base], "head", &head).unwrap();
    let opened = open_pull_request(repository.folder(), &head, &Folder::new().0).unwrap();
    (repository, opened)
}

/// The id of a Function on the map.
fn function(path: &str, name: &str) -> BlockId {
    let (path, name) = (RepoPath::new(path), QualifiedName::new(name));
    BlockId::function(&path.unwrap(), &name.unwrap())
}

/// Each as its id, the path and the name of the old one, and what became of that.
fn shown(origins: &Origins) -> Vec<String> {
    let origins = origins.iter().map(|(id, from)| {
        let CameFrom { function, kind } = from;
        format!("{id} <- {}//{} {kind:?}", function.path, function.name)
    });
    origins.collect()
}

const PAGE: &str =
    "fn publish_page() {\n    read_page();\n    check_page();\n    store_page();\n}\n";
/// The lines of it are in a new Function now, which it calls.
const MOVED: &str = "fn publish_page() {\n    ask(publishing);\n}\n\n\
    fn publishing() {\n    read_page();\n    check_page();\n    store_page();\n}\n";
/// The lines are in both, and in the old one in another order, so that the diff gives them to the
/// new one.
const COPIED: &str = "fn publishing() {\n    read_page();\n    check_page();\n    store_page();\n}\n\n\
    fn publish_page(now: u32) {\n    store_page();\n    check_page();\n    read_page();\n}\n";

#[test]
fn an_opened_pull_request_says_which_function_a_moved_one_and_a_copy_came_from() {
    let (_repository, opened) = open(
        &[("a.rs", PAGE), ("b.rs", PAGE), ("tests/c.rs", PAGE)],
        &[("a.rs", MOVED), ("b.rs", COPIED), ("tests/c.rs", MOVED)],
    );
    // The File of tests is in a Step of its own.
    assert_eq!(opened.steps.as_slice().len(), 2);
    let expected = [
        "function:a.rs//publishing <- a.rs//publish_page Moved",
        "function:b.rs//publishing <- b.rs//publish_page Copied",
        "function:tests/c.rs//publishing <- tests/c.rs//publish_page Moved",
    ];
    assert_eq!(shown(&opened.origins), expected);
    let from = opened.origins.of(&function("b.rs", "publishing")).unwrap();
    assert_eq!(from.kind, OriginKind::Copied);
    assert_eq!(opened.origins.of(&function("b.rs", "publish_page")), None);
    assert_eq!(opened.origins.of(&function("c.rs", "publishing")), None);
}

#[test]
fn in_a_renamed_file_the_old_function_has_the_old_path() {
    let same = "// The same in both, so that a renamed File is seen as one.\n".repeat(9);
    let [old, new] = [PAGE, MOVED].map(|text| format!("{text}{same}"));
    let (_repository, opened) = open(&[("old.rs", &old)], &[("new.rs", &new)]);
    let expected = ["function:new.rs//publishing <- old.rs//publish_page Moved"];
    assert_eq!(shown(&opened.origins), expected);

    // One that can't be read is told by its path in the head, as in the diff.
    let (_, unread) = anew(&opened, |id| Err(RepoError::MissingObject(id.to_string())));
    let paths: Vec<_> = unread.iter().map(|it| it.path.as_str()).collect();
    assert_eq!(paths, ["new.rs"]);
}

#[test]
fn a_function_of_new_lines_has_no_origin() {
    let new = format!("{PAGE}\nfn publishing() {{\n    another();\n}}\n");
    let (_repository, opened) = open(&[("a.rs", PAGE)], &[("a.rs", new.as_str())]);
    assert_eq!(*opened.origins, Origins::default());
}

#[test]
fn two_of_a_file_that_came_from_the_same_one_share_it() {
    let head = "fn first() {\n    read_page();\n    check_page();\n}\n\n\
        fn second() {\n    store_page();\n    tell_page();\n}\n";
    let base = PAGE.replace("}", "    tell_page();\n}");
    let (_repository, opened) = open(&[("a.rs", &base)], &[("a.rs", head)]);
    let expected = [
        "function:a.rs//first <- a.rs//publish_page Moved",
        "function:a.rs//second <- a.rs//publish_page Moved",
    ];
    assert_eq!(shown(&opened.origins), expected);
    let from: Vec<_> = opened.origins.iter().map(|(_, from)| from).collect();
    assert!(Arc::ptr_eq(&from[0].function, &from[1].function));
}

/// A Pull request with one File of each sort: two with a moved Function, and those that no Function
/// can have been moved in.
fn of_each_sort() -> (Fixture, OpenedPullRequest) {
    let changed = PAGE.replace("store", "keep");
    open(
        &[
            ("a.rs", PAGE),
            ("b.rs", PAGE),
            ("changed.rs", PAGE),
            ("deleted.rs", "fn gone() {\n    one();\n}\n"),
            ("no_function.rs", "const ONE: u32 = 1;\n"),
            ("same.rs", PAGE),
            ("text.md", "One.\n"),
        ],
        &[
            ("a.rs", MOVED),
            ("added.rs", "fn come() {\n    two();\n}\n"),
            ("b.rs", COPIED),
            ("changed.rs", &changed),
            ("no_function.rs", "const ONE: u32 = 1;\nfn one() {}\n"),
            ("same.rs", PAGE),
            ("text.md", "Two.\n"),
        ],
    )
}

/// The id of the blob at this path.
fn blob(snapshot: &Snapshot, path: &str) -> BlobId {
    let file = snapshot.file(&RepoPath::new(path).unwrap()).unwrap();
    file.blob().clone()
}

/// Works them out anew, reading through this.
fn anew(
    opened: &OpenedPullRequest,
    read: impl Fn(&BlobId) -> Result<Blob, RepoError>,
) -> (Vec<String>, Vec<Unread>) {
    let (origins, unread) = origins(&opened.base, &opened.head, &opened.steps, read);
    (shown(&origins), unread)
}

const OF_A: &str = "function:a.rs//publishing <- a.rs//publish_page Moved";
const OF_B: &str = "function:b.rs//publishing <- b.rs//publish_page Copied";

#[test]
fn only_files_with_a_new_function_and_one_in_the_base_are_read_and_each_once() {
    let (repository, opened) = of_each_sort();
    assert_eq!(shown(&opened.origins), [OF_A, OF_B]);

    let repository = Repository::open(repository.folder()).unwrap();
    let asked = RefCell::new(vec![]);
    let found = anew(&opened, |id| {
        asked.borrow_mut().push(id.clone());
        repository.blob(id)
    });
    assert_eq!(found, (vec![OF_A.to_owned(), OF_B.to_owned()], vec![]));
    let (base, head) = (&opened.base, &opened.head);
    let expected = [
        blob(base, "a.rs"),
        blob(head, "a.rs"),
        blob(base, "b.rs"),
        blob(head, "b.rs"),
    ];
    assert_eq!(asked.into_inner(), expected);
}

#[test]
fn a_file_that_is_too_large_or_cannot_be_read_has_no_origins_and_the_others_have_theirs() {
    let (repository, opened) = of_each_sort();
    let repository = Repository::open(repository.folder()).unwrap();
    let missing = |id: &BlobId| RepoError::MissingObject(id.to_string());
    for side in [&opened.base, &opened.head] {
        let odd = blob(side, "a.rs");
        // Each of the two Files has the base of the other, so that is the one that both lack.
        let left = if side == &opened.base {
            vec![]
        } else {
            vec![OF_B.to_owned()]
        };
        let paths = if side == &opened.base {
            vec!["a.rs", "b.rs"]
        } else {
            vec!["a.rs"]
        };

        let too_large = anew(&opened, |id| match *id == odd {
            true => Ok(Blob::TooLarge(ByteCount::new(3_000_000))),
            false => repository.blob(id),
        });
        assert_eq!(too_large, (left.clone(), vec![]));

        let (found, unread) = anew(&opened, |id| match *id == odd {
            true => Err(missing(id)),
            false => repository.blob(id),
        });
        assert_eq!(found, left);
        let expected = paths.iter().map(|path| Unread {
            path: RepoPath::new(path).unwrap(),
            reason: missing(&odd).to_string(),
        });
        assert_eq!(unread, expected.collect::<Vec<_>>());
    }
}

#[test]
fn a_file_whose_text_the_hunks_do_not_fit_has_no_origins_and_the_others_have_theirs() {
    let (repository, opened) = of_each_sort();
    let repository = Repository::open(repository.folder()).unwrap();
    let odd = blob(&opened.head, "a.rs");
    let (found, unread) = anew(&opened, |id| match *id == odd {
        true => Ok(Blob::Bytes(b"fn other() {}\n".to_vec())),
        false => repository.blob(id),
    });
    assert_eq!(found, [OF_B]);
    let paths: Vec<_> = unread.iter().map(|it| it.path.as_str()).collect();
    assert_eq!(paths, ["a.rs"]);
}
