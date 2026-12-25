use competition::{AddAtExt, Additive, FenwickTree, Scanner};
use std::io::{self, Write};

fn solve(sc: &mut Scanner) -> io::Result<()> {
    let (n, q) = (sc.usize(), sc.usize());
    let mut a = FenwickTree::new(sc.i64s(n), Additive::<i64>::new());
    let mut out = io::BufWriter::new(io::stdout().lock());
    for _ in 0..q {
        match sc.usize() {
            0 => a.add_at(sc.usize(), sc.i64()),
            1 => a.set(sc.usize(), sc.i64()),
            2 => writeln!(out, "{}", a[sc.usize()])?,
            _ => {
                writeln!(out, "{}", a.fold(sc.usize()..sc.usize()))?;
            }
        }
    }
    out.flush()
}

fn main() -> io::Result<()> {
    solve(&mut Scanner::new(io::read_to_string(io::stdin())?))
}
