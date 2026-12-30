//! The Functions that were opened, kept for as long as their Pull request is open (D-165).

use std::sync::{Arc, Mutex};

use core_rules::inside::{Giver, Line, Use};
use core_rules::map::BlockId;

use super::gate::Gate;
use super::{ComparedWith, OpenedFunction};
use crate::api::lock;

/// The most answers that are kept (D-120).
const MOST: usize = 64;

/// The most that the kept answers may weigh together, but for the last one.
const HEAVIEST: u64 = 128_000_000;

/// What an answer may take for each byte of its Function in a Commit. The most found was 97, for a
/// TypeScript Function with 65,600 inputs of one letter that all differ (D-171).
const OF_A_BYTE: u64 = 100;

/// What it may take for each step in a Commit beside that. The most found was about 1,800, for
/// conditions within conditions that all differ. Beside that it can name what it calls, with up to
/// 1,000 bytes (D-198).
const OF_A_STEP: u64 = 3_100;

/// What it may take for each call in a Commit beside that: its answer, and the name in it, which has
/// up to 1,000 bytes (D-213).
const OF_A_CALL: u64 = 1_024;

/// What it takes for each line of what is used: one in the list, one on the floor, and in each
/// Commit one more in the step if only its closures name it.
const OF_A_USE: u64 = (size_of::<Use>() + size_of::<Line>() + 2 * size_of::<Giver>()) as u64;

/// What an answer is made of, for an estimate of the memory it takes. Each is for both Commits
/// together.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Size {
    /// The bytes of the lines that the Function stands on.
    pub(super) bytes: usize,
    pub(super) steps: usize,
    /// The calls of the steps, and those that belong to none.
    pub(super) calls: usize,
    /// The lines of what is used.
    pub(super) uses: usize,
}

impl Size {
    fn weight(self) -> u64 {
        let of = |count: usize, each: u64| (count as u64).saturating_mul(each);
        of(self.bytes, OF_A_BYTE)
            .saturating_add(of(self.steps, OF_A_STEP))
            .saturating_add(of(self.calls, OF_A_CALL))
            .saturating_add(of(self.uses, OF_A_USE))
    }
}

/// The answers of one Pull request, the one asked for longest ago first.
#[derive(Default)]
pub(in crate::api) struct Kept {
    all: Mutex<Vec<One>>,
    /// Where one that asks over the socket waits for the one before it. It is here so that each
    /// opening of a Pull request has its own, whatever still hangs in the one before.
    pub(super) gate: Gate,
}

/// What is known of a Function that was opened.
#[derive(Clone)]
pub(super) struct Known {
    pub(super) function: Arc<OpenedFunction>,
    pub(super) compared_with: Option<Arc<ComparedWith>>,
}

struct One {
    id: BlockId,
    known: Known,
    weight: u64,
}

impl Kept {
    /// The answer for this id, which is from now on the one asked for last.
    pub(super) fn get(&self, id: &BlockId) -> Option<Known> {
        let mut all = lock(&self.all);
        let at = all.iter().position(|one| one.id == *id)?;
        let one = all.remove(at);
        let known = one.known.clone();
        all.push(one);
        Some(known)
    }

    /// Keeps this one, and lets go of the oldest that are too many or too heavy. This one stays,
    /// however heavy it is.
    pub(super) fn keep(&self, id: BlockId, known: Known, size: Size) {
        let weight = size.weight();
        // What goes can be large, so it is let go after the lock.
        let _gone: Vec<One> = {
            let mut all = lock(&self.all);
            // Two who asked at once have both read it.
            let twice = all.iter().position(|one| one.id == id);
            let twice = twice.map(|at| all.remove(at));
            let mut sum = weight;
            let older = all.iter().rev().take(MOST - 1).take_while(|one| {
                sum = sum.saturating_add(one.weight);
                sum <= HEAVIEST
            });
            let gone = all.len() - older.count();
            let gone = all.drain(..gone).chain(twice).collect();
            all.push(One { id, known, weight });
            gone
        };
    }
}

#[cfg(test)]
mod tests {
    use core_rules::inside::{Called, Compared, Input, NotOpened, Sheet, Sides};
    use core_rules::model::{QualifiedName, RepoPath};

    use super::*;

    fn id(number: usize) -> BlockId {
        let name = QualifiedName::new(&format!("f{number}")).unwrap();
        BlockId::function(&RepoPath::new("a.rs").unwrap(), &name)
    }

    fn answer() -> Known {
        let function = OpenedFunction::Refused(Sides::Head(NotOpened::NoBody));
        Known {
            function: Arc::new(function),
            compared_with: None,
        }
    }

