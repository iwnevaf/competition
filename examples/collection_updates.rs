use competition::{AddAtExt, ChminAtExt, LookupExt, Scanner, SetExt};
use std::io::{self, Write};

fn apply<C>(a: &mut C, k: usize, x: i64, delta: i64, cap: i64) -> i64
where
    C: SetExt<Key = usize, Value = i64> + AddAtExt + ChminAtExt + LookupExt + ?Sized,
{
    a.set(k, x);
    a.add_at(k, delta);
    a.chmin_at(k, cap);
    *a.lookup(&k).unwrap()
}

fn solve(sc: &mut Scanner) -> io::Result<()> {
    let (n, q) = (sc.usize(), sc.usize());
    let mut a = vec![0_i64; n];
    let mut out = io::BufWriter::new(io::stdout().lock());
    for _ in 0..q {
        let (k, x, delta, cap) = (sc.usize(), sc.i64(), sc.i64(), sc.i64());
        writeln!(out, "{}", apply(&mut a, k, x, delta, cap))?;
    }
    out.flush()
}

fn main() -> io::Result<()> {
    solve(&mut Scanner::new(io::read_to_string(io::stdin())?))
}
