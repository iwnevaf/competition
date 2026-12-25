# 行列の積

[Library Checker: Matrix Product](https://judge.yosupo.jp/problem/matrix_product)（問題 ID `matrix_product`）

使うモジュール: [`Fp`](../modules/prime-field/README.md)、[Scanner](../modules/scanner/README.md)

## 問題の要約

$N \times M$ 行列 $A$ と $M \times K$ 行列 $B$ の積を、 $998244353$ で割った余りで求める。

制約は $1 \le N, M, K \le 1024$ である。

正確な制約、入出力の形式、サンプルは、上のリンク先を参照する。

## 考え方

積の $(i, k)$ 成分は $\sum_j A_{ij} B_{jk}$ である。 $i, j, k$ の順にループを回し、 $B$ の行を続けて読むようにすると、メモリの参照が連続して速い。計算量は $O(NMK)$ 。

成分を `Fp` にすると、余りをとる処理を書かずに済む。

## 実装例

### Rust

[`examples/library_checker_matrix_product.rs`](../../examples/library_checker_matrix_product.rs)

```rust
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
```

### Nim

[`nim/examples/library_checker_matrix_product.nim`](../../nim/examples/library_checker_matrix_product.nim)

```nim
import competition

type Mint = Fp[998244353]

proc solve(sc: Scanner) =
  let (n, m, k) = (sc.nextInt, sc.nextInt, sc.nextInt)
  let a = sc.readSeq(n, s => s.readSeq(m, t => Mint.init(t.nextInt)))
  let b = sc.readSeq(m, s => s.readSeq(k, t => Mint.init(t.nextInt)))
  for row in a:
    var c = newSeq[Mint](k)
    for j, x in row:
      for l in 0 ..< k: c[l] += x * b[j][l]
    for l, x in c:
      if l > 0: stdout.write ' '
      stdout.write x
    stdout.write '\n'

solve(initScanner(stdin.readAll))
```
