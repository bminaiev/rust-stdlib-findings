# Rust slice input generators

Generate deterministic `i64` inputs for median selection and stable sorting on Rust 1.100.1 (`20ddd0171`). Both generators depend on that version’s pivot sampling and partition behavior. The crate has no external dependencies.

## Generate text files

Run these commands from the repository root with rustup installed. Each file contains exactly the requested number of signed decimal integers, one per line, without a header. Keep the original order and all duplicates.

```sh
cargo build --release --locked --bin generate
target/release/generate nth 8192 > target/nth.txt
target/release/generate sort 1000000 > target/sort.txt
```

The generator only writes the input. The examples put the files under `target/`, which Git ignores.

## Generate vectors directly in Rust

### Median selection

[`nth::input`](src/nth.rs) tracks the positions of the remaining elements through 16 partitions and fills the remainder with equal keys. Use the middle index. The minimum length is 1,024. Start with 8,192 because selecting the median at 32,768 already takes billions of comparisons on this version.

```rust
let mut v = rust_stdlib_findings::nth::input(8_192);
let k = v.len() / 2;
let (_, median, _) = v.select_nth_unstable(k);
assert_eq!(*median, 16);
```

### Stable sorting

[`drift::input`](src/drift.rs) places groups of minima around ascending runs that fall just below the fallback’s run-length threshold. Use the stable `sort` method. The minimum length is 16,384. Change the length to `10_000_000` for the larger case.

```rust
let mut v = rust_stdlib_findings::drift::input(1_000_000);
v.sort();
assert!(v.is_sorted());
```
