use competition::{Fp, Group, Monoid, PrefixSums};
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

fn solve(input: &str) -> io::Result<()> {
    let mut tokens = input.split_whitespace();
    let n: usize = tokens.next().unwrap().parse().unwrap();
    let q: usize = tokens.next().unwrap().parse().unwrap();
    let functions = (0..n).map(|_| {
        let a = tokens.next().unwrap().parse::<u32>().unwrap();
        let b = tokens.next().unwrap().parse::<u32>().unwrap();
        (Mint::from(a), Mint::from(b))
    });
    let a = PrefixSums::new(functions, Affine);
    let mut out = io::BufWriter::new(io::stdout().lock());
    for _ in 0..q {
        let l: usize = tokens.next().unwrap().parse().unwrap();
        let r: usize = tokens.next().unwrap().parse().unwrap();
        let x = Mint::from(tokens.next().unwrap().parse::<u32>().unwrap());
        let (p, q) = a.fold(l..r);
        writeln!(out, "{}", p * x + q)?;
    }
    out.flush()
}

fn main() -> io::Result<()> {
    solve(&io::read_to_string(io::stdin())?)
}
