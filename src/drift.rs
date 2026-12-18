//! Construct fixed inputs for stable driftsort on eight-byte records.

use crate::sample;

/// Driftsort's approximate square root for lengths above 4096.
fn threshold(n: usize) -> usize {
    let shift = n.ilog2().div_ceil(2);
    ((1 << shift) + (n >> shift)) / 2
}

/// Generate `n` keys for stable sorting with `slice::sort`.
///
/// # Panics
/// Panics if `n < 16_384`.
pub fn input(n: usize) -> Vec<i64> {
    assert!(n >= 16_384);
    let mut keys = vec![0; n];
    let scratch = n.div_ceil(2).max(1_000_000);
    let step = threshold(n);
    // The initial scan rejects every run, so the logical runs have size
    // step, except possibly the last. Powersort compares scaled midpoints.
    let scale = (1_u64 << 62).div_ceil(n as u64);
    let midpoints: Vec<_> = (0..n)
        .step_by(step)
        .map(|i| (i + (i + step).min(n)) as u64 * scale)
        .collect();
    fill(&mut keys, &midpoints, step, scratch);
    keys
}

fn fill(keys: &mut [i64], midpoints: &[u64], step: usize, scratch: usize) {
    if keys.len() > scratch {
        // The shallowest split separates the two children at the highest
        // bit where any two midpoints differ. Descend until a chunk fits.
        let bit = (midpoints[0] ^ midpoints.last().unwrap()).ilog2();
        let at = midpoints.partition_point(|m| (m >> bit) & 1 == 0);
        let (left, right) = keys.split_at_mut(at * step);
        fill(left, &midpoints[..at], step, scratch);
        fill(right, &midpoints[at..], step, scratch);
        return;
    }

    let budget = 2 * keys.len().ilog2();
    let mut live: Vec<_> = (0..keys.len()).collect();
    for round in 0..budget {
        // All sampled minima disappear together in the equality partition.
        // Every other element keeps its relative position.
        for i in sample::<0, 4>(live.len()) {
            keys[live[i]] = i64::from(round) - i64::from(budget);
        }
        live.retain(|&i| keys[i] == 0);
    }
    // After budget rounds the eager scan sees ascending teeth just too
    // short to recognize as runs. Align the drops to its 32-element stride.
    let period = (threshold(live.len()) - 1).min(step - budget as usize - 1) / 32 * 32;
    for (i, id) in live.into_iter().enumerate() {
        keys[id] = (i % period) as i64;
    }
}
