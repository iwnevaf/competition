use competition::{Monoid, Scanner, binary_pow};
use std::io::{self, Write};

const MODULUS: u64 = 998_244_353;

/// 一辺 `size` の正方行列を行優先で並べた値と、その積のモノイド。
struct MatMul {
    size: usize,
}

impl Monoid for MatMul {
    type Value = Vec<u64>;

    fn identity(&self) -> Vec<u64> {
        let size = self.size;
        let mut entries = vec![0; size * size];
        for index in 0..size {
            entries[index * size + index] = 1;
        }
        entries
    }

    fn op(&self, a: &Vec<u64>, b: &Vec<u64>) -> Vec<u64> {
        let size = self.size;
        let mut transposed = vec![0; size * size];
        for (row, values) in b.chunks_exact(size).enumerate() {
            for (column, &value) in values.iter().enumerate() {
                transposed[column * size + row] = value;
            }
        }

        let mut entries = Vec::with_capacity(size * size);
        for row in a.chunks_exact(size) {
            for column in transposed.chunks_exact(size) {
                let sum: u128 = row
                    .iter()
                    .zip(column)
                    .map(|(&left, &right)| u128::from(left * right))
                    .sum();
                entries.push((sum % u128::from(MODULUS)) as u64);
            }
        }
        entries
    }
}

fn solve(sc: &mut Scanner) -> io::Result<()> {
    let (size, exponent) = (sc.usize(), sc.u64());
    let entries = sc.u64s(size * size);
    let matrix = binary_pow(entries, exponent, MatMul { size });

    let mut output = io::BufWriter::new(io::stdout().lock());
    for row in matrix.chunks_exact(size) {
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
