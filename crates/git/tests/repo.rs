//! What opening and reading a Repository gives, and what it refuses.
#![cfg(test)]
#![cfg(feature = "fixtures")]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use core_rules::model::{BlobId, CommitId};
use git::fixtures::{Fixture, FixtureFile, ObjectId, ObjectKind};
use git::repo::{Blob, ByteCount, FileMode, RepoError, Repository, Tree};
use proptest::prelude::*;

const HELLO: &str = "ce013625030ba8dba906f756967f9e9ca394464a";
const EMPTY: &str = "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391";
/// The id of no object at all.
const NOWHERE: &str = "1111111111111111111111111111111111111111";

type Entry<'a> = (&'a str, &'a [u8], &'a ObjectId);

/// Opens the fixture and hands it on. Nothing in its folder may change by that, `.git` included.
fn reading<T>(fixture: &Fixture, read: impl FnOnce(&Repository) -> T) -> T {
    let before = fixture.contents().unwrap();
    let given = read(&Repository::open(fixture.folder()).unwrap());
    assert!(fixture.contents().unwrap() == before, "a file has changed");
    given
}

fn tree_of(fixture: &Fixture, commit: &CommitId) -> Result<Tree, RepoError> {
    reading(fixture, |repo| repo.tree(commit))
}

fn blob_of(fixture: &Fixture, id: &impl ToString) -> Result<Blob, RepoError> {
    let id = BlobId::new(&id.to_string()).unwrap();
    reading(fixture, |repo| repo.blob(&id))
}

fn resolved(fixture: &Fixture, id: &str) -> Result<CommitId, RepoError> {
    reading(fixture, |repo| repo.resolve(id))
}

fn refusal(folder: &Path) -> RepoError {
    Repository::open(folder).map(|_| ()).unwrap_err()
}

fn commit(text: &str) -> CommitId {
    CommitId::new(text).unwrap()
}

/// A Commit of one tree, made of a mode, a name and an id for each entry.
fn commit_of(fixture: &mut Fixture, entries: &[Entry]) -> CommitId {
    let tree = fixture.tree(entries).unwrap();
    fixture.commit_of(&tree, &[], "a tree").unwrap()
}

fn hello(fixture: &Fixture) -> ObjectId {
    let id = fixture.object(ObjectKind::Blob, b"hello\n").unwrap();
    assert_eq!(id.as_str(), HELLO);
    id
}

fn paths(tree: &Tree) -> Vec<&str> {
    tree.files.iter().map(|file| file.path.as_str()).collect()
}

/// The place of each problem, and what happened there.
fn refused(tree: &Tree) -> Vec<(&str, &str)> {
    let problems = tree.left_out.iter().map(|entry| &entry.problem);
    problems
        .map(|problem| {
            assert_eq!(problem.count.get(), 1);
            (problem.place.as_str(), problem.what.as_str())
        })
        .collect()
}

fn missing(id: &impl ToString) -> RepoError {
    RepoError::MissingObject(id.to_string())
}

fn unknown(id: &impl ToString) -> RepoError {
    RepoError::UnknownCommit(id.to_string())
}

fn not_a_blob(id: &impl ToString) -> RepoError {
    RepoError::NotABlob(BlobId::new(&id.to_string()).unwrap())
}

fn damaged(id: &impl ToString) -> RepoError {
    RepoError::Damaged(id.to_string())
}

/// Writes a loose object under an id that need not be its own. Its zlib stream is stored blocks.
fn plant(fixture: &Fixture, id: &ObjectId, bytes: &[u8]) {
    let mut stream = vec![0x78, 0x01];
    let blocks = bytes.chunks(65_535);
    let last = blocks.len() - 1;
    for (at, block) in blocks.enumerate() {
        let length = u16::try_from(block.len()).unwrap();
        stream.push(u8::from(at == last));
        stream.extend(length.to_le_bytes());
        stream.extend((!length).to_le_bytes());
        stream.extend(block);
    }
    let (one, two) = bytes.iter().fold((1_u32, 0_u32), |(one, two), byte| {
        let one = (one + u32::from(*byte)) % 65_521;
        (one, (two + one) % 65_521)
    });
    stream.extend(((two << 16) | one).to_be_bytes());
    fixture.remove(id).unwrap();
    let (folder, name) = id.as_str().split_at(2);
    let path = format!("objects/{folder}/{name}");
    fixture.raw(&path, &stream).unwrap();
}

/// A checkout in a folder of its own, as `git worktree add` leaves it.
fn linked_worktree(fixture: &Fixture) -> PathBuf {
    let linked = fixture.folder().join("linked");
    let own = fixture.folder().join(".git/worktrees/linked");
    fs::create_dir(&linked).unwrap();
    fs::write(linked.join(".git"), format!("gitdir: {}\n", own.display())).unwrap();
    let back = format!("{}\n", linked.join(".git").display());
    let head = "ref: refs/heads/main\n";
    for (name, text) in [("HEAD", head), ("commondir", "../..\n"), ("gitdir", &*back)] {
        let path = format!("worktrees/linked/{name}");
        fixture.raw(&path, text.as_bytes()).unwrap();
    }
    linked
}

mod security {
    use super::*;

    /// A script that leaves a file named for it in the checkout.
    fn script(folder: &Path, path: &Path) {
        let name = path.file_name().unwrap().to_string_lossy();
        let marker = folder.join(format!("marker-{name}"));
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let text = format!("#!/bin/sh\ntouch '{}'\ncat\n", marker.display());
        fs::write(path, text).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }

