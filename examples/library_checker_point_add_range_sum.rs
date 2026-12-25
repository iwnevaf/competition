use competition::{AddAtExt, Additive, Scanner, SegmentTreeExt};
use std::io::{self, Write};

fn solve(sc: &mut Scanner) -> io::Result<()> {
    let (n, q) = (sc.usize(), sc.usize());
    let mut a = (0..n)
        .map(|_| sc.i64())
        .segment_tree(Additive::<i64>::new());
    let mut out = io::BufWriter::new(io::stdout().lock());
    for _ in 0..q {
        if sc.usize() == 0 {
            a.add_at(sc.usize(), sc.i64());
        } else {
            writeln!(out, "{}", a.fold(sc.usize()..sc.usize()))?;
        }
    }
    out.flush()
}

fn main() -> io::Result<()> {
    solve(&mut Scanner::new(io::read_to_string(io::stdin())?))
}
