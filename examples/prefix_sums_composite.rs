use competition::{Fp, Group, Monoid, PrefixSums, Scanner};
use std::io::{self, Write};

type Mint = Fp<998_244_353>;

struct Affine;

impl Monoid for Affine {
    type Value = (Mint, Mint);

    fn identity(&self) -> Self::Value {
        (Mint::ONE, Mint::ZERO)
    }

    fn op(&self, f: &Self::Value, g: &Self::Value) -> Self::Value {
        (g.0 * f.0, g.0 * f.1 + g.1)
    }
}

impl Group for Affine {
    fn inv(&self, f: &Self::Value) -> Self::Value {
        let a = f.0.inv();
        (a, -f.1 * a)
    }
}

fn solve(sc: &mut Scanner) -> io::Result<()> {
    let (n, q) = (sc.usize(), sc.usize());
    let functions = sc.vec(n, |sc| (sc.read(), sc.read()));
    let a = PrefixSums::new(functions, Affine);
    let mut out = io::BufWriter::new(io::stdout().lock());
    for _ in 0..q {
        let (l, r, x) = (sc.usize(), sc.usize(), sc.read::<Mint>());
        let (p, q) = a.fold(l..r);
        writeln!(out, "{}", p * x + q)?;
    }
    out.flush()
}

fn main() -> io::Result<()> {
    solve(&mut Scanner::new(io::read_to_string(io::stdin())?))
}
