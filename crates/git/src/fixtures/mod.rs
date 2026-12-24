//! Small Repositories built for tests. Only with the feature `fixtures`.
//!
//! A test says which Files its Commits have. What git would refuse to write can be written too,
//! entry by entry or byte by byte.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use core_rules::model::{CommitId, ModelError};
use gix::objs::{Kind, Write};
use thiserror::Error;

/// Why a fixture can't be built.
#[derive(Debug, Error)]
pub enum FixtureError {
    /// A file can't be written, read or removed.
    #[error(transparent)]
    Io(#[from] io::Error),
    /// An object can't be written.
    #[error(transparent)]
    Git(#[from] gix::Error),
    /// The text of an id is none.
    #[error(transparent)]
    Model(#[from] ModelError),
    /// The text names no object.
    #[error("{0:?} is not the id of an object")]
    NotAnId(String),
}

/// The id of any object, a tree included.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectId(String);

impl ObjectId {
    /// Takes the text as it is: a fixture may name what isn't there.
    pub fn new(text: &str) -> Self {
        Self(text.to_owned())
    }

    /// Its hex digits.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for ObjectId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<&CommitId> for ObjectId {
    fn from(id: &CommitId) -> Self {
        Self::new(id.as_str())
    }
}

/// What an object is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectKind {
    /// The bytes of a File.
    Blob,
    /// The entries of a folder.
    Tree,
    /// A Commit.
    Commit,
    /// A tag with a message of its own.
    Tag,
}

/// A File of a Commit, at a path with `/` between its segments.
#[derive(Debug, Clone)]
pub struct FixtureFile {
    path: String,
    mode: &'static str,
    content: Content,
}

#[derive(Debug, Clone)]
enum Content {
    Bytes(Vec<u8>),
    Id(ObjectId),
}

impl FixtureFile {
    /// A File with these bytes.
    pub fn file(path: &str, bytes: impl AsRef<[u8]>) -> Self {
        Self::new(path, "100644", Content::Bytes(bytes.as_ref().to_vec()))
    }

    /// A File that can be run.
    pub fn executable(path: &str, bytes: impl AsRef<[u8]>) -> Self {
        Self::new(path, "100755", Content::Bytes(bytes.as_ref().to_vec()))
    }

    /// A symbolic link to a target that need not be there.
    pub fn link(path: &str, target: &str) -> Self {
        Self::new(path, "120000", Content::Bytes(target.into()))
    }

    /// A submodule at a commit of another repository.
    pub fn submodule(path: &str, commit: &CommitId) -> Self {
        Self::new(path, "160000", Content::Id(commit.into()))
    }

    fn new(path: &str, mode: &'static str, content: Content) -> Self {
        Self {
            path: path.to_owned(),
            mode,
            content,
        }
    }
}

/// A new folder among the temporary ones, removed with everything in it when it is dropped.
#[derive(Debug)]
struct Folder(PathBuf);

impl Folder {
    fn new() -> io::Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        loop {
            let name = format!("orrery-fixture-{}", NEXT.fetch_add(1, Ordering::Relaxed));
            let path = std::env::temp_dir().join(name);
            // Other tests, or an earlier run that was stopped, may have this one.
            match fs::create_dir(&path) {
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                made => return made.map(|()| Self(path)),
            }
        }
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        // A folder that stays behind harms nobody.
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A Repository in a folder of its own, which is removed with it.
///
/// Its checkout is empty. The same calls give the same ids.
#[derive(Debug)]
pub struct Fixture {
    folder: Folder,
    git: gix::Repository,
    commits: u64,
}

impl Fixture {
    /// A Repository with no Commit, on the branch `main`.
    pub fn new() -> Result<Self, FixtureError> {
        let folder = Folder::new()?;
        let git = folder.0.join(".git");
        fs::create_dir_all(git.join("objects"))?;
        fs::create_dir_all(git.join("refs/heads"))?;
        fs::write(git.join("HEAD"), "ref: refs/heads/main\n")?;
        fs::write(
            git.join("config"),
            "[core]\n\trepositoryformatversion = 0\n\tbare = false\n",
        )?;
        Ok(Self {
            git: gix::open::Options::isolated().open(git)?,
            folder,
            commits: 0,
        })
    }

    /// The checkout.
    pub fn folder(&self) -> &Path {
        &self.folder.0
    }

    /// Commits these Files, and nothing else, and moves `main` to it.
    ///
    /// Each Commit is a minute later than the one made before it.
    pub fn commit(
        &mut self,
        parents: &[&CommitId],
        message: impl AsRef<[u8]>,
        files: &[FixtureFile],
    ) -> Result<CommitId, FixtureError> {
        let files: Vec<_> = files.iter().map(|file| (&*file.path, file)).collect();
        let tree = self.folder_of(&files)?;
        self.commit_of(&tree, parents, message)
    }

    /// Commits a tree, whatever it is, and moves `main` to it.
    pub fn commit_of(
        &mut self,
        tree: &ObjectId,
        parents: &[&CommitId],
        message: impl AsRef<[u8]>,
    ) -> Result<CommitId, FixtureError> {
        let who = format!("Somebody <> {} +0000", 1_700_000_000 + 60 * self.commits);
        self.commits += 1;
        let mut text = format!("tree {tree}\n");
        for parent in parents {
            text += &format!("parent {parent}\n");
        }
        text += &format!("author {who}\ncommitter {who}\n\n");
        let bytes = [text.as_bytes(), message.as_ref()].concat();
        let id = self.object(ObjectKind::Commit, &bytes)?;
        self.raw("refs/heads/main", format!("{id}\n").as_bytes())?;
        Ok(CommitId::new(id.as_str())?)
    }

    /// Writes a tree of entries that nothing checks: the digits of a mode, a name and an id.
    pub fn tree(&self, entries: &[(&str, &[u8], &ObjectId)]) -> Result<ObjectId, FixtureError> {
        let mut bytes = Vec::new();
        for (mode, name, id) in entries {
            let raw = gix::ObjectId::from_hex(id.as_str().as_bytes());
            let raw = raw.map_err(|_| FixtureError::NotAnId(id.to_string()))?;
            bytes.extend([mode.as_bytes(), b" ", name, b"\0", raw.as_bytes()].concat());
        }
        self.object(ObjectKind::Tree, &bytes)
    }

    /// Writes an object of any bytes.
    pub fn object(&self, kind: ObjectKind, bytes: &[u8]) -> Result<ObjectId, FixtureError> {
        let kind = match kind {
            ObjectKind::Blob => Kind::Blob,
            ObjectKind::Tree => Kind::Tree,
            ObjectKind::Commit => Kind::Commit,
            ObjectKind::Tag => Kind::Tag,
        };
        let id = self.git.objects.write_buf(kind, bytes)?;
        Ok(ObjectId(id.to_string()))
    }

    /// Takes away an object, as a shallow clone lacks it.
    pub fn remove(&self, id: &ObjectId) -> Result<(), FixtureError> {
        let (folder, name) = id
            .as_str()
            .split_at_checked(2)
            .ok_or_else(|| FixtureError::NotAnId(id.to_string()))?;
        let path = self.folder().join(".git/objects").join(folder).join(name);
        Ok(fs::remove_file(path)?)
    }

    /// Writes a file at a path inside `.git`.
    pub fn raw(&self, path: &str, bytes: &[u8]) -> Result<(), FixtureError> {
        let path = self.folder().join(".git").join(path);
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        Ok(fs::write(path, bytes)?)
    }

    /// Every file and folder below the checkout, `.git` included. A link has its target for
    /// bytes, and a folder has none.
    pub fn contents(&self) -> Result<BTreeMap<PathBuf, Vec<u8>>, FixtureError> {
        let mut found = BTreeMap::new();
        let mut folders = vec![PathBuf::new()];
        while let Some(folder) = folders.pop() {
            for entry in fs::read_dir(self.folder().join(&folder))? {
                let entry = entry?;
                let path = folder.join(entry.file_name());
                let kind = entry.file_type()?;
                let bytes = if kind.is_dir() {
                    folders.push(path.clone());
                    Vec::new()
                } else if kind.is_symlink() {
                    let target = fs::read_link(entry.path())?;
                    target.into_os_string().into_encoded_bytes()
                } else {
                    fs::read(entry.path())?
                };
                found.insert(path, bytes);
            }
        }
        Ok(found)
    }

    /// Writes the tree of a folder from the Files in it, with their paths from there on.
    fn folder_of(&self, files: &[(&str, &FixtureFile)]) -> Result<ObjectId, FixtureError> {
        // Git sorts a folder as if its name ended with a /, and so do these keys.
        let mut entries: BTreeMap<&str, Vec<(&str, &FixtureFile)>> = BTreeMap::new();
        for (path, file) in files {
            let end = path.find('/').map_or(path.len(), |slash| slash + 1);
            let (name, rest) = path.split_at(end);
            entries.entry(name).or_default().push((rest, file));
        }
        let mut written = Vec::new();
        for (name, files) in entries {
            if let Some(name) = name.strip_suffix('/') {
                written.push(("40000", name, self.folder_of(&files)?));
                continue;
            }
            for (_, file) in files {
                let id = match &file.content {
                    Content::Bytes(bytes) => self.object(ObjectKind::Blob, bytes)?,
                    Content::Id(id) => id.clone(),
                };
                written.push((file.mode, name, id));
            }
        }
        let written = written.iter();
        let written: Vec<_> = written
            .map(|(mode, name, id)| (*mode, name.as_bytes(), id))
            .collect();
        self.tree(&written)
    }
}
