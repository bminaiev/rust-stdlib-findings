//! Print one decimal i64 per line, in the original input order.
use rust_stdlib_findings::{drift, nth};
use std::io::{self, BufWriter, Write};

fn usage() -> ! {
    eprintln!("usage: generate nth N  (N >= 1024)\n       generate sort N (N >= 16384)");
    std::process::exit(2);
}

fn main() -> io::Result<()> {
    let mut args = std::env::args().skip(1);
    let kind = args.next().unwrap_or_else(|| usage());
    let n = args
        .next()
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or_else(|| usage());
    if args.next().is_some() {
        usage();
    }

    let keys = match kind.as_str() {
        "nth" if n >= 1_024 => nth::input(n),
        "sort" if n >= 16_384 => drift::input(n),
        _ => usage(),
    };

    let mut out = BufWriter::new(io::stdout().lock());
    for key in keys {
        writeln!(out, "{key}")?;
    }
    out.flush()
}
