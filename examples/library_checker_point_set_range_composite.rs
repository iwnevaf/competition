use competition::{Fp, Monoid, Scanner, SegmentTree};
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

fn solve(sc: &mut Scanner) -> io::Result<()> {
    let (n, q) = (sc.usize(), sc.usize());
    let functions = sc.vec(n, |sc| (sc.read(), sc.read()));
    let mut a = SegmentTree::new(functions, Compose);
    let mut out = io::BufWriter::new(io::stdout().lock());
    for _ in 0..q {
        if sc.usize() == 0 {
            a.set(sc.usize(), (sc.read(), sc.read()));
        } else {
            let (s, t) = a.fold(sc.usize()..sc.usize());
            writeln!(out, "{}", s * sc.read::<Mint>() + t)?;
        }
    }
    out.flush()
}

fn main() -> io::Result<()> {
    solve(&mut Scanner::new(io::read_to_string(io::stdin())?))
}