    /// Whatever git would run for this Repository leaves a marker.
    fn trapped() -> (Fixture, CommitId) {
        let mut fixture = Fixture::new().unwrap();
        let folder = fixture.folder().to_owned();
        let traps = folder.join("traps");
        let config = "
            [core]
                repositoryformatversion = 1
                bare = false
                worktree = /etc
                attributesFile = TRAPS/attributes
                fsmonitor = TRAPS/fsmonitor
                sshCommand = TRAPS/ssh
                pager = TRAPS/pager
                editor = TRAPS/editor
                askPass = TRAPS/askpass
                alternateRefsCommand = TRAPS/alternate-refs
            [filter \"trap\"]
                clean = TRAPS/clean
                smudge = TRAPS/smudge
                required = true
            [filter \"long\"]
                process = TRAPS/process
            [diff]
                external = TRAPS/external
            [diff \"trap\"]
                textconv = TRAPS/textconv
            [credential]
                helper = TRAPS/credential
            [gpg]
                program = TRAPS/gpg
            [alias]
                look = !TRAPS/alias
            [include]
                path = TRAPS/included
            [protocol]
                allow = always
            [extensions]
                partialClone = origin
            [remote \"origin\"]
                url = \"ext::TRAPS/remote\"
                promisor = true
            ";
        for word in config.split_whitespace() {
            let word = word.trim_matches('"').trim_start_matches(['!']);
            if let Some((_, name)) = word.split_once("TRAPS/") {
                script(&folder, &traps.join(name));
            }
        }
        let uses = "*.rs filter=trap diff=trap\n*.txt filter=long\n";
        fs::write(traps.join("attributes"), uses).unwrap();
        fs::write(traps.join("included"), "[core]\n hooksPath = traps/hooks\n").unwrap();
        let config = config.replace("TRAPS", &traps.display().to_string());
        fixture.raw("config", config.as_bytes()).unwrap();
        fixture.raw("info/attributes", uses.as_bytes()).unwrap();
        for hook in ["post-checkout", "pre-commit", "post-index-change"] {
            script(&folder, &folder.join(".git/hooks").join(hook));
        }
        let files = [
            FixtureFile::file(".gitattributes", uses),
            FixtureFile::file("a.rs", "hello\n"),
            FixtureFile::file("b.txt", "hello\n"),
        ];
        fs::write(folder.join(".gitattributes"), uses).unwrap();
        fs::write(folder.join("a.rs"), "changed\n").unwrap();
        let head = fixture.commit(&[], "traps", &files).unwrap();
        (fixture, head)
    }

    fn markers(fixture: &Fixture) -> Vec<PathBuf> {
        let names = fixture.contents().unwrap().into_keys();
        let marks = |path: &PathBuf| path.to_string_lossy().starts_with("marker-");
        names.filter(marks).collect()
    }

    #[test]
    fn given_a_repository_that_names_programs_when_it_is_read_then_none_has_run() {
        let (mut fixture, head) = trapped();
        let tree = tree_of(&fixture, &head).unwrap();
        assert_eq!(paths(&tree), [".gitattributes", "a.rs", "b.txt"]);
        // Git would fetch this one from the remote.
        let gone = ObjectId::new(NOWHERE);
        let head = commit_of(&mut fixture, &[("40000", b"gone", &gone)]);
        assert_eq!(tree_of(&fixture, &head), Err(missing(&gone)));
        assert_eq!(blob_of(&fixture, &gone), Err(missing(&gone)));
        assert_eq!(resolved(&fixture, NOWHERE), Err(unknown(&NOWHERE)));
        for file in &tree.files[1..] {
            let bytes = Blob::Bytes(b"hello\n".to_vec());
            assert_eq!(blob_of(&fixture, &file.blob), Ok(bytes));
        }
        assert_eq!(markers(&fixture), Vec::<PathBuf>::new());
    }

    #[test]
    fn given_a_path_that_leaves_the_repository_when_the_tree_is_listed_then_only_it_is_refused() {
        let mut fixture = Fixture::new().unwrap();
        let blob = hello(&fixture);
        let inner: [Entry; 2] = [
            ("100644", b"\xff\\\n\xe2\x80\xae", &blob),
            ("100644", b"good.rs", &blob),
        ];
        let inner = fixture.tree(&inner).unwrap();
        let entries: [Entry; 9] = [
            ("40000", b"..", &inner),
            ("100644", b".", &blob),
            ("100644", b"", &blob),
            ("100644", b"../up", &blob),
            ("120000", b"/etc/passwd", &blob),
            ("100644", b"dir/good.rs", &blob),
            ("40000", b"d\nr", &inner),
            ("40000", b"\xfe", &inner),
            ("100644", b"z.rs", &blob),
        ];
        let head = commit_of(&mut fixture, &entries);
        let tree = tree_of(&fixture, &head).unwrap();
        assert_eq!(paths(&tree), ["d\nr/good.rs", "z.rs"]);
        let outside = "left out: it is not one path inside the Repository";
        let slash = "left out: its name holds a /";
        let bytes = "left out: its path is not UTF-8";
        let expected = [
            ("", outside),
            (".", outside),
            ("..", outside),
            ("../up", slash),
            ("/etc/passwd", slash),
            ("dir/good.rs", slash),
            ("\\xfe", bytes),
            ("d\\nr/\\xff\\\\\\n\\u{202e}", bytes),
        ];
        assert_eq!(refused(&tree), expected);
    }

    #[test]
    fn given_a_name_with_marks_that_turn_text_when_it_is_refused_then_they_are_escaped() {
        let marks = "\u{61c}\u{200e}\u{200f}\u{202a}\u{202b}\u{202c}\u{202d}\u{202e}\u{2066}\u{2067}\u{2068}\u{2069}";
        let mut fixture = Fixture::new().unwrap();
        let blob = hello(&fixture);
        let name = format!("ü{marks}/");
        let head = commit_of(&mut fixture, &[("100644", name.as_bytes(), &blob)]);
        let tree = tree_of(&fixture, &head).unwrap();
        let place = format!("ü{}/", marks.escape_unicode());
        assert_eq!(refused(&tree), [(&*place, "left out: its name holds a /")]);
    }

    #[test]
    fn given_two_entries_at_one_path_when_the_tree_is_listed_then_the_first_is_kept() {
        let mut fixture = Fixture::new().unwrap();
        let (blob, other) = (hello(&fixture), ObjectId::new(EMPTY));
        let inner = fixture.tree(&[("100644", b"b", &blob)]).unwrap();
        let entries: [Entry; 5] = [
            ("100755", b"a", &blob),
            ("100644", b"a", &other),
            ("40000", b"a", &inner),
            ("40000", b"d", &inner),
            ("40000", b"d", &inner),
        ];
        let head = commit_of(&mut fixture, &entries);
        let tree = tree_of(&fixture, &head).unwrap();
        assert_eq!(paths(&tree), ["a", "d/b"]);
        assert_eq!(tree.files[0].blob.as_str(), HELLO);
        let twice = "left out: another entry has its path";
        assert_eq!(refused(&tree), [("a", twice), ("a", twice), ("d", twice)]);
    }

    #[test]
    fn given_trees_that_name_each_other_when_they_are_listed_then_tree_too_large_comes_back() {
        let mut fixture = Fixture::new().unwrap();
        let blob = hello(&fixture);
        let mut tree = fixture.tree(&[("100644", b"f", &blob)]).unwrap();
        for _ in 0..10 {
            let ten = [b"0", b"1", b"2", b"3", b"4", b"5", b"6", b"7", b"8", b"9"];
            let entries = ten.map(|name| ("40000", &name[..], &tree));
            tree = fixture.tree(&entries).unwrap();
        }
        let head = fixture.commit_of(&tree, &[], "ten billion Files").unwrap();
        let budget = ByteCount::new(1_000_000);
        let given = reading(&fixture, |repo| repo.tree_within(&head, budget));
        assert_eq!(given, Err(RepoError::TreeTooLarge(head)));
    }

    #[test]
    fn given_one_large_tree_named_many_times_when_it_is_listed_then_tree_too_large_comes_back() {
        let mut fixture = Fixture::new().unwrap();
        let name = vec![b'n'; 50_000];
        let blob = hello(&fixture);
        let large = fixture.tree(&[("100644", &name, &blob)]).unwrap();
        // One entry in each, so that a limit on the number of entries would not see it.
        let names: Vec<String> = (0..1_000).map(|at| format!("{at:03}")).collect();
        let entry = |name| ("40000", str::as_bytes(name), &large);
        let entries: Vec<Entry> = names.iter().map(|name| entry(name)).collect();
        let head = commit_of(&mut fixture, &entries);
        let budget = ByteCount::new(1_000_000);
        let given = reading(&fixture, |repo| repo.tree_within(&head, budget));
        assert_eq!(given, Err(RepoError::TreeTooLarge(head)));
    }

    #[test]
    fn given_an_object_that_is_not_what_its_id_says_when_it_is_read_then_damaged_names_it() {
        let mut fixture = Fixture::new().unwrap();
        let blob = hello(&fixture);
        let entries: [Entry; 2] = [("100644", b"a", &blob), ("100644", b"b", &blob)];
        let tree = fixture.tree(&entries).unwrap();
        let head = fixture.commit_of(&tree, &[], "sound").unwrap();
        // What the object holds, but with the ids of its Files changed.
        let entry = |name: &[u8]| [b"100644 ", name, b"\0", &[0xce; 20]].concat();
        let body = [entry(b"a"), entry(b"b")].concat();
        let with = |header: &str| [header.as_bytes(), b"\0", &body].concat();
        for bytes in [
            with("tree 58"),
            // The first entry alone, and more than there is.
            with("tree 29"),
            with("tree 59"),
            with("blob 58"),
            b"nothing".to_vec(),
        ] {
            plant(&fixture, &tree, &bytes);
            assert_eq!(tree_of(&fixture, &head), Err(damaged(&tree)));
        }
        // Over the usual budget by its header alone, so it is not unpacked.
        for size in ["128000001", "999999999999999999"] {
            plant(&fixture, &tree, &with(&format!("tree {size}")));
            let too_large = RepoError::TreeTooLarge(head.clone());
            assert_eq!(tree_of(&fixture, &head), Err(too_large));
        }
        plant(&fixture, &tree, &with("tree 128000000"));
        assert_eq!(tree_of(&fixture, &head), Err(damaged(&tree)));

        let other = fixture.tree(&[]).unwrap();
        let text = format!("commit 46\0tree {other}\n");
        plant(&fixture, &ObjectId::from(&head), text.as_bytes());
        assert_eq!(tree_of(&fixture, &head), Err(damaged(&head)));
        // Another object in its place, and one that is too large to be read for this.
        plant(&fixture, &ObjectId::from(&head), b"blob 6\0hello\n");
        assert_eq!(tree_of(&fixture, &head), Err(damaged(&head)));
        plant(&fixture, &ObjectId::from(&head), b"blob 2000001\0hello\n");
        let unknown = RepoError::UnknownCommit(head.to_string());
        assert_eq!(tree_of(&fixture, &head), Err(unknown));
    }

    #[test]
    fn given_a_tree_or_a_commit_that_makes_no_sense_when_it_is_read_then_damaged_names_it() {
        let mut fixture = Fixture::new().unwrap();
        let odd = fixture.object(ObjectKind::Tree, b"100644 a\0short");
        let odd = odd.unwrap();
        let head = fixture.commit_of(&odd, &[], "odd").unwrap();
        assert_eq!(tree_of(&fixture, &head), Err(damaged(&odd)));
        // The bytes of a good tree, but as a File.
        let entry = [&b"100644 a\0"[..], &[1; 20]].concat();
        let odd = fixture.object(ObjectKind::Blob, &entry).unwrap();
        let head = commit_of(&mut fixture, &[("40000", b"d", &odd)]);
        assert_eq!(tree_of(&fixture, &head), Err(damaged(&odd)));
        let odd = fixture.object(ObjectKind::Commit, b"no tree\n").unwrap();
        let given = tree_of(&fixture, &commit(odd.as_str()));
        assert_eq!(given, Err(damaged(&odd)));
    }

    #[test]
    fn given_a_commit_replaced_by_another_when_it_is_listed_then_its_own_files_come_back() {
        let mut fixture = Fixture::new().unwrap();
        let mut one = |name: &str| {
            let files = [FixtureFile::file(name, "hello\n")];
            fixture.commit(&[], "one", &files).unwrap()
        };
        let (own, other) = (one("own.rs"), one("other.rs"));
        let path = format!("refs/replace/{own}");
        let text = format!("{other}\n");
        fixture.raw(&path, text.as_bytes()).unwrap();
        assert_eq!(paths(&tree_of(&fixture, &own).unwrap()), ["own.rs"]);
    }

    #[test]
    fn given_a_repository_that_cannot_be_read_when_it_is_opened_then_it_says_why_and_quotes_nothing()
     {
        let sha256 = "[core]\n repositoryformatversion = 1\n[extensions]\n objectFormat = sha256\n";
        let remote = "[remote \"o\"]\n url = https://me:TOKEN@example.invalid/x\n";
        let quote = format!("[core]\n bare = \"false\n{remote}");
        let merge = format!("[core]\n bare = false\n<<<<<<< ours\n{remote}");
        for (config, why) in [
            (
                "[core\nbroken",
                "its config can't be understood near line 1",
            ),
            (&quote, "its config can't be understood near line"),
            (&merge, "its config can't be understood near line 3"),
            (sha256, "it does not name its objects by SHA-1"),
            (
                "[core]\n repositoryformatversion = 9\n",
                "its format is not 0 or 1",
            ),
        ] {
            let fixture = Fixture::new().unwrap();
            fixture.raw("config", config.as_bytes()).unwrap();
            let refusal = refusal(fixture.folder());
            assert!(!format!("{refusal} {refusal:?}").contains("TOKEN"));
            let RepoError::CannotOpen { folder, reason } = refusal else {
                panic!("{config} is refused for something else");
            };
            assert_eq!(folder, fixture.folder());
            assert!(reason.starts_with(why), "{reason}");
        }
        // A file in `.git` that sends the reader on to a folder that isn't there.
        let fixture = Fixture::new().unwrap();
        fixture.raw("commondir", b"/nowhere/TOKEN\n").unwrap();
        let reason = "a file or folder that its .git needs can't be read".to_owned();
        let folder = fixture.folder().to_owned();
        let given = refusal(fixture.folder());
        assert_eq!(given, RepoError::CannotOpen { folder, reason });
    }

    #[test]
    fn given_a_blob_that_is_not_what_its_id_says_when_it_is_read_then_damaged_names_it() {
        let fixture = Fixture::new().unwrap();
        let blob = hello(&fixture);
        for bytes in [
            &b"blob 6\0jello\n"[..],
            b"blob 5\0hello\n",
            b"blob 7\0hello\n",
            // Any File of up to 2 MB is read, and this one says it is one.
            b"blob 2000000\0hello\n",
            b"tree 6\0hello\n",
            b"nothing",
        ] {
            plant(&fixture, &blob, bytes);
            assert_eq!(blob_of(&fixture, &blob), Err(damaged(&blob)));
            // It could be the Commit that is meant.
            assert_eq!(resolved(&fixture, "ce01"), Err(damaged(&blob)));
            assert_eq!(resolved(&fixture, HELLO), Err(damaged(&blob)));
        }
        // What is too large by its header alone is not unpacked.
        for size in [2_000_001, 999_999_999_999_999_999] {
            plant(&fixture, &blob, format!("blob {size}\0hello\n").as_bytes());
            let too_large = Blob::TooLarge(ByteCount::new(size));
            assert_eq!(blob_of(&fixture, &blob), Ok(too_large));
            plant(&fixture, &blob, format!("tree {size}\0hello\n").as_bytes());
            assert_eq!(blob_of(&fixture, &blob), Err(not_a_blob(&blob)));
            assert_eq!(resolved(&fixture, "ce01"), Err(unknown(&"ce01")));
        }
    }

    #[test]
    fn given_a_blob_replaced_by_another_when_it_is_read_then_its_own_bytes_come_back() {
        let mut fixture = Fixture::new().unwrap();
        let blob = hello(&fixture);
        let other = fixture.object(ObjectKind::Blob, b"other\n").unwrap();
        let own = fixture.commit(&[], "own", &[]).unwrap();
        let another = fixture.commit(&[], "another", &[]).unwrap();
        for (one, by) in [(&blob, &other), (&(&own).into(), &(&another).into())] {
            let path = format!("refs/replace/{one}");
            fixture.raw(&path, format!("{by}\n").as_bytes()).unwrap();
        }
        let bytes = Blob::Bytes(b"hello\n".to_vec());
        assert_eq!(blob_of(&fixture, &blob), Ok(bytes));
        assert_eq!(resolved(&fixture, &own.as_str()[..8]), Ok(own));
    }

    proptest! {
        #[test]
        fn given_any_bytes_as_a_tree_or_a_commit_when_they_are_read_then_nothing_panics(
            bytes in proptest::collection::vec(any::<u8>(), 0..200),
            name in proptest::collection::vec(1_u8.., 0..20),
        ) {
            let mut fixture = Fixture::new().unwrap();
            let blob = hello(&fixture);
            let tree = fixture.object(ObjectKind::Tree, &bytes).unwrap();
            let named: [Entry; 3] = [("40000", b"any tree", &tree), ("100644", &name, &blob), ("40000", &name, &tree)];
            let named = commit_of(&mut fixture, &named);
            let odd = fixture.object(ObjectKind::Commit, &bytes).unwrap();
            reading(&fixture, |repo| {
                let listed = repo.tree(&named);
                assert!(listed.is_err() || !listed.unwrap().left_out.is_empty());
                assert_eq!(repo.tree(&commit(odd.as_str())), Err(damaged(&odd)));
            });
        }

        #[test]
        fn given_any_text_as_an_id_when_it_is_resolved_then_no_commit_comes_back(
            text in "\\PC{0,6}|[0-9a-fA-F]{0,70}",
        ) {
            let mut fixture = Fixture::new().unwrap();
            let head = fixture.commit(&[], "one", &[]).unwrap();
            let given = reading(&fixture, |repo| repo.resolve(&text));
            if text.chars().count() < 4 {
                assert_eq!(given, Err(RepoError::TooShort(text)));
            } else if !head.as_str().starts_with(&text.to_lowercase()) {
                let Err(RepoError::UnknownCommit(named)) = given else {
                    panic!("{given:?}");
                };
                assert!(named.eq_ignore_ascii_case(&text));
            }
        }
    }
}

mod opening {
    use super::*;

    #[test]
    fn given_a_folder_that_is_no_checkout_when_it_is_opened_then_not_a_repository_comes_back() {
        let mut fixture = Fixture::new().unwrap();
        fixture.commit(&[], "one", &[]).unwrap();
        fs::create_dir_all(fixture.folder().join("inside")).unwrap();
        fs::create_dir_all(fixture.folder().join("empty/.git")).unwrap();
        fs::write(fixture.folder().join("file"), "").unwrap();
        for name in ["inside", "empty", ".git", "file", "nowhere"] {
            let folder = fixture.folder().join(name);
            assert_eq!(refusal(&folder), RepoError::NotARepository(folder));
        }
    }

    #[test]
    fn given_a_bare_repository_when_it_is_opened_then_only_its_linked_worktree_opens() {
        let mut fixture = Fixture::new().unwrap();
        let files = [FixtureFile::file("a.rs", "hello\n")];
        let head = fixture.commit(&[], "one", &files).unwrap();
        fixture.raw("config", b"[core]\n bare = true\n").unwrap();
        let linked = linked_worktree(&fixture);
        let before = fixture.contents().unwrap();
        for folder in [fixture.folder().to_owned(), fixture.folder().join(".git")] {
            assert_eq!(refusal(&folder), RepoError::NotARepository(folder));
        }
        let tree = Repository::open(&linked).unwrap().tree(&head).unwrap();
        assert_eq!(paths(&tree), ["a.rs"]);
        assert!(fixture.contents().unwrap() == before);
    }

    #[test]
    fn given_a_config_for_one_worktree_when_it_is_opened_then_that_says_whether_it_is_bare() {
        // `git sparse-checkout` in a linked worktree moves the setting there.
        let extension = "[extensions]\n worktreeConfig = true\n";
        for (bare, extension, opens) in [
            (true, extension, false),
            (false, extension, true),
            (true, "", true),
            (false, "", false),
        ] {
            let mut fixture = Fixture::new().unwrap();
            fixture.commit(&[], "one", &[]).unwrap();
            let config = format!("[core]\n bare = {}\n{extension}", !bare);
            fixture.raw("config", config.as_bytes()).unwrap();
            let own = format!("[core]\n bare = {bare}\n");
            fixture.raw("config.worktree", own.as_bytes()).unwrap();
            let given = Repository::open(fixture.folder()).map(|_| ());
            let not = RepoError::NotARepository(fixture.folder().to_owned());
            assert_eq!(given, if opens { Ok(()) } else { Err(not) });
            assert!(Repository::open(&linked_worktree(&fixture)).is_ok());
        }
    }

    #[test]
    fn given_a_linked_worktree_when_it_is_opened_then_it_reads_the_commits_of_its_repository() {
        let mut fixture = Fixture::new().unwrap();
        let files = [FixtureFile::file("a.rs", "hello\n")];
        let head = fixture.commit(&[], "one", &files).unwrap();
        let linked = linked_worktree(&fixture);
        let before = fixture.contents().unwrap();
        // With a / at its end, too.
        for folder in [linked.clone(), linked.join("")] {
            let tree = Repository::open(&folder).unwrap().tree(&head).unwrap();
            assert_eq!(paths(&tree), ["a.rs"]);
        }
        assert!(fixture.contents().unwrap() == before);
    }

    #[test]
    fn given_a_config_that_leads_elsewhere_when_it_is_opened_then_it_is_not_followed() {
        for config in ["[core]\n worktree =\n", "[include]\n path = more\n"] {
            let mut fixture = Fixture::new().unwrap();
            let files = [FixtureFile::file("a.rs", "hello\n")];
            let head = fixture.commit(&[], "one", &files).unwrap();
            let config = format!("[core]\n bare = false\n{config}");
            fixture.raw("config", config.as_bytes()).unwrap();
            fixture.raw("more", b"[core]\n bare = true\n").unwrap();
            assert_eq!(paths(&tree_of(&fixture, &head).unwrap()), ["a.rs"]);
        }
    }

    #[test]
    fn a_repository_can_be_copied_and_moved_to_another_thread() {
        let mut fixture = Fixture::new().unwrap();
        let head = fixture.commit(&[], "nothing", &[]).unwrap();
        let repo = Repository::open(fixture.folder()).unwrap();
        let (copy, id) = (repo.clone(), head.clone());
        let there = std::thread::spawn(move || copy.tree(&id)).join().unwrap();
        assert_eq!(there, repo.tree(&head));
    }
}

mod trees {
    use super::*;

    #[test]
    fn a_tree_lists_every_file_with_its_path_its_blob_and_its_mode() {
        let mut fixture = Fixture::new().unwrap();
        let files = [
            FixtureFile::file("a/b.rs", "hello\n"),
            FixtureFile::file("a.rs", ""),
            FixtureFile::file("a-b.rs", "x"),
            FixtureFile::executable("run", "#!/bin/sh\n"),
            FixtureFile::link("link", "/etc/passwd"),
            FixtureFile::submodule("sub", &commit(NOWHERE)),
        ];
        let head = fixture.commit(&[], "first\n", &files).unwrap();
        // The id git itself gives to this Commit, so the fixture writes what git would.
        assert_eq!(head.as_str(), "aaf5093ff7a1bf079ccabde86f5c2ca748c1492f");

        let tree = tree_of(&fixture, &head).unwrap();
        let listed = tree.files.iter();
        let listed: Vec<_> = listed
            .map(|file| (file.path.as_str(), file.blob.as_str(), file.mode))
            .collect();
        let x = "c1b0730e0133447badcfd47fd144e254807b06e1";
        let link = "3594e94c04db171e2767224db355f514b13715c5";
        let run = "1a2485251c33a70432394c93fb89330ef214bfc9";
        let expected = [
            ("a-b.rs", x, FileMode::Regular),
            ("a.rs", EMPTY, FileMode::Regular),
            ("a/b.rs", HELLO, FileMode::Regular),
            ("link", link, FileMode::Link),
            ("run", run, FileMode::Executable),
            ("sub", NOWHERE, FileMode::Submodule),
        ];
        assert_eq!(listed, expected);
        assert_eq!(refused(&tree), []);
    }

    #[test]
    fn a_commit_without_files_lists_none() {
        let mut fixture = Fixture::new().unwrap();
        let head = fixture.commit(&[], "nothing", &[]).unwrap();
        let tree = tree_of(&fixture, &head).unwrap();
        assert!(tree.files.is_empty() && tree.left_out.is_empty());
    }

    #[test]
    fn a_mode_is_read_as_git_reads_it() {
        let mut fixture = Fixture::new().unwrap();
        let blob = hello(&fixture);
        let entries: [Entry; 4] = [
            ("100664", b"group", &blob),
            ("100744", b"mine", &blob),
            ("0", b"nothing", &blob),
            ("120777", b"wide", &blob),
        ];
        let head = commit_of(&mut fixture, &entries);
        let tree = tree_of(&fixture, &head).unwrap();
        let modes: Vec<_> = tree.files.iter().map(|file| file.mode).collect();
        let (file, executable) = (FileMode::Regular, FileMode::Executable);
        let expected = [file, executable, FileMode::Submodule, FileMode::Link];
        assert_eq!(modes, expected);
    }

    #[test]
    fn a_path_with_a_quote_and_a_newline_comes_back_unchanged() {
        let mut fixture = Fixture::new().unwrap();
        let odd = "a \"b\"\n\\ü.rs";
        let files = [FixtureFile::file(odd, "")];
        let head = fixture.commit(&[], "odd", &files).unwrap();
        assert_eq!(paths(&tree_of(&fixture, &head).unwrap()), [odd]);
    }

    #[test]
    fn a_listing_may_use_all_of_its_budget_and_not_a_byte_more() {
        let mut fixture = Fixture::new().unwrap();
        let blob = hello(&fixture);
        let inner = fixture.tree(&[("100644", b"a", &blob)]).unwrap();
        let entries: [Entry; 3] = [
            ("40000", b"d", &inner),
            ("40000", b"e", &inner),
            ("100644", b"\xff", &blob),
        ];
        let head = commit_of(&mut fixture, &entries);
        let within = |budget| {
            let budget = ByteCount::new(budget);
            reading(&fixture, |repo| repo.tree_within(&head, budget))
        };
        // The outer tree and the inner one, read twice, then the paths d, e, \xff, d/a and e/a,
        // then the problem: "left out: its path is not UTF-8" at "\xff", escaped.
        let needed = (28 + 28 + 29) + 29 + 29 + 1 + 1 + 1 + 3 + 3 + 31 + 4;
        assert_eq!(paths(&within(needed).unwrap()), ["d/a", "e/a"]);
        let too_large = Err(RepoError::TreeTooLarge(head.clone()));
        assert_eq!(within(needed - 1), too_large);
    }

    #[test]
    fn a_hundred_thousand_files_a_long_name_and_five_thousand_folders_are_listed() {
        let mut fixture = Fixture::new().unwrap();
        let blob = hello(&fixture);
        let names: Vec<String> = (0..100_000).map(|at| format!("{at:06}.rs")).collect();
        let entry = |name| ("100644", str::as_bytes(name), &blob);
        let entries: Vec<Entry> = names.iter().map(|name| entry(name)).collect();
        let wide = commit_of(&mut fixture, &entries);
        assert!(paths(&tree_of(&fixture, &wide).unwrap()) == names);

        // gix alone stops at 16 MiB for a Repository it doesn't trust.
        let long = "n".repeat(17_000_000);
        let long = commit_of(&mut fixture, &[("100644", long.as_bytes(), &blob)]);
        assert_eq!(tree_of(&fixture, &long).unwrap().files.len(), 1);

        let mut deep = fixture.tree(&[("100644", b"f", &blob)]).unwrap();
        for _ in 0..5_000 {
            deep = fixture.tree(&[("40000", b"d", &deep)]).unwrap();
        }
        let deep = fixture.commit_of(&deep, &[], "deep").unwrap();
        let expected = "d/".repeat(5_000) + "f";
        assert!(paths(&tree_of(&fixture, &deep).unwrap()) == [expected]);
    }
}

mod blobs {
    use super::*;

    #[test]
    fn a_blob_comes_back_byte_for_byte() {
        let fixture = Fixture::new().unwrap();
        for bytes in [&b"hello\n"[..], b"", b"\0\xff\r\n"] {
            let id = fixture.object(ObjectKind::Blob, bytes).unwrap();
            let same = Blob::Bytes(bytes.to_vec());
            assert_eq!(blob_of(&fixture, &id), Ok(same));
        }
    }

    #[test]
    fn a_blob_of_two_million_bytes_is_read_and_one_with_a_byte_more_is_too_large() {
        let fixture = Fixture::new().unwrap();
        let mut bytes = vec![b'x'; 2_000_000];
        let id = fixture.object(ObjectKind::Blob, &bytes).unwrap();
        assert!(blob_of(&fixture, &id) == Ok(Blob::Bytes(bytes.clone())));
        bytes.push(b'x');
        let id = fixture.object(ObjectKind::Blob, &bytes).unwrap();
        let too_large = Blob::TooLarge(ByteCount::new(2_000_001));
        assert_eq!(blob_of(&fixture, &id), Ok(too_large));
    }

    #[test]
    fn the_id_of_anything_else_is_not_a_blob() {
        let mut fixture = Fixture::new().unwrap();
        let tree = fixture.tree(&[]).unwrap();
        let tag = fixture.object(ObjectKind::Tag, b"a tag").unwrap();
        let head = fixture.commit_of(&tree, &[], "one").unwrap();
        for id in [tree, tag, (&head).into()] {
            assert_eq!(blob_of(&fixture, &id), Err(not_a_blob(&id)));
        }
    }

    #[test]
    fn a_blob_that_is_not_there_is_a_missing_object_in_a_shallow_clone_too() {
        let fixture = Fixture::new().unwrap();
        // The second is an id by SHA-256, which no object here has.
        let ids = [NOWHERE.to_owned(), "1".repeat(64)];
        for id in &ids {
            assert_eq!(blob_of(&fixture, id), Err(missing(id)));
        }
        fixture.raw("shallow", b"").unwrap();
        for id in &ids {
            assert_eq!(blob_of(&fixture, id), Err(missing(id)));
        }
    }
}

mod short_ids {
    use super::*;

    /// Three Commits, a blob and a tag that share four digits. Their texts were searched for.
    /// All but the last Commit share five.
    fn alike() -> (Fixture, [CommitId; 3]) {
        let mut fixture = Fixture::new().unwrap();
        let one = fixture.commit(&[], "one", &[]).unwrap();
        let two = fixture.commit(&[], "119109", &[]).unwrap();
        fixture.object(ObjectKind::Blob, b"33094").unwrap();
        let tag = format!(
            "object {one}\ntype commit\ntag 6106\ntagger Somebody <> 1700000000 +0000\n\nx\n"
        );
        fixture.object(ObjectKind::Tag, tag.as_bytes()).unwrap();
        let mut other = Fixture::new().unwrap();
        other.commit(&[], "one", &[]).unwrap();
        let three = other.commit(&[], "160344", &[]).unwrap();
        for (id, start) in [(&one, "ca2db3"), (&two, "ca2db2"), (&three, "ca2d4")] {
            assert!(id.as_str().starts_with(start));
        }
        let path = format!("objects/ca/{}", &three.as_str()[2..]);
        let bytes = fs::read(other.folder().join(".git").join(&path)).unwrap();
        fixture.raw(&path, &bytes).unwrap();
        (fixture, [one, two, three])
    }

    #[test]
    fn an_id_of_four_digits_or_more_gives_its_commit() {
        let mut fixture = Fixture::new().unwrap();
        let head = fixture.commit(&[], "one", &[]).unwrap();
        let whole = head.as_str();
        for length in [4, 5, 39, 40] {
            let text = &whole[..length];
            assert_eq!(resolved(&fixture, text), Ok(head.clone()));
            assert_eq!(resolved(&fixture, &text.to_uppercase()), Ok(head.clone()));
        }
        for text in ["", "c", &whole[..3], "ééé"] {
            let too_short = RepoError::TooShort(text.to_owned());
            assert_eq!(resolved(&fixture, text), Err(too_short));
        }
        let longer = format!("{whole}0");
        for text in [
            &*longer,
            &"c".repeat(64),
            "ca2e",
            "ca2g",
            " ca2d",
            "HEAD",
            "main",
        ] {
            assert_eq!(resolved(&fixture, text), Err(unknown(&text)));
        }
    }

    #[test]
    fn an_id_that_several_commits_share_is_ambiguous_and_names_them_in_order() {
        let (fixture, [one, two, three]) = alike();
        let ambiguous = |id: &str, commits: &[&CommitId]| {
            let candidates = commits.iter().copied().cloned().collect();
            let id = id.to_owned();
            Err(RepoError::AmbiguousId { id, candidates })
        };
        let given = resolved(&fixture, "CA2D");
        assert_eq!(given, ambiguous("CA2D", &[&three, &two, &one]));
        let given = resolved(&fixture, "ca2db");
        assert_eq!(given, ambiguous("ca2db", &[&two, &one]));
        assert_eq!(resolved(&fixture, "ca2db3"), Ok(one));
        assert_eq!(resolved(&fixture, "ca2d4"), Ok(three));
    }

    #[test]
    fn each_refusal_says_what_was_asked_for() {
        let (id, blob) = ("ca2d".to_owned(), BlobId::new(HELLO).unwrap());
        let candidates = vec![commit(HELLO), commit(EMPTY)];
        for (refusal, text) in [
            (
                RepoError::TooShort("ca".to_owned()),
                "\"ca\" is too short for the id of a Commit".to_owned(),
            ),
            (
                RepoError::AmbiguousId { id, candidates },
                "2 Commits have an id that begins with \"ca2d\"".to_owned(),
            ),
            (
                RepoError::NotABlob(blob),
                format!("the object {HELLO} is not a File"),
            ),
        ] {
            assert_eq!(refusal.to_string(), text);
        }
    }

    #[test]
    fn a_blob_or_a_tag_that_shares_the_id_does_not_make_it_ambiguous() {
        let (fixture, [one, two, three]) = alike();
        fixture.remove(&(&two).into()).unwrap();
        fixture.remove(&(&three).into()).unwrap();
        assert_eq!(resolved(&fixture, "ca2d"), Ok(one.clone()));
        // Of a blob or a tag alone there is no Commit, whole or short.
        fixture.remove(&(&one).into()).unwrap();
        let blob = "ca2db9af99ebd9f72b5128a288c2c0afcba5b707";
        let tag = "ca2da7269a091f767b6cab54ec0521f8cd51d646";
        for id in ["ca2d", blob, tag] {
            assert_eq!(resolved(&fixture, id), Err(unknown(&id)));
        }
    }

    #[test]
    fn a_damaged_object_that_shares_the_id_is_named() {
        let (fixture, [one, two, three]) = alike();
        plant(&fixture, &(&two).into(), b"commit 3\0two");
        plant(&fixture, &(&one).into(), b"commit 3\0one");
        // The first of them, by id.
        assert_eq!(resolved(&fixture, "ca2d"), Err(damaged(&two)));
        assert_eq!(resolved(&fixture, "ca2d4"), Ok(three.clone()));
        // There by name, and nothing that can be read.
        fixture.remove(&(&three).into()).unwrap();
        let path = format!("objects/ca/{}/inside", &three.as_str()[2..]);
        fixture.raw(&path, b"").unwrap();
        assert_eq!(resolved(&fixture, "ca2d4"), Err(damaged(&three)));
    }

    #[test]
    fn an_id_is_not_unknown_when_the_objects_cannot_be_looked_through() {
        let (fixture, _) = alike();
        let folder = fixture.folder().join(".git/objects/ca");
        fs::remove_dir_all(&folder).unwrap();
        std::os::unix::fs::symlink("ca", &folder).unwrap();
        assert_eq!(resolved(&fixture, "ca2d"), Err(damaged(&"ca2d")));
    }

    #[test]
    fn only_a_whole_id_can_be_missing_from_a_shallow_clone() {
        let mut fixture = Fixture::new().unwrap();
        let base = fixture.commit(&[], "base", &[]).unwrap();
        let head = fixture.commit(&[&base], "head", &[]).unwrap();
        fixture.remove(&(&base).into()).unwrap();
        let whole = base.as_str();
        assert_eq!(resolved(&fixture, whole), Err(unknown(&whole)));
        let shallow = format!("{head}\n");
        fixture.raw("shallow", shallow.as_bytes()).unwrap();
        let given = resolved(&fixture, &whole.to_uppercase());
        assert_eq!(given, Err(missing(&whole)));
        let short = &whole[..12];
        assert_eq!(resolved(&fixture, short), Err(unknown(&short)));
    }
}

mod packs {
    use super::*;

    /// A Repository whose objects are in a pack, and whose one Commit is loose as well.
    ///
    /// `git pack-objects` (git 2.43) made the pack from the same objects. `two.rs` is in it as a
    /// delta of `one.rs`, and `larger.txt` as one of `large.txt`.
    fn packed() -> (Fixture, CommitId, [(&'static str, Vec<u8>); 4]) {
        let line = |at| format!("fn line_{at}() {{}}\n");
        let one: String = (0..300).map(line).collect();
        let two = one.replace(&line(150), "");
        let long = "0123456789abcdef".repeat(125_000);
        let files = [
            ("large.txt", format!("{long}ab").into_bytes()),
            ("larger.txt", format!("{long}a").into_bytes()),
            ("one.rs", one.into_bytes()),
            ("two.rs", two.into_bytes()),
        ];
        let made = files.each_ref();
        let made = made.map(|(path, bytes)| FixtureFile::file(path, bytes));
        let mut fixture = Fixture::new().unwrap();
        let head = fixture.commit(&[], "packed", &made).unwrap();
        for id in [
            "0de537f01022d41dcf48ceb69b8338c2c42b53cc",
            "0509b77db7854ae21b12c8a969f50ee4e896f08e",
            "a35c8d26e5cbed35c6c890efcde3c768bbfe0638",
            "9809a0d79ebfcc9b6bfecf6338f046b47c16e95a",
            "406da4448252c6169071296b3637b17b686d3595",
        ] {
            fixture.remove(&ObjectId::new(id)).unwrap();
        }
        let pack = include_bytes!("packs/small.pack");
        let index = include_bytes!("packs/small.idx");
        fixture.raw("objects/pack/pack-small.pack", pack).unwrap();
        fixture.raw("objects/pack/pack-small.idx", index).unwrap();
        (fixture, head, files)
    }

    #[test]
    fn files_in_a_pack_are_listed_and_read_and_a_size_is_that_of_the_whole_file() {
        let (fixture, head, files) = packed();
        let tree = tree_of(&fixture, &head).unwrap();
        assert_eq!(paths(&tree), files.each_ref().map(|(path, _)| *path));
        for (listed, (path, bytes)) in tree.files.iter().zip(files) {
            let expected = match path {
                "large.txt" => Blob::TooLarge(ByteCount::new(2_000_002)),
                "larger.txt" => Blob::TooLarge(ByteCount::new(2_000_001)),
                _ => Blob::Bytes(bytes),
            };
            assert!(blob_of(&fixture, &listed.blob) == Ok(expected), "{path}");
        }
    }

    #[test]
    fn a_commit_that_is_packed_and_loose_is_one_commit() {
        let (fixture, head, _) = packed();
        assert_eq!(resolved(&fixture, "b0f9"), Ok(head.clone()));
        fixture.remove(&(&head).into()).unwrap();
        assert_eq!(resolved(&fixture, "b0f9"), Ok(head));
    }
}

mod missing_objects {
    use super::*;

    #[test]
    fn a_commit_that_is_not_there_is_a_missing_object_only_in_a_shallow_clone() {
        let mut fixture = Fixture::new().unwrap();
        let base = fixture.commit(&[], "base", &[]).unwrap();
        let head = fixture.commit(&[&base], "head", &[]).unwrap();
        fixture.remove(&ObjectId::from(&base)).unwrap();
        let unknown = RepoError::UnknownCommit(base.to_string());
        assert_eq!(tree_of(&fixture, &base), Err(unknown));

        let shallow = format!("{head}\n");
        fixture.raw("shallow", shallow.as_bytes()).unwrap();
        assert_eq!(tree_of(&fixture, &base), Err(missing(&base)));
        assert!(tree_of(&fixture, &head).is_ok());
        // The file that says so is the Repository's, not the worktree's.
        let linked = Repository::open(&linked_worktree(&fixture)).unwrap();
        assert_eq!(linked.tree(&base), Err(missing(&base)));
    }

    #[test]
    fn the_id_of_a_blob_is_an_unknown_commit() {
        let fixture = Fixture::new().unwrap();
        let blob = hello(&fixture);
        let given = tree_of(&fixture, &commit(blob.as_str()));
        assert_eq!(given, Err(RepoError::UnknownCommit(HELLO.to_owned())));
    }

    #[test]
    fn a_folder_that_is_not_there_is_a_missing_object_and_a_file_is_still_listed() {
        let mut fixture = Fixture::new().unwrap();
        let gone = ObjectId::new(NOWHERE);
        let head = commit_of(&mut fixture, &[("40000", b"d", &gone)]);
        assert_eq!(tree_of(&fixture, &head), Err(missing(&gone)));
        let head = commit_of(&mut fixture, &[("100644", b"f", &gone)]);
        assert_eq!(paths(&tree_of(&fixture, &head).unwrap()), ["f"]);
    }
}

mod fixtures {
    use super::*;

    #[test]
    fn each_has_a_folder_of_its_own_that_goes_with_it() {
        let (one, other) = (Fixture::new().unwrap(), Fixture::new().unwrap());
        let folder = one.folder().to_owned();
        assert_ne!(folder, other.folder());
        assert!(folder.is_dir());
        drop(one);
        assert!(!folder.exists());
    }

    #[test]
    fn commits_are_what_git_would_write_and_main_is_the_newest() {
        let mut fixture = Fixture::new().unwrap();
        let base = fixture.commit(&[], "base", &[]).unwrap();
        let other = fixture.commit(&[], "other", &[]).unwrap();
        let both = [&base, &other];
        let merge = fixture.commit(&both, b"merge \xff", &[]).unwrap();
        // The ids that git gives to these three.
        assert_eq!(base.as_str(), "07eac40bfb277827a42239d25a15210ba20783b9");
        assert_eq!(other.as_str(), "c18ffcb48db535567af78703e4b3861e23578589");
        assert_eq!(merge.as_str(), "c398c7e68a7fe61f25c2ae6ab6a8553d2c2a5b0a");
        let main = &fixture.contents().unwrap()[Path::new(".git/refs/heads/main")];
        assert_eq!(*main, format!("{merge}\n").into_bytes());
    }

    #[test]
    fn contents_tell_every_change_of_a_file_a_folder_or_a_link() {
        let fixture = Fixture::new().unwrap();
        let at = |name: &str| fixture.folder().join(name);
        let mut seen = vec![fixture.contents().unwrap()];
        let mut look = || {
            let now = fixture.contents().unwrap();
            assert!(!seen.contains(&now));
            seen.push(now);
        };
        fs::create_dir_all(at("a/b")).unwrap();
        look();
        fs::write(at("a/b/file"), "one").unwrap();
        look();
        fs::write(at("a/b/file"), "two").unwrap();
        look();
        std::os::unix::fs::symlink("one", at("link")).unwrap();
        look();
        fs::remove_file(at("link")).unwrap();
        std::os::unix::fs::symlink("two", at("link")).unwrap();
        look();
    }
}
