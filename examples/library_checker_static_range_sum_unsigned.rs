use competition::{PrefixSums, Scanner};
use std::io::{self, Write};

fn solve(sc: &mut Scanner) -> io::Result<()> {
    let (n, q) = (sc.usize(), sc.usize());
    let a = PrefixSums::from_unsigned(sc.u64s(n));
    let mut out = io::BufWriter::new(io::stdout().lock());
    for _ in 0..q {
        writeln!(out, "{}", a.fold(sc.usize()..sc.usize()))?;
    }
    out.flush()
}

fn main() -> io::Result<()> {
    solve(&mut Scanner::new(io::read_to_string(io::stdin())?))
}
