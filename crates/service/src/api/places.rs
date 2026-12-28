//! Whether an Annotation is about lines of its Step, and where these are (D-159).

use std::collections::HashMap;
use std::path::Path;

use core_rules::model::{PullRequestId, Side};
use core_rules::steps::ChangedFile;
use core_rules::walk::{Annotation, AnnotationError, Narration};
use git::repo::{RepoError, Repository};

use super::commands::CommandError;
use super::queries::{AnnotationPlace, Explained, ReadError, bytes_of};
use super::{Command, Service, StepNumber, WalkError};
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

impl<'a, F: Fn()> Places<'a, F> {
    /// None if there is no such Step.
    fn new(
        checkout: &'a Path,
        opened: &'a OpenedPullRequest,
        step: StepNumber,
        reading: F,
    ) -> Option<Self> {
        let mut steps = opened.steps.as_slice().iter();
        let found = steps.find(|other| other.number() == step)?;
        Some(Self {
            checkout,
            opened,
            files: found.files(),
            reading,
            repository: None,
            read: HashMap::new(),
        })
    }

    /// Where it stands, or what is wrong with it. Fails if its File can't be read.
    fn of(
        &mut self,
        one: &Annotation,
    ) -> Result<Result<AnnotationPlace, AnnotationError>, RepoError> {
        let Some(file) = one.lines().file_in(self.files) else {
            return Ok(Err(AnnotationError::NotInStep));
        };
        let key = (one.lines().side, file);
        if !self.read.contains_key(&key) {
            let bytes = self.bytes(one)?;
            self.read.insert(key, bytes);
        }
        let bytes = self.read.get(&key).map_or(&[][..], Vec::as_slice);
        Ok(one
            .stands_in(bytes)
            .map(|part| AnnotationPlace { file, part }))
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
    /// Refuses a Narration if one of its Annotations isn't about lines of its Step. Any other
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
        let open = self.open_now().ok().filter(|(_, state)| state.id() == of);
        let (checkout, state) = open.ok_or(CommandError::NotOpen)?;
        let places = Places::new(&checkout, &state.opened, *step, reading);
        let mut places = places.ok_or(WalkError::UnknownStep(*step))?;
        Narration::checked(text.clone(), annotations.clone(), by, |one| {
            let place = places.of(one).map_err(CommandError::Unread)?;
            Ok::<_, CommandError>(place.map(|_| ()))
        })?;
        Ok(())
    }

    /// What is said about a Step of the open Pull request, and where. An Annotation can only lack
    /// a place if it was stored by another program, or by an Orrery that made other Steps.
    pub fn explained(&self, step: StepNumber) -> Result<Explained, ReadError> {
        let (checkout, state) = self.open_now()?;
        let unknown = || ReadError::UnknownStep(step);
        let places = Places::new(&checkout, &state.opened, step, || ());
        let mut places = places.ok_or_else(unknown)?;
        let walked = state.walkthrough.step(step).ok_or_else(unknown)?;
        let narration = walked.narration();
        let annotations = narration.map_or(&[][..], Narration::annotations).iter();
        let annotations = annotations.map(|one| Ok((one.clone(), places.of(one)?.ok())));
        let annotations = annotations.collect::<Result<_, ReadError>>()?;
        Ok(Explained { state, annotations })
    }
}
