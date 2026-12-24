# 行列のべき乗

[Library Checker: Pow of Matrix](https://judge.yosupo.jp/problem/pow_of_matrix)（問題 ID `pow_of_matrix`）

使うモジュール: [モノイド](../modules/monoid/README.md)、[繰り返し二乗法](../modules/binary-power/README.md)、[`Fp`](../modules/prime-field/README.md)

## 問題の要約

一辺 $N$ の正方行列 $A$ と整数 $K$ が与えられる。 $A^K$ の各要素を $998244353$ で割った余りを求める。

制約は $1 \le N \le 200$ 、 $0 \le K \le 10^{18}$ である。

正確な制約、入出力の形式、サンプルは、上のリンク先を参照する。

## 考え方

行列の積は結合則を満たし、単位行列が単位元になるので、モノイドとして定義して `binary_pow` に渡す。行列の一辺は入力で決まるため、モノイドの型 `MatMul` のフィールドに持たせる。 $K = 0$ なら単位行列になる。

行列の積は $O(N^3)$ で、 $K$ 乗には $O(\log K)$ 回の積を使う。全体は $O(N^3 \log K)$ である。積では、右の行列を転置して連続した領域を読み、余りを取る回数を要素ごとに 1 回に減らす。Rust 版は和を `u128` で持ち、128 ビット整数のない Nim 版は、64 ビットの積を上位と下位の 32 ビットに分けて足す。

## 実装例

### Rust

[`examples/library_checker_pow_of_matrix.rs`](../../examples/library_checker_pow_of_matrix.rs)

```rust
use competition::{Monoid, binary_pow};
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

fn solve(matrix: Vec<u64>, exponent: u64, size: usize) -> Vec<u64> {
    binary_pow(matrix, exponent, MatMul { size })
}

fn main() -> io::Result<()> {
    let input = io::read_to_string(io::stdin())?;
    let mut tokens = input.split_whitespace();
    let size: usize = tokens.next().unwrap().parse().unwrap();
    let exponent = tokens.next().unwrap().parse().unwrap();
    let entries = tokens.map(|token| token.parse().unwrap()).collect();
    let matrix = solve(entries, exponent, size);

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
```

### Nim

[`nim/examples/library_checker_pow_of_matrix.nim`](../../nim/examples/library_checker_pow_of_matrix.nim)

```nim
import competition
import std/strutils

const matrixModulus = 998244353'u64

type MatMul = object
  size: int

proc identity(m: MatMul): seq[uint64] =
  result = newSeq[uint64](m.size * m.size)
  for i in 0 ..< m.size: result[i * m.size + i] = 1

proc dot(row, column: auto): uint64 =
  var low, high = 0'u64
  for (x, y) in row.zip(column):
    low += x * y and 0xffff_ffff'u64
    high += x * y shr 32
  ((high mod matrixModulus shl 32) + low) mod matrixModulus

proc op(m: MatMul; a, b: seq[uint64]): seq[uint64] =
  var transposed = newSeq[uint64](a.len)
  for i in 0 ..< m.size:
    for j in 0 ..< m.size: transposed[j * m.size + i] = b[i * m.size + j]
  result = newSeqOfCap[uint64](a.len)
  for row in a.chunks(m.size):
    for column in transposed.chunks(m.size): result.add dot(row, column)

proc solve(sc: Scanner) =
  let (n, e) = (sc.nextInt, sc.nextInt)
  let a = sc.readSeq(n * n, s => s.read(uint64))
  for row in binaryPow(a, e, MatMul(size: n)).chunks(n): stdout.writeLine row.collect.join(" ")

solve(initScanner(stdin.readAll))
```
