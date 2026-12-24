# 一点代入・区間の一次関数合成

[Library Checker: Point Set Range Composite](https://judge.yosupo.jp/problem/point_set_range_composite)（問題 ID `point_set_range_composite`）

使うモジュール: [`SegmentTree`](../modules/segment-tree/README.md)、[`Monoid`](../modules/monoid/README.md)、[`Fp`](../modules/prime-field/README.md)

## 問題の要約

$N$ 個の一次関数 $f_i(x) = a_i x + b_i$ に対し、次の $Q$ 個のクエリを順に処理する。

- `0 p c d`: $f_p$ を $f_p(x) = c x + d$ に置き換える。
- `1 l r x`: $f_{r-1}(f_{r-2}(\cdots f_l(x) \cdots))$ を $998244353$ で割った余りを出力する。

制約は $N, Q \le 5 \times 10^5$ である。正確な入出力の形式、制約、サンプルは、上のリンク先を参照する。

## 考え方

$f(x) = ax + b$ を組 $(a, b)$ で表す。 $f$ を先に、 $g(x) = cx + d$ を後に適用すると

$$
g(f(x)) = c(ax + b) + d = (ac)x + (bc + d)
$$

なので、演算を $(a, b) \cdot (c, d) = (ac,\ bc + d)$ と定める。写像の合成なので結合則を満たし、単位元は恒等写像 $(1, 0)$ である。この演算は可換でないが、`SegmentTree` は左から順に演算するので、そのまま使える。全体の計算量は $O(N + Q \log N)$。

## 実装例

### Rust

[`examples/library_checker_point_set_range_composite.rs`](../../examples/library_checker_point_set_range_composite.rs)

```rust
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
```

### Nim

[`nim/examples/library_checker_point_set_range_composite.nim`](../../nim/examples/library_checker_point_set_range_composite.nim)

```nim
import competition

type Mint = Fp[998244353]

type Compose = object

proc identity(m: Compose): (Mint, Mint) = (one(Mint), zero(Mint))
proc op(m: Compose; f, g: (Mint, Mint)): (Mint, Mint) = (f[0] * g[0], g[0] * f[1] + g[1])

proc solve(sc: Scanner) =
  let (n, q) = (sc.nextInt, sc.nextInt)
  var a = sc.readSeq(n, s => (s.read(Mint), s.read(Mint))).segmentTree(Compose())
  for _ in 0 ..< q:
    let (kind, x, y, z) = (sc.nextInt, sc.nextInt, sc.nextInt, sc.nextInt)
    if kind == 0: a.set(x, (Mint.init(y), Mint.init(z)))
    else:
      let (s, t) = a.fold(x ..< y)
      stdout.writeLine s * z + t

solve(initScanner(stdin.readAll))
```
