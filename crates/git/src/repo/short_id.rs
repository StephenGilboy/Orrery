use std::collections::HashSet;

use core_rules::model::CommitId;
use gix::ObjectId;
use gix::hash::Prefix;
use gix::objs::Kind;

use super::{RepoError, Repository};

/// Git takes no shorter id either.
const SHORTEST: usize = 4;

impl Repository {
    /// Finds the Commit whose id begins with these hex digits, small or capital.
    ///
    /// Only Commits make an id ambiguous. An object that shares it and can't be read is
    /// `Damaged`, since it could be the Commit that is meant.
    pub fn resolve(&self, id: &str) -> Result<CommitId, RepoError> {
        let unknown = || RepoError::UnknownCommit(id.to_owned());
        if id.chars().count() < SHORTEST {
            return Err(RepoError::TooShort(id.to_owned()));
        }
        let digits = id.to_ascii_lowercase();
        if let Ok(whole) = ObjectId::from_hex(digits.as_bytes()) {
            self.read_commit(whole)?;
            return CommitId::new(&digits).map_err(|_| unknown());
        }
        let prefix = Prefix::from_hex(&digits).map_err(|_| unknown())?;
        let mut alike = HashSet::new();
        self.git
            .objects
            .lookup_prefix(prefix, Some(&mut alike))
            .map_err(|_| RepoError::Damaged(id.to_owned()))?;
        let mut alike: Vec<ObjectId> = alike.into_iter().collect();
        alike.sort();
        let mut candidates = Vec::new();
        for object in alike {
            let damaged = || RepoError::Damaged(object.to_string());
            let header = self.header(object)?.ok_or_else(damaged)?;
            if self.is_a(Kind::Commit, object, &header)? {
                self.read(object, Kind::Commit)?;
                candidates.push(CommitId::new(&object.to_string()).map_err(|_| damaged())?);
            }
        }
        match &*candidates {
            [] => Err(unknown()),
            [commit] => Ok(commit.clone()),
            _ => Err(RepoError::AmbiguousId {
                id: id.to_owned(),
                candidates,
            }),
        }
    }
}
