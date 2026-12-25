//! Sorts lists with little code. The standard library makes 4 to 20 kB of it for
//! every type and every order, which would be a tenth of the whole program.

use std::cmp::Ordering;
use std::mem;

/// Moving the elements one by one is fastest in lists up to this length.
const SHORT: usize = 20;

/// Sorts a list. Equal elements stay in their order. A list has fewer than 2^32
/// elements, as the size of all input is limited.
pub fn sort_by<T>(items: &mut [T], compare: impl Fn(&T, &T) -> Ordering) {
    if items.len() > SHORT {
        let mut order: Vec<u32> = (0..items.len() as u32).collect();
        sort_numbers(&mut order, &|a, b| {
            let both = items.get(a as usize).zip(items.get(b as usize));
            both.map_or(Ordering::Equal, |(a, b)| compare(a, b))
        });
        arrange(items, &mut order);
        return;
    }
    for end in 2..=items.len() {
        let mut sorted = items.get_mut(..end).unwrap_or_default();
        while let [.., before, last] = sorted
            && compare(before, last).is_gt()
        {
            mem::swap(before, last);
            sorted = sorted.split_last_mut().map_or(&mut [], |(_, rest)| rest);
        }
    }
}

/// Sorts a list by a part of its elements.
pub fn sort_by_key<T, K: Ord>(items: &mut [T], key: impl Fn(&T) -> K) {
    sort_by(items, |a, b| key(a).cmp(&key(b)));
}

/// Sorts numbers that stand for something else. This is the only long list for
/// which there is code, so the order is not known when it is compiled.
pub fn sort_numbers(numbers: &mut [u32], compare: &dyn Fn(u32, u32) -> Ordering) {
    numbers.sort_by(|&a, &b| compare(a, b));
}

/// Moves the elements to their new places. For each place, `order` has the
/// place where its element is now.
fn arrange<T>(items: &mut [T], order: &mut [u32]) {
    for start in 0..items.len() {
        // Everything on the way back to the start moves by one step.
        let mut at = start;
        while let Some(from) = order.get_mut(at) {
            let from = mem::replace(from, at as u32) as usize;
            if from == start || from >= items.len() {
                break;
            }
            items.swap(at, from);
            at = from;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_like_the_standard_library() {
        let mut state = 1_u32;
        for length in (0..70).chain([500, 3000]) {
            for keys in [1, 2, 7, 1000, u32::MAX] {
                let mut next = || {
                    state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    (state >> 8) % keys
                };
                let list: Vec<_> = (0..length).map(|place| (next(), place)).collect();
                let mut expected = list.clone();
                expected.sort_by_key(|&(key, _)| key);
                let mut sorted = list.clone();
                sort_by_key(&mut sorted, |&(key, _)| key);
                assert_eq!(sorted, expected);
                sort_by(&mut sorted, |a, b| b.0.cmp(&a.0));
                expected.sort_by_key(|&(key, _)| std::cmp::Reverse(key));
                assert_eq!(sorted, expected);
            }
        }
    }
}
