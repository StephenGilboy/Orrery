//! What only reads. No query waits for a command, for an opening or for another query (D-92,
//! D-94).

mod commits;
mod error;

pub use error::CommitsError;

#[cfg(test)]
#[cfg(feature = "fixtures")]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::sync::mpsc::channel;
    use std::thread;
    use std::time::Duration;

    use crate::api::Service;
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

        let turn = service.turn();
        let (answered, answers) = channel();
        let other = service.clone();
        let asking = thread::spawn(move || {
            let answer = (
                other.history(None).map(|page| page.len()),
                other.find_commit("#12"),
            );
            answered.send(answer).unwrap();
        });
        let answer = answers.recv_timeout(Duration::from_secs(20)).unwrap();
        assert_eq!(answer, (Ok(2), Ok(fixture.head.clone())));
        drop(turn);
        asking.join().unwrap();
    }
}
