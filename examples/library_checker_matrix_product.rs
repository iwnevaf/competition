use competition::Fp;
use std::io::{self, Write};

type Mint = Fp<998244353>;

/// `a` は n×m、`b` は m×k の行列。積 `a · b`（n×k）を返す。
fn solve(a: &[Vec<Mint>], b: &[Vec<Mint>], k: usize) -> Vec<Vec<Mint>> {
    a.iter()
        .map(|row| {
            let mut out = vec![Mint::ZERO; k];
            for (&x, b_row) in row.iter().zip(b) {
                for (o, &y) in out.iter_mut().zip(b_row) {
                    *o += x * y;
                }
            }
            out
        })
        .collect()
}

fn main() -> io::Result<()> {
    let input = io::read_to_string(io::stdin())?;
    let mut tokens = input
        .split_whitespace()
        .map(|token| token.parse::<u32>().unwrap());
    let mut next = || tokens.next().unwrap();
    let (n, m, k) = (next() as usize, next() as usize, next() as usize);
    let mut read_matrix = |rows: usize, columns: usize| -> Vec<Vec<Mint>> {
        (0..rows)
            .map(|_| (0..columns).map(|_| Mint::new(next())).collect())
            .collect()
    };
    let a = read_matrix(n, m);
    let b = read_matrix(m, k);
    let c = solve(&a, &b, k);

    let mut output = io::BufWriter::new(io::stdout().lock());
    for row in &c {
        for (column, value) in row.iter().enumerate() {
            if column != 0 {
                write!(output, " ")?;
            }
            write!(output, "{value}")?;
        }
        writeln!(output)?;
    }
    output.flush()
}
