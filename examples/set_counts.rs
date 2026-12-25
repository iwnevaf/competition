use competition::{CountTable, Scanner, SetExt};
use std::io::{self, Write};

fn solve(sc: &mut Scanner) -> io::Result<()> {
    let mut counts = CountTable::<usize>::new();
    let mut out = io::BufWriter::new(io::stdout().lock());
    for _ in 0..sc.usize() {
        counts.set(sc.usize(), sc.usize());
        writeln!(out, "{} {}", counts.total(), counts.distinct())?;
    }
    out.flush()
}

fn main() -> io::Result<()> {
    solve(&mut Scanner::new(io::read_to_string(io::stdin())?))
}
