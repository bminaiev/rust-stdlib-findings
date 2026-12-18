//! Construct a fixed median-selection input using 17 distinct integers.

use crate::sample;

pub const ROUNDS: usize = 16;

/// Generate `n` keys for median selection with `select_nth_unstable(n / 2)`.
///
/// # Panics
/// Panics if `n < 1_024`.
pub fn input(n: usize) -> Vec<i64> {
    assert!(n >= 1_024);
    let mut keys = vec![ROUNDS as i64; n];
    let mut ids: Vec<_> = (0..n).collect();
    let mut active = ids.as_mut_slice();
    for rank in 0..ROUNDS as i64 {
        let chosen = sample::<4, 7>(active.len());
        let pivot = *chosen.last().unwrap();
        // On the path to the last chosen leaf, the three children give
        // a >= rank+1, b = rank, c = rank+1. Rust's median3 returns c
        // even when a == c. This tie rule matters for replaying the swaps.
        for &i in &chosen {
            keys[active[i]] = rank;
        }
        keys[active[pivot]] = rank + 1;

        // On the last round the unmarked elements tie the pivot, so it
        // no longer matters which of them is selected or where they move.
        if rank + 1 < ROUNDS as i64 {
            permute(active, pivot, &keys, rank);
            active = &mut active[chosen.len()..];
        }
    }
    keys
}

/// Replay the small-record cyclic Lomuto permutation on original indices.
/// The pivot is at zero. Slot one is saved and processed after all the others.
fn permute(ids: &mut [usize], pivot: usize, keys: &[i64], rank: i64) {
    ids.swap(0, pivot);
    let saved = ids[1];
    let mut left = 1;
    for hole in 1..ids.len() {
        let next = ids.get(hole + 1).copied().unwrap_or(saved);
        ids[hole] = ids[left];
        ids[left] = next;
        left += usize::from(keys[next] == rank);
    }
    ids.swap(0, left - 1);
}
