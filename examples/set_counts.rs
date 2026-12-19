use competition::{CountTable, SetExt};
use std::io::{self, Write};

fn solve(input: &str) -> io::Result<()> {
    let mut tokens = input.split_whitespace();
    let q: usize = tokens.next().unwrap().parse().unwrap();
    let mut counts = CountTable::<usize>::new();
    let mut out = io::BufWriter::new(io::stdout().lock());
    for _ in 0..q {
        let k = tokens.next().unwrap().parse().unwrap();
        let v = tokens.next().unwrap().parse().unwrap();
        counts.set(k, v);
        writeln!(out, "{} {}", counts.total(), counts.distinct())?;
    }
    out.flush()
}

fn main() -> io::Result<()> {
    solve(&io::read_to_string(io::stdin())?)
}
