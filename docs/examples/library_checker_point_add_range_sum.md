# 一点加算・区間和

[Library Checker: Point Add Range Sum](https://judge.yosupo.jp/problem/point_add_range_sum)（問題 ID `point_add_range_sum`）

使うモジュール: [`SegmentTree`](../modules/segment-tree/README.md)、[`FenwickTree`](../modules/fenwick-tree/README.md)、[代数構造](../modules/algebra/README.md)

## 問題の要約

長さ $N$ の整数列 $a_0, \dots, a_{N-1}$ に対し、次の $Q$ 個のクエリを順に処理する。

- `0 p x`: $a_p$ に $x$ を加える。
- `1 l r`: $a_l + a_{l+1} + \dots + a_{r-1}$ を出力する。

制約は $N, Q \le 5 \times 10^5$ である。正確な入出力の形式、制約、サンプルは、上のリンク先を参照する。

## 考え方

加算はモノイドなので、一点の更新と区間の集約がどちらも $O(\log N)$ のデータ構造に載せる。加算は可換で逆元もあるので、`SegmentTree` と `FenwickTree` のどちらも使える。全体の計算量は $O(N + Q \log N)$。

## 解法 1: セグメント木

### Rust

[`examples/library_checker_point_add_range_sum.rs`](../../examples/library_checker_point_add_range_sum.rs)

```rust
use competition::{AddAtExt, Additive, SegmentTreeExt};
use std::io::{self, Write};

fn solve(input: &str) -> io::Result<()> {
    let mut tokens = input
        .split_ascii_whitespace()
        .map(|t| t.parse::<i64>().unwrap());
    let n = tokens.next().unwrap() as usize;
    let q = tokens.next().unwrap() as usize;
    let mut a = tokens.by_ref().take(n).segment_tree(Additive::<i64>::new());
    let mut out = io::BufWriter::new(io::stdout().lock());
    for _ in 0..q {
        let kind = tokens.next().unwrap();
        let x = tokens.next().unwrap() as usize;
        let y = tokens.next().unwrap();
        if kind == 0 {
            a.add_at(x, y);
        } else {
            writeln!(out, "{}", a.fold(x..y as usize))?;
        }
    }
    out.flush()
}

fn main() -> io::Result<()> {
    solve(&io::read_to_string(io::stdin())?)
}
```

### Nim

[`nim/examples/library_checker_point_add_range_sum.nim`](../../nim/examples/library_checker_point_add_range_sum.nim)

```nim
import competition

proc solve(sc: Scanner) =
  let (n, q) = (sc.nextInt, sc.nextInt)
  var a = sc.ints(n).segmentTree(Additive[int]())
  for _ in 0 ..< q:
    let (kind, x, y) = (sc.nextInt, sc.nextInt, sc.nextInt)
    if kind == 0: a.addAt(x, y)
    else: stdout.writeLine a.fold(x ..< y)

solve(initScanner(stdin.readAll))
```

## 解法 2: Fenwick 木

解法 1 とは、構築で呼ぶ名前だけが異なる。

### Rust

[`examples/library_checker_point_add_range_sum_fenwick.rs`](../../examples/library_checker_point_add_range_sum_fenwick.rs)

```rust
use competition::{AddAtExt, Additive, FenwickTreeExt};
use std::io::{self, Write};

fn solve(input: &str) -> io::Result<()> {
    let mut tokens = input
        .split_ascii_whitespace()
        .map(|t| t.parse::<i64>().unwrap());
    let n = tokens.next().unwrap() as usize;
    let q = tokens.next().unwrap() as usize;
    let mut a = tokens.by_ref().take(n).fenwick_tree(Additive::<i64>::new());
    let mut out = io::BufWriter::new(io::stdout().lock());
    for _ in 0..q {
        let kind = tokens.next().unwrap();
        let x = tokens.next().unwrap() as usize;
        let y = tokens.next().unwrap();
        if kind == 0 {
            a.add_at(x, y);
        } else {
            writeln!(out, "{}", a.fold(x..y as usize))?;
        }
    }
    out.flush()
}

fn main() -> io::Result<()> {
    solve(&io::read_to_string(io::stdin())?)
}
```

### Nim

[`nim/examples/library_checker_point_add_range_sum_fenwick.nim`](../../nim/examples/library_checker_point_add_range_sum_fenwick.nim)

```nim
import competition

proc solve(sc: Scanner) =
  let (n, q) = (sc.nextInt, sc.nextInt)
  var a = sc.ints(n).fenwickTree(Additive[int]())
  for _ in 0 ..< q:
    let (kind, x, y) = (sc.nextInt, sc.nextInt, sc.nextInt)
    if kind == 0: a.addAt(x, y)
    else: stdout.writeLine a.fold(x ..< y)

solve(initScanner(stdin.readAll))
```
