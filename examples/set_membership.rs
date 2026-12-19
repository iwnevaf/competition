use competition::SetExt;
use std::collections::HashSet;
use std::io::{self, Write};

fn solve(input: &str) -> io::Result<()> {
    let mut tokens = input.split_whitespace();
    let _n: usize = tokens.next().unwrap().parse().unwrap();
    let q: usize = tokens.next().unwrap().parse().unwrap();
    let mut seen = HashSet::<usize>::new();
    let mut out = io::BufWriter::new(io::stdout().lock());
    for _ in 0..q {
        let i = tokens.next().unwrap().parse().unwrap();
        seen.set(i, tokens.next().unwrap() == "1");
        writeln!(out, "{}", seen.len())?;
    }
    out.flush()
}

fn main() -> io::Result<()> {
    solve(&io::read_to_string(io::stdin())?)
}
