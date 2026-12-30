//! What only reads. No query waits for a command, for an opening or for another query (D-92,
//! D-94). What opens a Function is in [`super::inside`].

mod commits;
mod diff;
mod error;
mod explained;
mod last_run;
mod source;
mod touched;
mod world;

use std::path::PathBuf;

use super::{PullRequestState, Service, Shown};

pub use core_rules::model::Side;
pub use diff::{FileDiff, FileLines, LinesPlace, StepDiff};
pub use error::{CommitsError, ReadError};
pub use explained::{AnnotationPlace, Explained};
pub use last_run::LastRun;
pub use source::FunctionSource;
pub(super) use source::{bytes_of, code_of, own_bytes};
pub use touched::{FoundFile, TouchedAnswer};
pub use world::{FoundFunction, WorldAnswer};

impl Service {
    /// The Pull request that is open now, and the checkout it is read from. Both are copied at
    /// once, so they belong together.
    pub(super) fn open_now(&self) -> Result<(PathBuf, PullRequestState), ReadError> {
        self.shown().open().ok_or(ReadError::NotOpen)
    }
}

impl Shown {
    /// The Pull request that is open, and the checkout it is read from.
    pub(super) fn open(&self) -> Option<(PathBuf, PullRequestState)> {
        let checkout = self.repository.as_ref().map(|r| r.checkout.clone());
        checkout.zip(self.pull_request.clone())
    }
}

#[cfg(test)]
#[cfg(feature = "fixtures")]
mod tests {
    use std::collections::BTreeSet;
    use std::fs;
    use std::path::PathBuf;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::sync::mpsc::channel;
    use std::thread;
    use std::time::Duration;

    use core_rules::map::BlockId;

    use super::Side;
    use crate::api::{
        Extent, FunctionId, PullRequestId, QualifiedName, RepoPath, Service, StepNumber,
    };
    use crate::fixtures::PullRequestFixture;
    use crate::folder::DataFolder;

    /// A folder of the test's own, removed with it.
    struct Folder(PathBuf);

    impl Folder {
        fn new() -> Self {
            static NEXT: AtomicU32 = AtomicU32::new(0);
            loop {
                let name = format!("orrery-turn{}", NEXT.fetch_add(1, Ordering::Relaxed));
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

    /// A command has `turn` for as long as it waits for the disk.
    #[test]
    fn while_a_command_has_its_turn_every_query_answers() {
        let (folder, fixture) = (Folder::new(), PullRequestFixture::new().unwrap());
        let service = Service::new(DataFolder::at(&folder.0).unwrap(), || ());
        let checkout = fixture.repository.folder();
        service.open_repository(checkout).unwrap();
        service.open_pull_request(&fixture.head).unwrap();

        let fee = FunctionId {
            path: RepoPath::new("crates/lending/src/loans.rs").unwrap(),
            name: QualifiedName::new("fee").unwrap(),
        };
        let block = BlockId::function(&fee.path, &fee.name);
        let turn = service.turn();
        let (answered, answers) = channel();
        let other = service.clone();
        let asking = thread::spawn(move || {
            let answer = (
                other.history(None).map(|page| page.len()),
                other.find_commit("#12"),
                other.pull_request().map(|state| state.id().clone()),
                other.world().map(|world| world.pull_request),
                other.touched().map(|touched| touched.pull_request),
                other.inside(&block).map(|answer| answer.pull_request),
                other.last_run().map(|run| run.pull_request),
                other
                    .diff(StepNumber::FIRST, &BTreeSet::new(), Extent::Context)
                    .map(|diff| diff.pull_request),
                other
                    .function_source(Side::Head, &fee)
                    .map(|source| source.pull_request),
            );
            answered.send(answer).unwrap();
        });
        let answer = answers.recv_timeout(Duration::from_secs(20)).unwrap();
        let id = PullRequestId {
            base: fixture.base.clone(),
            head: fixture.head.clone(),
        };
        let some = Some(id.clone());
        let expected = (
            Ok(2),
            Ok(id.head.clone()),
            some.clone(),
            Ok(id.clone()),
            Ok(id.clone()),
            Ok(id.clone()),
            some,
            Ok(id.clone()),
            Ok(id),
        );
        assert_eq!(answer, expected);
        drop(turn);
        asking.join().unwrap();
    }

    /// What is kept can be large, and with no Pull request open nobody can ask for it.
    #[test]
    fn opening_a_repository_lets_go_of_the_functions_that_were_opened() {
        let (folder, fixture) = (Folder::new(), PullRequestFixture::new().unwrap());
        let service = Service::new(DataFolder::at(&folder.0).unwrap(), || ());
        let checkout = fixture.repository.folder();
        service.open_repository(checkout).unwrap();
        service.open_pull_request(&fixture.head).unwrap();
        let path = RepoPath::new("crates/lending/src/loans.rs").unwrap();
        let fee = BlockId::function(&path, &QualifiedName::new("fee").unwrap());
        let function = Arc::downgrade(&service.inside(&fee).unwrap().function);
        assert!(function.upgrade().is_some());
        service.open_repository(checkout).unwrap();
        assert!(function.upgrade().is_none());
    }
}
