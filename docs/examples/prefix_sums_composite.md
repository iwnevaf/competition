# 一次関数の区間合成

自作の例題（問題 ID `prefix_sums_composite`）

使うモジュール: [累積和](../modules/prefix-sums/README.md)、[モノイド](../modules/monoid/README.md)、[`Fp`](../modules/prime-field/README.md)

## 問題文

$N$ 個の一次関数 $f_i(x) = a_i x + b_i$ がある。 $Q$ 個の照会 $(l, r, x)$ について、 $x$ に $f_l, f_{l+1}, \dots, f_{r-1}$ をこの順に適用した値を、 $998244353$ で割った余りで求める。 $l = r$ なら $x$ をそのまま出力する。

### 入力

```text
N Q
a_0 b_0
⋮
a_{N-1} b_{N-1}
l_1 r_1 x_1
⋮
l_Q r_Q x_Q
```

### 出力

$Q$ 行に、値を 1 つずつ出力する。

### 制約

- $0 \le N \le 5 \times 10^5$
- $1 \le Q \le 5 \times 10^5$
- $1 \le a_i < 998244353$
- $0 \le b_i, x < 998244353$
- $0 \le l \le r \le N$
- 実行時間は 1 ケース 5 秒以内

## 考え方

一次関数 $ax + b$ を組 $(a, b)$ で表し、 $f \cdot g$ を「 $f$ を先に適用してから $g$ を適用する関数」と定める。 $g(f(x)) = g_a (f_a x + f_b) + g_b$ なので、 $f \cdot g = (g_a f_a, \; g_a f_b + g_b)$ となる。

- 単位元は恒等関数 $(1, 0)$ 。
- $a \ne 0$ なので逆関数があり、 $(a, b)^{-1} = (a^{-1}, \; -b a^{-1})$ となる。

したがって群になり、更新がないので `PrefixSums` で各区間の合成を求められる。演算は可換でないが、`PrefixSums` は可換性を必要としない。逆元の計算を除いて、各照会は $O(1)$ で処理できる。

更新がある場合は[一点代入・区間の一次関数合成](library_checker_point_set_range_composite.md)のようにセグメント木を使う。

## 実装例

### Rust

[`examples/prefix_sums_composite.rs`](../../examples/prefix_sums_composite.rs)

```rust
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
```

### Nim

[`nim/examples/prefix_sums_composite.nim`](../../nim/examples/prefix_sums_composite.nim)

```nim
import competition

type Mint = Fp[998244353]

type Affine = object

proc identity(m: Affine): (Mint, Mint) = (one(Mint), zero(Mint))
proc op(m: Affine; f, g: (Mint, Mint)): (Mint, Mint) = (g[0] * f[0], g[0] * f[1] + g[1])
proc inv(m: Affine; f: (Mint, Mint)): (Mint, Mint) =
  let a = f[0].inv
  (a, -f[1] * a)

proc solve(sc: Scanner) =
  let (n, q) = (sc.nextInt, sc.nextInt)
  let a = initPrefixSums(sc.readSeq(n, s => (s.read(Mint), s.read(Mint))), Affine())
  for _ in 0 ..< q:
    let (l, r, x) = (sc.nextInt, sc.nextInt, sc.read(Mint))
    let (p, q) = a.fold(l ..< r)
    stdout.writeLine p * x + q

solve(initScanner(stdin.readAll))
```

## サンプル

### `basic`

先頭・途中・末尾の区間と空の区間。

入力

[`tests/problems/prefix_sums_composite/basic.in`](../../tests/problems/prefix_sums_composite/basic.in)

```text
3 5
2 1
3 0
1 5
0 3 1
1 3 2
0 1 0
2 2 7
2 3 0
```

出力

[`tests/problems/prefix_sums_composite/basic.out`](../../tests/problems/prefix_sums_composite/basic.out)

```text
14
11
1
7
5
```

### `empty`

$N = 0$。

入力

[`tests/problems/prefix_sums_composite/empty.in`](../../tests/problems/prefix_sums_composite/empty.in)

```text
0 1
0 0 42
```

出力

[`tests/problems/prefix_sums_composite/empty.out`](../../tests/problems/prefix_sums_composite/empty.out)

```text
42
```

### `modulus`

法の直前の値と逆元。

入力

[`tests/problems/prefix_sums_composite/modulus.in`](../../tests/problems/prefix_sums_composite/modulus.in)

```text
2 4
998244352 998244352
998244352 998244352
0 2 5
0 1 5
1 1 0
1 2 0
```

出力

[`tests/problems/prefix_sums_composite/modulus.out`](../../tests/problems/prefix_sums_composite/modulus.out)

```text
5
998244347
0
998244352
```

### `order`

合成の順序。逆の順に適用すると、`0 2 3` の答えが 8 になる。

入力

[`tests/problems/prefix_sums_composite/order.in`](../../tests/problems/prefix_sums_composite/order.in)

```text
2 3
2 0
1 1
0 2 3
1 2 3
0 1 3
```

出力

[`tests/problems/prefix_sums_composite/order.out`](../../tests/problems/prefix_sums_composite/order.out)

```text
7
4
6
```
