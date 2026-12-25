//! The folders that hold a manifest, and the ones among them that a workspace names.
//!
//! A path can be as long as the listing of a Commit allows (D-67), and a workspace can hold hundreds
//! of thousands of patterns. So folders are borrowed from the paths they come from, and no pattern
//! is joined with the path of its workspace.

use std::collections::BTreeSet;

use core_rules::model::RepoPath;

use super::pattern::Pattern;
use super::problems::{Mistakes, Reason};

/// What a workspace file lists.
#[derive(Debug, Default)]
pub(super) struct Listed {
    /// Its member patterns, as they are written.
    pub(super) patterns: Vec<String>,
    /// How many entries of the list are no text.
    pub(super) not_text: usize,
}

/// A folder and the manifest in it. The path of the root is empty.
#[derive(Debug)]
pub(super) struct Folder<'a, M> {
    pub(super) path: &'a str,
    pub(super) file: &'a RepoPath,
    /// What was read from the manifest, or none if it could not be read.
    pub(super) manifest: Option<M>,
}

/// The folders that hold a manifest of one sort.
#[derive(Debug)]
pub(super) struct Folders<'a, M> {
    by_path: Vec<Folder<'a, M>>,
    /// Each folder but the root, after the one it is directly in, sorted.
    by_parent: Vec<(&'a str, &'a str)>,
}

impl<'a, M> Folders<'a, M> {
    pub(super) fn new(mut by_path: Vec<Folder<'a, M>>) -> Self {
        by_path.sort_by_key(|folder| folder.path);
        let below_the_root = by_path.iter().filter(|folder| !folder.path.is_empty());
        let mut by_parent: Vec<_> = below_the_root
            .map(|folder| (split(folder.path).0, folder.path))
            .collect();
        by_parent.sort_unstable();
        Self { by_path, by_parent }
    }

    /// All of them, by path.
    pub(super) fn iter(&self) -> impl Iterator<Item = &Folder<'a, M>> {
        self.by_path.iter()
    }

    /// The one at this path.
    pub(super) fn at(&self, path: &str) -> Option<&Folder<'a, M>> {
        same(&self.by_path, path, |folder| folder.path).first()
    }

    /// The folders that a workspace names, but for its own.
    pub(super) fn members(
        &self,
        workspace: &str,
        listed: &Listed,
        mistakes: &mut Mistakes,
    ) -> BTreeSet<&'a str> {
        mistakes.add(Reason::MemberNotText, listed.not_text);
        // These are compared with a pattern by what comes after the workspace's own path.
        let after = if workspace.is_empty() {
            0
        } else {
            workspace.len() + 1
        };
        let rest = |path: &'a str| path.get(after..).unwrap_or_default();
        let paths = below(&self.by_path, workspace, |folder| folder.path);
        let parents = below(&self.by_parent, workspace, |(parent, _)| parent);
        let beside = same(&self.by_parent, workspace, |(parent, _)| parent);

        let mut seen = BTreeSet::new();
        let mut members = BTreeSet::new();
        for text in &listed.patterns {
            let pattern = match Pattern::read(text) {
                Ok(pattern) => pattern,
                Err(reason) => {
                    mistakes.add_text(reason, text);
                    continue;
                }
            };
            // One that comes again names the same folders.
            if seen.contains(&pattern) {
                continue;
            }
            match &pattern {
                Pattern::EachIn(folder) => {
                    let each = if folder.is_empty() {
                        beside
                    } else {
                        same(parents, folder, |(parent, _)| rest(parent))
                    };
                    members.extend(each.iter().map(|(_, folder)| *folder));
                }
                Pattern::One(folder) if folder.is_empty() => {}
                Pattern::One(folder) => match same(paths, folder, |f| rest(f.path)).first() {
                    Some(found) => {
                        members.insert(found.path);
                    }
                    None => mistakes.add_text(Reason::NoManifest, text),
                },
            }
            seen.insert(pattern);
        }
        members
    }
}

/// The folder that a File or a folder is directly in, and its own name.
pub(super) fn split(path: &str) -> (&str, &str) {
    path.rsplit_once('/').unwrap_or(("", path))
}

/// Those of a sorted list with this path.
fn same<'l, 'a, T>(sorted: &'l [T], path: &str, of: impl Fn(&T) -> &'a str) -> &'l [T] {
    let (_, from) = sorted.split_at(sorted.partition_point(|one| of(one) < path));
    let (these, _) = from.split_at(from.partition_point(|one| of(one) == path));
    these
}

/// Those of a sorted list with a path somewhere below this folder. Of the root, that is all of them.
fn below<'l, 'a, T>(sorted: &'l [T], folder: &str, of: impl Fn(&T) -> &'a str) -> &'l [T] {
    if folder.is_empty() {
        return sorted;
    }
    let start = format!("{folder}/");
    let (_, from) = sorted.split_at(sorted.partition_point(|one| of(one) < start.as_str()));
    let (these, _) = from.split_at(from.partition_point(|one| of(one).starts_with(&start)));
    these
}
