use std::collections::{BTreeMap, BTreeSet, VecDeque};

use super::Sides;

/// Something in the base and what it is matched with in the head, by their places.
pub(super) type Pair = (usize, usize);

/// Matches equal keys in order, as many as possible. Where several answers match as many, the one
/// that takes the earliest of the base wins, and then the earliest of the head (D-121). What has
/// no key is matched with nothing.
///
/// It takes time and memory by the product of the two lengths, so it is only for steps, of which
/// there are never too many.
pub(super) fn in_order<K: Ord>(base: &[Option<K>], head: &[Option<K>]) -> Vec<Pair> {
    // A number for each key, so that comparing two takes no longer if they are long.
    let keys: BTreeMap<&K, usize> = base.iter().flatten().zip(0..).collect();
    let number = |key: &Option<K>| keys.get(key.as_ref()?).copied();
    let base: Vec<_> = base.iter().map(number).collect();
    let head: Vec<_> = head.iter().map(number).collect();

    // For each place in the base, the last one first, and each in the head: how many can be
    // matched from there on. One place more on each side stands for the end.
    let mut most = vec![vec![0_u16; head.len() + 1]];
    for one in base.iter().rev() {
        let mut row = most.last().cloned().unwrap_or_default();
        let mut behind = 0;
        let mut after = 0;
        for (here, other) in row.iter_mut().rev().skip(1).zip(head.iter().rev()) {
            let without = *here;
            *here = match one.is_some() && one == other {
                true => behind + 1,
                false => without.max(after),
            };
            (behind, after) = (without, *here);
        }
        most.push(row);
    }
    most.reverse();
    let most = |(base, head): Pair| most.get(base).and_then(|row| row.get(head)).copied();

    let mut pairs = Vec::new();
    let mut from = 0;
    for (place, one) in base.iter().enumerate().filter(|(_, one)| one.is_some()) {
        let mut others = head.iter().enumerate().skip(from);
        let Some((other, _)) = others.find(|(_, other)| one == *other) else {
            continue;
        };
        if most((place + 1, other + 1)).map(|rest| rest + 1) == most((place, from)) {
            pairs.push((place, other));
            from = other + 1;
        }
    }
    pairs
}

/// Matches the first with a key in the base with the first with that key in the head, the second
/// with the second and so on, wherever they stand. In the order of the head.
pub(super) fn by_key<K: Ord>(
    base: impl IntoIterator<Item = K>,
    head: impl IntoIterator<Item = K>,
) -> Vec<Pair> {
    let mut places = BTreeMap::<K, VecDeque<usize>>::new();
    for (place, key) in base.into_iter().enumerate() {
        places.entry(key).or_default().push_back(place);
    }
    let pairs = head.into_iter().enumerate().filter_map(|(place, key)| {
        let first = places.get_mut(&key)?.pop_front()?;
        Some((first, place))
    });
    pairs.collect()
}

/// One list of both, in the order of the head. What only the base has stands behind what it stood
/// behind there, and before what is new in that place.
pub(super) fn merge<T>(base: Vec<T>, head: Vec<T>, pairs: &[Pair]) -> Vec<Sides<T>> {
    let in_base: BTreeMap<usize, usize> = pairs.iter().map(|&(base, head)| (head, base)).collect();
    let matched: BTreeSet<usize> = in_base.values().copied().collect();
    let mut base: Vec<_> = base.into_iter().map(Some).collect();
    let mut list = Vec::new();

    let gone = |base: &mut Vec<Option<T>>, from: usize| -> Vec<Sides<T>> {
        let places = (from..base.len()).take_while(|place| !matched.contains(place));
        let taken = places.filter_map(|place| base.get_mut(place)?.take());
        taken.map(Sides::Base).collect()
    };
    list.append(&mut gone(&mut base, 0));
    for (place, head) in head.into_iter().enumerate() {
        let partner = in_base.get(&place).copied();
        let before = partner.and_then(|partner| base.get_mut(partner)?.take());
        list.push(match before {
            Some(base) => Sides::Both { base, head },
            None => Sides::Head(head),
        });
        if let Some(partner) = partner {
            list.append(&mut gone(&mut base, partner + 1));
        }
    }
    list
}
