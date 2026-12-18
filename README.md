# Worst-case comparisons in Rust slice selection and stable sort

On the adversarial inputs in this repository, **Rust 1.100.1** took **3.32 billion comparisons** to select the median of 32,768 integers and **1.35 billion comparisons** to stably sort 10 million integers. Both operations returned correct results. The issue is how much work their fallbacks can do.

| Operation | Documented worst case | Worst-case comparisons in the pinned algorithm |
|---|---|---|
| [`slice::select_nth_unstable`][nth-doc] | O(n) | Superpolynomial lower bound |
| [`slice::sort`][sort-doc] | O(n log n) | Θ(n√n) |

The generators produce fixed `Vec<i64>` inputs before the library call. They use ordinary signed ordering. All Rust source links point to [commit `20ddd0171`][rust]. The analysis assumes a constant-cost comparison and the default x86-64 standard library implementation.

## Measurements

| Operation | Elements | Random comparisons | Adversarial comparisons | Random time | Adversarial time |
|---|---:|---:|---:|---:|---:|
| Median selection | 8,192 | 17,571 | 53,529,863 | 0.012 ms | 19.17 ms |
| Median selection | 16,384 | 36,182 | 344,537,681 | 0.023 ms | 127.58 ms |
| Median selection | 32,768 | 70,865 | 3,323,538,208 | 0.046 ms | 1,253.41 ms |
| Stable sort | 1,000,000 | 20,815,218 | 107,284,622 | 15.39 ms | 78.46 ms |
| Stable sort | 10,000,000 | 241,562,139 | 1,351,734,330 | 203.05 ms | 1,263.37 ms |

We counted calls to `a.cmp(b)` using `select_nth_unstable_by` and `sort_by`. The random comparison counts use full-width SplitMix64 values with initial state 0. We timed the ordinary methods separately, without counters, input generation, copying or validation.

Timings are means on one pinned CPU thread of an Intel Core i9-12900K running Linux, compiled in release mode with `-C target-cpu=native`. After one warm-up, we used five trials per selection case and 12 per sort case at 1 million elements. At 10 million we used 120 random trials and eight repetitions of the generated input. Random trials use successive seeds starting at 0. Timings vary with hardware.

## Why the inputs work

Both algorithms [choose pivots recursively][pivot] by taking the median of three samples, each drawn from a region one eighth the size of its parent. Two low samples force a low median. The [shared generator helper](src/lib.rs) follows two branches per level, so it can force a low pivot by setting just `2^floor(log₈ n)` keys, or Θ(∛n) per round.

### Median selection discards one equal element at a time

