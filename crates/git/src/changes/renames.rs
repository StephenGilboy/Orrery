//! Which File that is gone and which that is new are one File, renamed.
//!
//! The answer is the one git gives by default (D-74), in three steps: equal bytes, then the
//! only two Files of one name, then all pairs, the most alike first.

use std::cmp::Reverse;
use std::collections::{HashMap, HashSet, VecDeque};

use super::DiffLimits;
use super::likeness::{ALL, Likeness, Stop};
use super::pairs::Pair;
use crate::repo::{FileMode, RepoError, Repository, TreeFile};

/// Two Files are one if they are at least this much alike.
const ALIKE: u64 = ALL / 2;

/// The same for the only two of one name, which are held against no other File.
const ALIKE_BY_NAME: u64 = ALL / 4 * 3;

/// With more pairs than these, not every pair is looked at.
const MOST_PAIRS: usize = 1_000_000;

/// How many Files that are gone are kept for each new one, the most alike.
const CANDIDATES: usize = 4;

/// The places of a File that is gone and of the new one that it is now.
type Rename = (usize, usize);

/// Joins each File that was renamed to one pair. Says whether every step came to its end.
pub(super) fn join(
    repository: &Repository,
    pairs: Vec<Pair>,
    limits: DiffLimits,
) -> Result<(Vec<Pair>, bool), RepoError> {
    let (mut old, mut new, mut joined) = (Vec::new(), Vec::new(), Vec::new());
    for pair in pairs {
        match pair {
            Pair::Deleted(file) => old.push(file),
            Pair::Added(file) => new.push(file),
            both @ Pair::Both { .. } => joined.push(both),
        }
    }
    let mut search = Search {
        old: old.iter().enumerate().collect(),
        new: new.iter().enumerate().collect(),
        renames: HashMap::new(),
    };
    search.keep(same_bytes(&search.old, &search.new));
    let mut likeness = Likeness::new(repository, limits);
    let mut complete = true;
    for step in [same_name, all_pairs] {
        match step(&search.old, &search.new, &mut likeness) {
            Ok(renames) => search.keep(renames),
            Err(Stop::Limit) => {
                complete = false;
                break;
            }
            Err(Stop::Unreadable(error)) => return Err(error),
        }
    }
    let renames = search.renames;
    let mut old: Vec<Option<TreeFile>> = old.into_iter().map(Some).collect();
    for (to, new) in new.into_iter().enumerate() {
        let from = renames.get(&to).and_then(|from| old.get_mut(*from)?.take());
        joined.push(match from {
            Some(old) => Pair::Both { old, new },
            None => Pair::Added(new),
        });
    }
    joined.extend(old.into_iter().flatten().map(Pair::Deleted));
    Ok((joined, complete))
}

/// Files and their places, by path.
type Files<'a> = Vec<(usize, &'a TreeFile)>;

/// What is found, and the Files that are left for the next step.
struct Search<'a> {
    old: Files<'a>,
    new: Files<'a>,
    /// By the place of the new File.
    renames: HashMap<usize, usize>,
}

impl Search<'_> {
    fn keep(&mut self, renames: Vec<Rename>) {
        let gone: HashSet<usize> = renames.iter().map(|(from, _)| *from).collect();
        self.renames
            .extend(renames.into_iter().map(|(from, to)| (to, from)));
        self.old.retain(|(at, _)| !gone.contains(at));
        self.new.retain(|(at, _)| !self.renames.contains_key(at));
    }
}

fn name(file: &TreeFile) -> &str {
    let path = file.path.as_str();
    path.rsplit_once('/').map_or(path, |(_, name)| name)
}

