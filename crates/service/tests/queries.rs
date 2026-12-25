//! What the window and the Narrator read from the open Repository and Pull request.
#![cfg(test)]
#![cfg(feature = "fixtures")]

use std::fs;
use std::num::NonZeroU64;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::thread;
use std::time::Duration;

use git::fixtures::Fixture;
use service::api::commands::OpenPullRequestError;
use service::api::queries::CommitsError;
use service::api::{CommitError, CommitId, PullRequestNumber, RepoError, Service};
use service::fixtures::PullRequestFixture;
use service::folder::DataFolder;
use service::open::open_pull_request;

/// A folder of the test's own, removed with it.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        loop {
            let name = format!("orrery-q{}", NEXT.fetch_add(1, Ordering::Relaxed));
            let path = std::env::temp_dir().join(name);
            match fs::create_dir(&path) {
                // An earlier run that was stopped may have left this one.
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                made => {
                    made.unwrap();
                    return Self(path.canonicalize().unwrap());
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

/// A service with a data folder of its own.
struct World {
    service: Service,
    _folder: Folder,
}

impl World {
    fn new() -> Self {
        let folder = Folder::new();
        let data = DataFolder::at(&folder.0).unwrap();
        Self {
            service: Service::new(data, || ()),
            _folder: folder,
        }
    }

    /// With this Repository open.
    fn on(repository: &Fixture) -> Self {
        let world = Self::new();
        world.service.open_repository(repository.folder()).unwrap();
        world
    }

    /// The title and the number of each Commit on a page of the history.
    fn page(&self, after: Option<&CommitId>) -> Vec<(String, Option<u64>)> {
        let page = self.service.history(after).unwrap();
        let entries = page.iter().map(|entry| {
            let number = entry.number.map(PullRequestNumber::get);
            (entry.title.as_str().to_owned(), number)
        });
        entries.collect()
    }
}

/// A history of this many Commits, `c1 (#1)` and on, and their ids, the oldest first.
fn line_of(count: u64) -> (Fixture, Vec<CommitId>) {
    let mut fixture = Fixture::new().unwrap();
    let mut ids: Vec<CommitId> = Vec::new();
    for at in 1..=count {
        let parents: Vec<_> = ids.last().into_iter().collect();
        let id = fixture.commit(&parents, format!("c{at} (#{at})"), &[]);
        ids.push(id.unwrap());
    }
    (fixture, ids)
}

/// Does this while the opening of the head is held back in the middle, and lets it end.
fn while_held_back(fixture: &PullRequestFixture, held: &CommitId, look: impl FnOnce(&Service)) {
    const LIMIT: Duration = Duration::from_secs(60);
    let folder = Folder::new();
    let (reached, is_reached) = channel();
    let (let_go, is_let_go) = channel();
    let is_let_go = Mutex::new(is_let_go);
    let wanted = held.clone();
    let service = Service::with_opening(
        DataFolder::at(&folder.0).unwrap(),
        || (),
        move |checkout, head, data| {
            if *head == wanted {
                reached.send(()).unwrap();
                is_let_go.lock().unwrap().recv_timeout(LIMIT).unwrap();
            }
            open_pull_request(checkout, head, data)
        },
    );
    service
        .open_repository(fixture.repository.folder())
        .unwrap();
    service.open_pull_request(&fixture.head).unwrap();
    thread::scope(|scope| {
        // Dropped if `look` fails, so that the other thread ends.
        let let_go: Sender<()> = let_go;
        let running = scope.spawn(|| service.open_pull_request(held));
        is_reached.recv_timeout(LIMIT).unwrap();
        look(&service);
        assert!(!running.is_finished());
        let_go.send(()).unwrap();
        let opened: Result<_, OpenPullRequestError> = running.join().unwrap();
        assert_eq!(&opened.unwrap().id().head, held);
    });
}

mod security {
    use super::*;

    #[test]
    fn given_every_query_answered_and_refused_then_nothing_in_the_repository_has_changed() {
        let (fixture, ids) = line_of(3);
        let before = fixture.contents().unwrap();
        let world = World::on(&fixture);
        world.service.history(None).unwrap();
        world.service.history(Some(&ids[1])).unwrap();
        for text in [ids[0].as_str(), "#2"] {
            world.service.find_commit(text).unwrap();
        }
        for text in ["#9", "#x", "12"] {
            world.service.find_commit(text).unwrap_err();
        }
        assert!(fixture.contents().unwrap() == before);
    }
}

mod history {
    use super::*;

    #[test]
    fn commits_are_listed_thirty_at_a_time_newest_first_with_titles_and_numbers() {
        let (fixture, ids) = line_of(31);
        let world = World::on(&fixture);
        let expected = |at: u64| (format!("c{at}"), Some(at));
        let newest: Vec<_> = (2..=31).rev().map(expected).collect();
        assert_eq!(world.page(None), newest);
        let entries = world.service.history(None).unwrap();
        let listed: Vec<_> = entries.iter().map(|entry| &entry.id).collect();
        assert_eq!(listed, ids[1..].iter().rev().collect::<Vec<_>>());
        assert_eq!(world.page(Some(&ids[1])), [expected(1)]);
        assert_eq!(world.page(Some(&ids[0])), []);
    }

    #[test]
    fn a_repository_with_no_commit_gives_an_empty_list() {
        let fixture = Fixture::new().unwrap();
        let world = World::on(&fixture);
        assert_eq!(world.service.history(None), Ok(vec![]));
    }

    #[test]
    fn the_commits_are_those_of_the_repository_that_is_open_now() {
        let (one, mut other) = (line_of(2), Fixture::new().unwrap());
        let only = other.commit(&[], "other", &[]).unwrap();
        let world = World::on(&one.0);
        assert_eq!(world.page(None).len(), 2);
        world.service.open_repository(other.folder()).unwrap();
        assert_eq!(world.page(None), [("other".to_owned(), None)]);
        assert_eq!(world.service.find_commit(only.as_str()), Ok(only));
        let unknown = CommitError::Repo(RepoError::UnknownCommit(one.1[0].to_string()));
        let unknown = CommitsError::Commit(unknown);
        assert_eq!(world.service.history(Some(&one.1[0])), Err(unknown.clone()));
        assert_eq!(world.service.find_commit(one.1[0].as_str()), Err(unknown));
    }

    #[test]
    fn with_no_repository_open_there_is_nothing_to_list_or_to_find() {
        let world = World::new();
        let none = CommitsError::NoRepository;
        assert_eq!(none.to_string(), "no Repository is open");
        assert_eq!(world.service.history(None), Err(none.clone()));
        for text in ["#1", "#", "ca2db3", ""] {
            assert_eq!(world.service.find_commit(text), Err(none.clone()));
        }
    }

    #[test]
    fn a_repository_that_has_gone_since_is_the_error_of_git() {
        let fixture = Fixture::new().unwrap();
        let world = World::on(&fixture);
        let real = fixture.folder().canonicalize().unwrap();
        drop(fixture);
        let gone = CommitError::Repo(RepoError::NotARepository(real));
        let gone = CommitsError::Commit(gone);
        assert_eq!(world.service.history(None), Err(gone.clone()));
        assert_eq!(world.service.find_commit("#1"), Err(gone));
    }
}

mod finding {
    use super::*;

    #[test]
    fn a_commit_is_found_by_its_whole_id_a_short_one_and_its_number() {
        let (fixture, ids) = line_of(12);
        let world = World::on(&fixture);
        let whole = ids[11].as_str();
        let capitals = whole[..7].to_uppercase();
        for text in [whole, &whole[..7], &capitals, "#12", " #12\n", " \t#12 "] {
            assert_eq!(
                world.service.find_commit(text).as_ref(),
                Ok(&ids[11]),
                "{text}"
            );
        }
        assert_eq!(world.service.find_commit("#1").as_ref(), Ok(&ids[0]));
    }

    #[test]
    fn a_text_that_finds_none_gives_the_error_of_git() {
        let mut fixture = Fixture::new().unwrap();
        // Their ids both begin with ca2d.
        let one = fixture.commit(&[], "one", &[]).unwrap();
        let two = fixture.commit(&[], "119109", &[]).unwrap();
        let world = World::on(&fixture);
        let find = |text: &str| world.service.find_commit(text);
        let repo = |error| Err(CommitsError::Commit(CommitError::Repo(error)));
        assert_eq!(find("ca2db3"), Ok(one.clone()));
        let ambiguous = RepoError::AmbiguousId {
            id: "ca2d".to_owned(),
            candidates: vec![two, one],
        };
        assert_eq!(find("ca2d"), repo(ambiguous));
        // A number without its sign is the start of an id.
        assert_eq!(find(" 12 "), repo(RepoError::TooShort("12".to_owned())));
        assert_eq!(find(""), repo(RepoError::TooShort(String::new())));
        assert_eq!(
            find("1234"),
            repo(RepoError::UnknownCommit("1234".to_owned()))
        );
        let nowhere = "1".repeat(40);
        assert_eq!(
            find(&nowhere),
            repo(RepoError::UnknownCommit(nowhere.clone()))
        );
        let nine = PullRequestNumber::new(NonZeroU64::new(9).unwrap());
        let unknown = CommitError::UnknownPullRequest(nine);
        assert_eq!(find("#9"), Err(CommitsError::Commit(unknown)));
    }

    #[test]
    fn a_number_that_is_none_is_refused() {
        let (fixture, _) = line_of(12);
        let world = World::on(&fixture);
        let bad = [
            "#",
            "##12",
            "#0",
            "#+1",
            "#-1",
            "#x",
            "#012",
            "# 12",
            "#12x",
            "#1 2",
            "#१२",
            "#99999999999999999999",
        ];
        for text in bad {
            let refused = world.service.find_commit(&format!(" {text} "));
            let expected = CommitsError::NotANumber(text.to_owned());
            assert_eq!(refused, Err(expected));
        }
        let told = CommitsError::NotANumber("#0".to_owned()).to_string();
        assert_eq!(told, "\"#0\" is not # and the number of a pull request");
    }
}

mod at_the_same_time {
    use super::*;

    #[test]
    fn while_an_open_is_held_back_each_query_answers_for_what_is_open() {
        let mut fixture = PullRequestFixture::new().unwrap();
        let base = [&fixture.base];
        let held = fixture.repository.commit(&base, "held (#13)", &[]).unwrap();
        while_held_back(&fixture, &held, |service| {
            assert_eq!(service.history(None).unwrap().len(), 2);
            assert_eq!(service.find_commit("#13").as_ref(), Ok(&held));
        });
    }
}
