# 代入・加算・上限の適用

自作の例題（問題 ID `collection_updates`）

使うモジュール: [コレクションの共通操作](../modules/collection/README.md)

## 問題文

長さ $N$ の、すべて $0$ の列 $A$ がある。次の $Q$ 個の操作を順に行い、そのたびに、操作した位置の値を求める。

- 位置 $k$ に $x$ を代入し、 $d$ を足し、結果が $c$ より大きければ $c$ にする。

**入力**

```text
N Q
k_1 x_1 d_1 c_1
⋮
k_Q x_Q d_Q c_Q
```

**出力**

$Q$ 行に、操作の後の $A_k$ を 1 つずつ出力する。

**制約**

- $1 \le N, Q \le 2 \times 10^5$
- $0 \le k < N$
- $-10^9 \le x, d, c \le 10^9$

## 考え方

代入・加算・上限の適用を、それぞれ `set`・`add_at`・`chmin_at` で書く。1 回の操作の結果は $\min(x + d, c)$ になる。

`apply` は、使う操作だけを条件にした関数なので、`Vec`・`seq` のほか、キーが疎なときの `BTreeMap` などにもそのまま使える。最初に必ず代入するので、初めの登録状態の違いは結果に影響しない。

## 実装例

### Rust

[`examples/collection_updates.rs`](../../examples/collection_updates.rs)

```rust
use competition::{AddAtExt, ChminAtExt, LookupExt, SetExt};
use std::io::{self, Write};

fn apply<C>(a: &mut C, k: usize, x: i64, delta: i64, cap: i64) -> i64
where
    C: SetExt<Key = usize, Value = i64> + AddAtExt + ChminAtExt + LookupExt + ?Sized,
{
    a.set(k, x);
    a.add_at(k, delta);
    a.chmin_at(k, cap);
    *a.lookup(&k).unwrap()
}

fn solve(input: &str) -> io::Result<()> {
    let mut tokens = input.split_whitespace();
    let n: usize = tokens.next().unwrap().parse().unwrap();
    let q: usize = tokens.next().unwrap().parse().unwrap();
    let mut a = vec![0_i64; n];
    let mut out = io::BufWriter::new(io::stdout().lock());
    for _ in 0..q {
        let k = tokens.next().unwrap().parse().unwrap();
        let x = tokens.next().unwrap().parse().unwrap();
        let delta = tokens.next().unwrap().parse().unwrap();
        let cap = tokens.next().unwrap().parse().unwrap();
        writeln!(out, "{}", apply(&mut a, k, x, delta, cap))?;
    }
    out.flush()
}

fn main() -> io::Result<()> {
    solve(&io::read_to_string(io::stdin())?)
}
```

### Nim

[`nim/examples/collection_updates.nim`](../../nim/examples/collection_updates.nim)

```nim
import competition

proc apply(a: var auto; k, x, delta, cap: int): int =
  a.set(k, x)
  a.addAt(k, delta)
  a.chminAt(k, cap)
  a.lookup(k).get

proc solve(sc: Scanner) =
  let (n, q) = (sc.nextInt, sc.nextInt)
  var a = newSeq[int](n)
  for _ in 0 ..< q:
    let (k, x, delta, cap) = (sc.nextInt, sc.nextInt, sc.nextInt, sc.nextInt)
    stdout.writeLine a.apply(k, x, delta, cap)

solve(initScanner(stdin.readAll))
```

## サンプル

### `cap`

上限の超過、負の数の加算、上限と等しい値、同じ位置への再代入。

入力

[`tests/problems/collection_updates/cap.in`](../../tests/problems/collection_updates/cap.in)

```text
2 3
0 3 4 5
1 2 -4 0
0 -1 3 2
```

出力

[`tests/problems/collection_updates/cap.out`](../../tests/problems/collection_updates/cap.out)

```text
5
-2
2
```

### `negative`

負の上限と、和の最小値。

入力

[`tests/problems/collection_updates/negative.in`](../../tests/problems/collection_updates/negative.in)

```text
1 2
0 0 0 -1
0 -1000000000 -1000000000 0
```

出力

[`tests/problems/collection_updates/negative.out`](../../tests/problems/collection_updates/negative.out)

```text
-1
-2000000000
```
