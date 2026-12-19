use competition::{LookupExt, SetExt};
use std::io::{self, Write};

type Table = std::collections::HashMap<u64, u64>;

fn solve(input: &str) -> io::Result<()> {
    let mut tokens = input.split_whitespace();
    let q: usize = tokens.next().unwrap().parse().unwrap();
    let mut a = Table::new();
    let mut out = io::BufWriter::new(io::stdout().lock());
    for _ in 0..q {
        let op = tokens.next().unwrap();
        let key = tokens.next().unwrap().parse().unwrap();
        if op == "0" {
            a.set(key, tokens.next().unwrap().parse().unwrap());
        } else {
            writeln!(out, "{}", a.lookup(&key).copied().unwrap_or(0))?;
        }
    }
    out.flush()
}

fn main() -> io::Result<()> {
    solve(&io::read_to_string(io::stdin())?)
}
