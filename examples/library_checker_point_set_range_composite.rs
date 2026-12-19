use competition::{Fp, Monoid, SegmentTree};
use std::io::{self, Write};

type Mint = Fp<998_244_353>;

struct Compose;

impl Monoid for Compose {
    type Value = (Mint, Mint);

    fn identity(&self) -> Self::Value {
        (Mint::ONE, Mint::ZERO)
    }

    fn op(&self, f: &Self::Value, g: &Self::Value) -> Self::Value {
        (f.0 * g.0, g.0 * f.1 + g.1)
    }
}

fn solve(input: &str) -> io::Result<()> {
    let mut tokens = input
        .split_ascii_whitespace()
        .map(|t| t.parse::<u32>().unwrap());
    let mut next = || tokens.next().unwrap();
    let (n, q) = (next(), next());
    let functions = (0..n).map(|_| (Mint::from(next()), Mint::from(next())));
    let mut a = SegmentTree::new(functions, Compose);
    let mut out = io::BufWriter::new(io::stdout().lock());
    for _ in 0..q {
        let kind = next();
        let (x, y, z) = (next() as usize, next(), next());
        if kind == 0 {
            a.set(x, (Mint::from(y), Mint::from(z)));
        } else {
            let (s, t) = a.fold(x..y as usize);
            writeln!(out, "{}", s * Mint::from(z) + t)?;
        }
    }
    out.flush()
}

fn main() -> io::Result<()> {
    solve(&io::read_to_string(io::stdin())?)
}
