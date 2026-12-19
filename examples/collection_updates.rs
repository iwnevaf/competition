use competition::{AddAtExt, ChminAtExt, LookupExt, SetExt};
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

fn solve(input: &str) -> io::Result<()> {
    let mut tokens = input.split_whitespace();
    let n: usize = tokens.next().unwrap().parse().unwrap();
    let q: usize = tokens.next().unwrap().parse().unwrap();
    let mut a = vec![0_i64; n];
    let mut out = io::BufWriter::new(io::stdout().lock());
    for _ in 0..q {
        let k = tokens.next().unwrap().parse().unwrap();
        let x = tokens.next().unwrap().parse().unwrap();
        let delta = tokens.next().unwrap().parse().unwrap();
        let cap = tokens.next().unwrap().parse().unwrap();
        writeln!(out, "{}", apply(&mut a, k, x, delta, cap))?;
    }
    out.flush()
}

fn main() -> io::Result<()> {
    solve(&io::read_to_string(io::stdin())?)
}
