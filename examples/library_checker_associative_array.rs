use competition::{LookupExt, Scanner, SetExt};
use std::io::{self, Write};

type Table = std::collections::HashMap<u64, u64>;

fn solve(sc: &mut Scanner) -> io::Result<()> {
    let mut a = Table::new();
    let mut out = io::BufWriter::new(io::stdout().lock());
    for _ in 0..sc.usize() {
        let (kind, key) = (sc.usize(), sc.u64());
        if kind == 0 {
            a.set(key, sc.u64());
        } else {
            writeln!(out, "{}", a.lookup(&key).copied().unwrap_or(0))?;
        }
    }
    out.flush()
}

fn main() -> io::Result<()> {
    solve(&mut Scanner::new(io::read_to_string(io::stdin())?))
}
