use competition::{PrefixSums, Scanner};
use std::io::{self, Write};

fn solve(sc: &mut Scanner) -> io::Result<()> {
    let (_n, q) = (sc.usize(), sc.usize());
    let s = sc.bytes();
    let counts = PrefixSums::from_unsigned(s.into_iter().map(|b| usize::from(b == b'a')));
    let mut out = io::BufWriter::new(io::stdout().lock());
    for _ in 0..q {
        writeln!(out, "{}", counts.fold(sc.usize()..sc.usize()))?;
    }
    out.flush()
}

fn main() -> io::Result<()> {
    solve(&mut Scanner::new(io::read_to_string(io::stdin())?))
}
