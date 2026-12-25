use competition::{Scanner, SetExt};
use std::collections::HashSet;
use std::io::{self, Write};

fn solve(sc: &mut Scanner) -> io::Result<()> {
    let (_n, q) = (sc.usize(), sc.usize());
    let mut seen = HashSet::<usize>::new();
    let mut out = io::BufWriter::new(io::stdout().lock());
    for _ in 0..q {
        seen.set(sc.usize(), sc.usize() == 1);
        writeln!(out, "{}", seen.len())?;
    }
    out.flush()
}

fn main() -> io::Result<()> {
    solve(&mut Scanner::new(io::read_to_string(io::stdin())?))
}
