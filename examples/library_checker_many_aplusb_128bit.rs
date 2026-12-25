use competition::Scanner;
use std::io::{self, Write};

fn solve(sc: &mut Scanner) -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for _ in 0..sc.usize() {
        writeln!(out, "{}", sc.i128() + sc.i128())?;
    }
    out.flush()
}

fn main() -> io::Result<()> {
    solve(&mut Scanner::new(io::read_to_string(io::stdin())?))
}
