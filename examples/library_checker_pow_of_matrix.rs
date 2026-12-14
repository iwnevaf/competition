use competition::binary_pow;
use std::io::{self, Write};
use std::ops;

const MODULUS: u64 = 998_244_353;

#[derive(Clone)]
struct Matrix {
    size: usize,
    entries: Vec<u64>,
}

impl Matrix {
    fn identity(size: usize) -> Self {
        let mut entries = vec![0; size * size];
        for index in 0..size {
            entries[index * size + index] = 1;
        }
        Self { size, entries }
    }
}

impl ops::Mul for Matrix {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        let size = self.size;
        let mut transposed = vec![0; size * size];
        for (row, values) in rhs.entries.chunks_exact(size).enumerate() {
            for (column, &value) in values.iter().enumerate() {
                transposed[column * size + row] = value;
            }
        }

        let mut entries = Vec::with_capacity(size * size);
        for row in self.entries.chunks_exact(size) {
            for column in transposed.chunks_exact(size) {
                let sum: u128 = row
                    .iter()
                    .zip(column)
                    .map(|(&left, &right)| u128::from(left * right))
                    .sum();
                entries.push((sum % u128::from(MODULUS)) as u64);
            }
        }
        Self { size, entries }
    }
}

fn solve(matrix: Matrix, exponent: u64) -> Matrix {
    let identity = Matrix::identity(matrix.size);
    binary_pow(matrix, exponent, identity)
}

fn main() -> io::Result<()> {
    let input = io::read_to_string(io::stdin())?;
    let mut tokens = input.split_whitespace();
    let size: usize = tokens.next().unwrap().parse().unwrap();
    let exponent = tokens.next().unwrap().parse().unwrap();
    let entries = tokens.map(|token| token.parse().unwrap()).collect();
    let matrix = solve(Matrix { size, entries }, exponent);

    let mut output = io::BufWriter::new(io::stdout().lock());
    for row in matrix.entries.chunks_exact(size) {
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