The [selection generator](src/nth.rs) uses just 17 distinct values. It forces 16 increasing pivots, bypassing [introselect's equal-pivot shortcut][introselect]. At 32,768 elements, only 272 positions leave the active slice before the fallback receives **32,496 copies of 16** and target index 16,112. Starting with an entirely equal array would trigger the shortcut instead.

Two steps in `select.rs` explain the cost.

1. [`median_of_ninthers` (lines 219–243)][ninthers] recursively selects the median of a sample, then calls [`partition`][partition] with a strict less-than comparison. On equal keys, the number of smaller elements is zero.
2. [`median_of_medians` (lines 201–212)][discard] sees `p = 0` and continues with `v[1..]` and `k - 1`. It pays for a new recursive pivot selection on every iteration.

For an equal slice of length `m` and an interior target `k`, the fallback comparison count `F` obeys the following recurrence above the small-sort cutoff.

```text
F(m, k) = F(m - 1, k - 1) + F(f(m), floor(f(m) / 2)) + Θ(m)
```

The [sample size `f(m)`][ninthers] is `floor(m / 12)` up to 1,024, `floor(m / 64)` through 131,072 and `floor(m / 1024)` thereafter. Even the smallest fraction gives a sample of size Θ(m).

For a target between one third and one half of the slice, the first `floor(m / 4)` iterations each recursively select a median from Θ(m) equal keys. If each such selection costs Ω(mᵈ), the sum costs Ω(mᵈ⁺¹). Induction from d = 0 gives a lower bound exceeding every fixed polynomial. The 16 initial rounds remove only O(∛n) elements, so the remaining target is in this range for sufficiently large n.

### Stable sort repeatedly scans the same run

The [stable-sort generator](src/drift.rs) places small groups of minimum keys among ascending runs. Each group forces [two partition passes][two-passes] while preserving the order of the remaining keys. Once quicksort exhausts its [logarithmic budget][budget], it [switches to eager driftsort][fallback].

The issue is in [`create_run`, `stable/drift.rs` lines 233–256][create-run]. It calls [`find_existing_run`][scan] to scan to the next drop. If the run falls just short of the [roughly √n threshold][threshold], eager mode consumes only [32 elements for `i64`][small]. The [outer loop][advance] advances by that amount and scans much of the same run again.

At 1 million elements the fallback's threshold is 999. For each complete ascending run of length 960 away from the tail, the failed scans alone cost

```text
960 + 928 + 896 + … + 32 = 14,880 comparisons
```

We tagged each record with its original index and compared only the keys. The same two records at the first drop from 959 to 0 were compared **30 times**. At 10 million, a run of length 2,240 in the last group produced **70 comparisons of the same pair**.

For run length P = Θ(√n), the sum above is Θ(P²). There are Θ(n/P) such runs, giving Θ(n√n) comparisons. For example, at sufficiently large powers of four, the initial merge tree splits the input into two equal halves. Each half retains all but O(∛n log n) elements when it reaches the fallback. For the upper bound, each failed scan examines O(√n) keys and makes progress, successful scans consume the runs they find, and the remaining partition and merge work costs O(n log n).

### How much of the comparison count comes from rescanning?

**Most comparisons at these sizes still come from quicksort.** Its depth limit keeps that part within O(n log n). The overlapping scans are what break the bound.

| Elements | Partition passes, modeled | Overlapping scans, modeled | Scan share of measured total |
|---|---:|---:|---:|
| 1,000,000 | 75,909,940 | 15,448,224 | 14.4% |
| 10,000,000 | 859,316,576 | 306,895,392 | 22.7% |

We calculated the two component counts from the generator and the pinned source. The measured totals also include pivot selection, small sorts, merging and the initial run scan. For each round on `m` keys, the two partition passes cost `2(m − 1)`. For a fallback group of length `s` and period `P`, sum `P − (i mod P)` at offsets `i = 0, 32, 64, …` while at least the run threshold remains. At 10 million, the three groups entering eager mode have lengths 2,494,644, 2,494,644 and 4,994,328, with periods 1,632, 1,632 and 2,240.

## Reproduce the results

The crate has no external dependencies. [rust-toolchain.toml](rust-toolchain.toml) pins Rust 1.100.1. From the repository root, generate one signed decimal integer per line, without a header. Preserve order and duplicates.

```sh
cargo build --release --locked --bin generate
target/release/generate nth 8192 > target/nth.txt
target/release/generate sort 1000000 > target/sort.txt
```

The minimum lengths are 1,024 for selection and 16,384 for stable sort. Start selection at 8,192. Even 32,768 elements require billions of comparisons, so use the million-element sizes only for sorting.

### Count comparisons directly in Rust

Create the `examples/` directory, save this snippet as `examples/count.rs` and run `cargo run --release --locked --example count`. It generates the inputs in memory and prints the comparison count for the largest input of each kind.

```rust
use rust_stdlib_findings::{drift, nth};

fn main() {
    let mut v = nth::input(32_768);
    let k = v.len() / 2;
    let mut count = 0_u64;
    let (_, median, _) = v.select_nth_unstable_by(k, |a, b| {
        count += 1;
        a.cmp(b)
    });
    assert_eq!(*median, 16);
    println!("median selection {count}");

    let mut v = drift::input(10_000_000);
    let mut count = 0_u64;
    v.sort_by(|a, b| {
        count += 1;
        a.cmp(b)
    });
    assert!(v.is_sorted());
    println!("stable sort {count}");
}
```

[rust]: https://github.com/rust-lang/rust/tree/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf
[nth-doc]: https://github.com/rust-lang/rust/blob/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/slice/mod.rs#L3474-L3495
[sort-doc]: https://github.com/rust-lang/rust/blob/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/alloc/src/slice.rs#L70-L73
[pivot]: https://github.com/rust-lang/rust/blob/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/slice/sort/shared/pivot.rs#L26-L72
[introselect]: https://github.com/rust-lang/rust/blob/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/slice/sort/select.rs#L80-L123
[ninthers]: https://github.com/rust-lang/rust/blob/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/slice/sort/select.rs#L219-L243
[partition]: https://github.com/rust-lang/rust/blob/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/slice/sort/unstable/quicksort.rs#L82-L88
[discard]: https://github.com/rust-lang/rust/blob/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/slice/sort/select.rs#L201-L212
[two-passes]: https://github.com/rust-lang/rust/blob/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/slice/sort/stable/quicksort.rs#L63-L74
[budget]: https://github.com/rust-lang/rust/blob/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/slice/sort/stable/drift.rs#L262-L270
[fallback]: https://github.com/rust-lang/rust/blob/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/slice/sort/stable/quicksort.rs#L31-L36
[create-run]: https://github.com/rust-lang/rust/blob/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/slice/sort/stable/drift.rs#L233-L256
[scan]: https://github.com/rust-lang/rust/blob/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/slice/sort/shared/mod.rs#L32-L45
[threshold]: https://github.com/rust-lang/rust/blob/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/slice/sort/stable/drift.rs#L32-L43
[small]: https://github.com/rust-lang/rust/blob/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/slice/sort/shared/smallsort.rs#L180
[advance]: https://github.com/rust-lang/rust/blob/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/slice/sort/stable/drift.rs#L108-L114