/// Each new File with the first unused one of equal bytes and its name, else of equal bytes.
fn same_bytes(old: &Files, new: &Files) -> Vec<Rename> {
    // A File may become one that can be run, but no link and no submodule.
    let kind = |file: &TreeFile| match file.mode {
        FileMode::Executable => FileMode::Regular,
        mode => mode,
    };
    let mut by_name = HashMap::<_, VecDeque<usize>>::new();
    let mut by_blob = HashMap::<_, VecDeque<usize>>::new();
    for (at, file) in old {
        let blob = (&file.blob, kind(file));
        by_name
            .entry((blob, name(file)))
            .or_default()
            .push_back(*at);
        by_blob.entry(blob).or_default().push_back(*at);
    }
    let mut used = HashSet::new();
    let mut first_unused = |queue: Option<&mut VecDeque<usize>>| {
        let queue = queue?;
        while let Some(at) = queue.pop_front() {
            if used.insert(at) {
                return Some(at);
            }
        }
        None
    };
    let mut renames = Vec::new();
    for (to, file) in new {
        let blob = (&file.blob, kind(file));
        let from = first_unused(by_name.get_mut(&(blob, name(file))))
            .or_else(|| first_unused(by_blob.get_mut(&blob)));
        renames.extend(from.map(|from| (from, *to)));
    }
    renames
}

/// The only File of its name on one side with the only one on the other.
fn same_name<'a>(
    old: &Files<'a>,
    new: &Files<'a>,
    likeness: &mut Likeness<'a>,
) -> Result<Vec<Rename>, Stop> {
    /// The only File of each name, and none where there are more.
    fn only<'a>(files: &Files<'a>) -> HashMap<&'a str, Option<(usize, &'a TreeFile)>> {
        let mut names = HashMap::new();
        for file in files {
            let one = names.entry(name(file.1));
            one.and_modify(|one| *one = None).or_insert(Some(*file));
        }
        names
    }
    let (old, new_names) = (only(old), only(new));
    let mut renames = Vec::new();
    for (to, new) in new {
        let on_both = (old.get(name(new)), new_names.get(name(new)));
        let (Some(Some((from, old))), Some(Some(_))) = on_both else {
            continue;
        };
        if likeness.of(old, new)? >= ALIKE_BY_NAME {
            renames.push((*from, *to));
        }
    }
    Ok(renames)
}

/// How much a pair is alike, then whether it has one name, and the places of its Files.
type Ranked = ((u64, bool), Rename);

/// Keeps the pair as git does: while there is room, and then in the place of the worst, or the
/// first of equally bad ones. So where a pair stands may not be the order of the paths, and of
/// equally good ones the first in this list goes first.
fn keep_best(best: &mut Vec<Ranked>, pair: Ranked) {
    if best.len() < CANDIDATES {
        best.push(pair);
        return;
    }
    let worst = best.iter_mut().min_by_key(|(rank, _)| *rank);
    if let Some(worst) = worst.filter(|worst| pair.0 > worst.0) {
        *worst = pair;
    }
}

/// Of all pairs the most alike first, and of equal ones those with one name.
fn all_pairs<'a>(
    old: &Files<'a>,
    new: &Files<'a>,
    likeness: &mut Likeness<'a>,
) -> Result<Vec<Rename>, Stop> {
    if old.len().saturating_mul(new.len()) > MOST_PAIRS {
        return Err(Stop::Limit);
    }
    let mut ranked = Vec::new();
    for (to, new) in new {
        let mut best = Vec::with_capacity(CANDIDATES);
        for (from, old) in old {
            let rank = (likeness.of(old, new)?, name(old) == name(new));
            // Also one that is not alike at all, since it takes a place in the list.
            keep_best(&mut best, (rank, (*from, *to)));
        }
        ranked.extend(best.into_iter().filter(|((alike, _), _)| *alike >= ALIKE));
    }
    // Sorting keeps equal ones in their order.
    ranked.sort_by_key(|(rank, _)| Reverse(*rank));
    let (mut gone, mut found) = (HashSet::new(), HashSet::new());
    let mut renames = Vec::new();
    for (_, (from, to)) in ranked {
        if !gone.contains(&from) && !found.contains(&to) {
            gone.insert(from);
            found.insert(to);
            renames.push((from, to));
        }
    }
    Ok(renames)
}
