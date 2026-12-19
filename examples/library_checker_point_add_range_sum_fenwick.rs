use competition::{AddAtExt, Additive, FenwickTreeExt};
use std::io::{self, Write};

fn solve(input: &str) -> io::Result<()> {
    let mut tokens = input
        .split_ascii_whitespace()
        .map(|t| t.parse::<i64>().unwrap());
    let n = tokens.next().unwrap() as usize;
    let q = tokens.next().unwrap() as usize;
    let mut a = tokens.by_ref().take(n).fenwick_tree(Additive::<i64>::new());
    let mut out = io::BufWriter::new(io::stdout().lock());
    for _ in 0..q {
        let kind = tokens.next().unwrap();
        let x = tokens.next().unwrap() as usize;
        let y = tokens.next().unwrap();
        if kind == 0 {
            a.add_at(x, y);
        } else {
            writeln!(out, "{}", a.fold(x..y as usize))?;
        }
    }
    out.flush()
}

fn main() -> io::Result<()> {
    solve(&io::read_to_string(io::stdin())?)
}
