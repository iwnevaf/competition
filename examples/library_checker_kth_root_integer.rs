use competition::{BinarySearchRangeExt, Scanner};
use std::io::{self, Write};

fn kth_root(a: u64, k: u32) -> u64 {
    let limit = u128::from(a);
    let root = (0..limit + 1)
        .last_true(|base: u128| base.checked_pow(k).is_some_and(|power| power <= limit))
        .unwrap();
    u64::try_from(root).unwrap()
}

fn solve(sc: &mut Scanner) -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for _ in 0..sc.usize() {
        writeln!(out, "{}", kth_root(sc.u64(), sc.u32()))?;
    }
    out.flush()
}

fn main() -> io::Result<()> {
    solve(&mut Scanner::new(io::read_to_string(io::stdin())?))
}
