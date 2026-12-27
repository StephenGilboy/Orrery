//! Whether an Annotation is about lines of its Step (D-159).

use std::collections::HashMap;
use std::path::Path;

use core_rules::model::{PullRequestId, Side};
use core_rules::steps::ChangedFile;
use core_rules::walk::{Annotation, AnnotationError, Characters, Narration};
use git::repo::{RepoError, Repository};

use super::commands::CommandError;
use super::queries::bytes_of;
use super::{Command, Service, WalkError};
use crate::open::OpenedPullRequest;

/// Finds the lines of Annotations in the Files of one Step. Each side of a File is read once, and
/// only if an Annotation names it.
struct Places<'a, F> {
    checkout: &'a Path,
    opened: &'a OpenedPullRequest,
    files: &'a [ChangedFile],
    /// Called before a File is read, so that a test can hold it back.
    reading: F,
    /// Opened for the first File that is read.
    repository: Option<Repository>,
    /// What was read, by the place of the File in the Step.
    read: HashMap<(Side, usize), Vec<u8>>,
}

/// A place in the Files of the Step, and the characters of the part if there is one.
type Place = (usize, Option<Characters>);

impl<F: Fn()> Places<'_, F> {
    /// Where it stands, or what is wrong with it. Fails if its File can't be read.
    fn of(&mut self, one: &Annotation) -> Result<Result<Place, AnnotationError>, RepoError> {
        let Some(file) = one.lines().file_in(self.files) else {
            return Ok(Err(AnnotationError::NotInStep));
        };
        let key = (one.lines().side, file);
        if !self.read.contains_key(&key) {
            let bytes = self.bytes(one)?;
            self.read.insert(key, bytes);
        }
        let bytes = self.read.get(&key).map_or(&[][..], Vec::as_slice);
        Ok(one.stands_in(bytes).map(|part| (file, part)))
    }

    fn bytes(&mut self, one: &Annotation) -> Result<Vec<u8>, RepoError> {
        (self.reading)();
        let repository = match self.repository.take() {
            Some(open) => open,
            None => Repository::open(self.checkout)?,
        };
        let snapshot = match one.lines().side {
            Side::Base => &self.opened.base,
            Side::Head => &self.opened.head,
        };
        let repository = self.repository.insert(repository);
        bytes_of(repository, snapshot, &one.lines().path)
    }
}

impl Service {
    /// Refuses a Narration with Annotations of which one isn't about lines of its Step. Any other
    /// command is let through, and looked at when it is carried out.
    ///
    /// It can wait for a disk, so it holds no lock. The Commits of a Pull request never change, so
    /// what it finds is still right when the command is carried out on the same one.
    pub(super) fn check_annotations(
        &self,
        of: &PullRequestId,
        command: &Command,
        reading: impl Fn(),
    ) -> Result<(), CommandError> {
        let Command::SetNarration {
            step,
            text,
            annotations,
            by,
        } = command
        else {
            return Ok(());
        };
        if annotations.is_empty() {
            return Ok(());
        }
        let open = self.open_now().ok().filter(|(_, state)| state.id() == of);
        let (checkout, state) = open.ok_or(CommandError::NotOpen)?;
        let mut steps = state.opened.steps.as_slice().iter();
        let found = steps.find(|other| other.number() == *step);
        let found = found.ok_or(WalkError::UnknownStep(*step))?;
        let mut places = Places {
            checkout: &checkout,
            opened: &state.opened,
            files: found.files(),
            reading,
            repository: None,
            read: HashMap::new(),
        };
        Narration::checked(text.clone(), annotations.clone(), by, |one| {
            let place = places.of(one).map_err(CommandError::Unread)?;
            Ok::<_, CommandError>(place.map(|_| ()))
        })?;
        Ok(())
    }
}
