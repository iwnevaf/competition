use competition::{Fp, Scanner};
use std::io::{self, Write};

type Mint = Fp<998244353>;

/// `a` は n×m、`b` は m×k の行列。積 `a · b`（n×k）を返す。
fn multiply(a: &[Vec<Mint>], b: &[Vec<Mint>], k: usize) -> Vec<Vec<Mint>> {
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

fn solve(sc: &mut Scanner) -> io::Result<()> {
    let (n, m, k) = (sc.usize(), sc.usize(), sc.usize());
    let a = sc.vec(n, |sc| sc.vec(m, Scanner::read::<Mint>));
    let b = sc.vec(m, |sc| sc.vec(k, Scanner::read::<Mint>));
    let c = multiply(&a, &b, k);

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

fn main() -> io::Result<()> {
    solve(&mut Scanner::new(io::read_to_string(io::stdin())?))
}
