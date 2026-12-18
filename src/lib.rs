//! Deterministic inputs for Rust 1.100.1 slice selection and stable sorting.
pub mod drift;
pub mod nth;

/// Return a small set of leaves that determines a bound on Rust's pseudomedian.
/// At each median of three, two children at or below x suffice. Follow the
/// specified two of the three sampled eighths (0, 4, 7) down to the same cutoff.
fn sample<const A: usize, const B: usize>(n: usize) -> Vec<usize> {
    fn visit<const A: usize, const B: usize>(base: usize, n: usize, indices: &mut Vec<usize>) {
        if n < 8 {
            indices.push(base);
        } else {
            let eighth = n / 8;
            visit::<A, B>(base + A * eighth, eighth, indices);
            visit::<A, B>(base + B * eighth, eighth, indices);
        }
    }
    let mut indices = Vec::new();
    visit::<A, B>(0, n, &mut indices);
    indices
}