    /// Keeps the answer for a Function of so many bytes.
    fn keep(kept: &Kept, number: usize, bytes: u64) {
        let size = Size {
            bytes: bytes as usize,
            ..Size::default()
        };
        kept.keep(id(number), answer(), size);
    }

    /// Those that are kept, the one asked for longest ago first.
    fn there(kept: &Kept) -> Vec<BlockId> {
        lock(&kept.all).iter().map(|one| one.id.clone()).collect()
    }

    fn ids(numbers: impl IntoIterator<Item = usize>) -> Vec<BlockId> {
        numbers.into_iter().map(id).collect()
    }

    #[test]
    fn a_size_weighs_100_a_byte_3100_a_step_1024_a_call_and_52_a_line_of_use() {
        let size = |bytes, steps, calls, uses| Size {
            bytes,
            steps,
            calls,
            uses,
        };
        assert_eq!(size(1, 0, 0, 0).weight(), 100);
        assert_eq!(size(0, 1, 0, 0).weight(), 3_100);
        assert_eq!(size(0, 0, 1, 0).weight(), 1_024);
        assert_eq!(size(0, 0, 0, 1).weight(), 52);
        assert_eq!(size(100, 10, 2, 3).weight(), 43_204);
        assert_eq!(size(usize::MAX, 1, 1, 1).weight(), u64::MAX);
    }

    /// An input of one letter takes a byte and the comma behind it. If these grow, the 100 has to
    /// be measured again (D-171).
    #[test]
    fn what_the_shortest_input_takes_is_what_its_two_bytes_weigh() {
        let input = size_of::<Compared<Input>>() + size_of::<Sheet>();
        assert_eq!(input, 192);
    }

    /// So much more than before D-198 a step takes at most: the answer and the longest name that an
    /// Indexer gives.
    #[test]
    fn what_a_step_says_of_its_call_is_in_its_weight() {
        let longest = 1_000;
        assert_eq!(size_of::<Option<Called>>(), 24);
        assert!(2_050 + 24 + longest <= OF_A_STEP);
        assert_eq!(size_of::<Called>() as u64 + longest, OF_A_CALL);
    }

    #[test]
    fn at_most_64_are_there_and_the_one_asked_for_longest_ago_goes_first() {
        let kept = Kept::default();
        (0..64).for_each(|number| keep(&kept, number, 1));
        assert_eq!(there(&kept), ids(0..64));
        assert!(kept.get(&id(0)).is_some());
        keep(&kept, 64, 1);
        assert_eq!(there(&kept), ids((2..64).chain([0, 64])));
        assert!(kept.get(&id(1)).is_none());
        assert_eq!(there(&kept), ids((2..64).chain([0, 64])));
    }

    #[test]
    fn together_they_weigh_128_million_at_most() {
        assert_eq!(HEAVIEST, 128_000_000);
        let half = 640_000;
        let kept = Kept::default();
        keep(&kept, 0, half);
        keep(&kept, 1, half);
        assert_eq!(there(&kept), ids([0, 1]));
        keep(&kept, 2, 0);
        assert_eq!(there(&kept), ids([0, 1, 2]));
        keep(&kept, 3, 1);
        assert_eq!(there(&kept), ids([1, 2, 3]));
        keep(&kept, 4, 2 * half);
        assert_eq!(there(&kept), ids([4]));
    }

    /// One that is lighter and older doesn't stay in the place of one that is newer.
    #[test]
    fn the_last_one_stays_however_heavy_it_is_until_the_next_one_comes() {
        let kept = Kept::default();
        keep(&kept, 0, 1);
        keep(&kept, 1, HEAVIEST);
        assert_eq!(there(&kept), ids([1]));
        assert!(kept.get(&id(1)).is_some());
        keep(&kept, 2, 1);
        assert_eq!(there(&kept), ids([2]));
    }

    #[test]
    fn one_that_two_have_opened_at_once_is_there_once_with_the_later_answer() {
        let kept = Kept::default();
        keep(&kept, 0, 1);
        keep(&kept, 1, 1);
        keep(&kept, 0, 1);
        assert_eq!(there(&kept), ids([1, 0]));

        // The one before it doesn't count towards the weight either.
        let kept = Kept::default();
        let most = 1_280_000;
        keep(&kept, 0, 1);
        keep(&kept, 1, most - 1);
        keep(&kept, 2, 0);
        let size = Size {
            bytes: 1,
            ..Size::default()
        };
        let later = answer();
        kept.keep(id(0), later.clone(), size);
        assert_eq!(there(&kept), ids([1, 2, 0]));
        let now = kept.get(&id(0)).unwrap();
        assert!(Arc::ptr_eq(&now.function, &later.function));
    }
}
