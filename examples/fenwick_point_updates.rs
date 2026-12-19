use competition::{AddAtExt, Additive, FenwickTree};
use std::io::{self, Write};

fn solve(input: &str) -> io::Result<()> {
    let mut tokens = input
        .split_ascii_whitespace()
        .map(|t| t.parse::<i64>().unwrap());
    let mut next = || tokens.next().unwrap();
    let (n, q) = (next() as usize, next() as usize);
    let mut a = FenwickTree::new((0..n).map(|_| next()), Additive::<i64>::new());
    let mut out = io::BufWriter::new(io::stdout().lock());
    for _ in 0..q {
        match next() {
            0 => {
                let p = next() as usize;
                a.add_at(p, next());
            }
            1 => {
                let p = next() as usize;
                a.set(p, next());
            }
            2 => writeln!(out, "{}", a[next() as usize])?,
            _ => {
                let l = next() as usize;
                writeln!(out, "{}", a.fold(l..next() as usize))?;
            }
        }
    }
    out.flush()
}

fn main() -> io::Result<()> {
    solve(&io::read_to_string(io::stdin())?)
}
