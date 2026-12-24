# 一点の更新と区間和

自作の例題（問題 ID `fenwick_point_updates`）

使うモジュール: [`FenwickTree`](../modules/fenwick-tree/README.md)

## 問題文

長さ $N$ の整数列 $a_0, \dots, a_{N-1}$ に対し、次の $Q$ 個の操作を順に処理する。

- `0 p x`: $a_p$ に $x$ を加える。
- `1 p x`: $a_p$ を $x$ にする。
- `2 p`: $a_p$ を出力する。
- `3 l r`: $a_l + a_{l+1} + \dots + a_{r-1}$ を出力する。

### 入力

1 行目に $N$ と $Q$ 、2 行目に $a_0, \dots, a_{N-1}$ （ $N = 0$ なら空行）、続く $Q$ 行に操作が与えられる。

### 出力

`2` と `3` の操作ごとに、答えを 1 行に出力する。

### 制約

- $0 \le N \le 5 \times 10^5$
- $1 \le Q \le 5 \times 10^5$
- $\lvert a_i \rvert, \lvert x \rvert \le 10^9$
- $0 \le p < N$
- $0 \le l \le r \le N$
- 実行時間は 1 ケース 5 秒以内

## 考え方

整数の和には逆元があるので、Fenwick 木で加算・代入・区間和のすべてを $O(\log N)$ で処理できる。木は現在の値も持つので、一点の照会は `a[p]` で $O(1)$ になる。

値の絶対値は最大 $5 \times 10^{14}$ 程度で、和も `i64`・`int` に収まる。

## 実装例

### Rust

[`examples/fenwick_point_updates.rs`](../../examples/fenwick_point_updates.rs)

```rust
use competition::{AddAtExt, Additive, FenwickTree};
use std::io::{self, Write};

fn solve(input: &str) -> io::Result<()> {
    let mut tokens = input
        .split_ascii_whitespace()
        .map(|t| t.parse::<i64>().unwrap());
    let mut next = || tokens.next().unwrap();
    let (n, q) = (next() as usize, next() as usize);
    let mut a = FenwickTree::new((0..n).map(|_| next()), Additive::<i64>::new());
    let mut out = io::BufWriter::new(io::stdout().lock());
    for _ in 0..q {
        match next() {
            0 => {
                let p = next() as usize;
                a.add_at(p, next());
            }
            1 => {
                let p = next() as usize;
                a.set(p, next());
            }
            2 => writeln!(out, "{}", a[next() as usize])?,
            _ => {
                let l = next() as usize;
                writeln!(out, "{}", a.fold(l..next() as usize))?;
            }
        }
    }
    out.flush()
}

fn main() -> io::Result<()> {
    solve(&io::read_to_string(io::stdin())?)
}
```

### Nim

[`nim/examples/fenwick_point_updates.nim`](../../nim/examples/fenwick_point_updates.nim)

```nim
import competition

proc solve(sc: Scanner) =
  let (n, q) = (sc.nextInt, sc.nextInt)
  var a = sc.ints(n).fenwickTree(Additive[int]())
  for _ in 0 ..< q:
    case sc.nextInt
    of 0:
      let (p, x) = (sc.nextInt, sc.nextInt)
      a.addAt(p, x)
    of 1:
      let (p, x) = (sc.nextInt, sc.nextInt)
      a.set(p, x)
    of 2: stdout.writeLine a[sc.nextInt]
    else:
      let (l, r) = (sc.nextInt, sc.nextInt)
      stdout.writeLine a.fold(l ..< r)

solve(initScanner(stdin.readAll))
```

## サンプル

### `basic`

負の加算、更新した後の一点と区間。

入力

[`tests/problems/fenwick_point_updates/basic.in`](../../tests/problems/fenwick_point_updates/basic.in)

```text
3 6
1 2 3
3 0 3
0 1 -5
3 0 3
2 1
1 1 10
3 1 3
```

出力

[`tests/problems/fenwick_point_updates/basic.out`](../../tests/problems/fenwick_point_updates/basic.out)

```text
6
1
-3
13
```

### `empty`

$N = 0$。

入力

[`tests/problems/fenwick_point_updates/empty.in`](../../tests/problems/fenwick_point_updates/empty.in)

```text
0 1

3 0 0
```

出力

[`tests/problems/fenwick_point_updates/empty.out`](../../tests/problems/fenwick_point_updates/empty.out)

```text
0
```

### `negative`

同じ位置への繰り返しの更新と、絶対値の大きい負の値。

入力

[`tests/problems/fenwick_point_updates/negative.in`](../../tests/problems/fenwick_point_updates/negative.in)

```text
1 5
0
0 0 -1000000000
0 0 -1000000000
2 0
1 0 7
3 0 1
```

出力

[`tests/problems/fenwick_point_updates/negative.out`](../../tests/problems/fenwick_point_updates/negative.out)

```text
-2000000000
7
```

### `ranges`

2 のべきでない長さ、端の要素、空の区間。

入力

[`tests/problems/fenwick_point_updates/ranges.in`](../../tests/problems/fenwick_point_updates/ranges.in)

```text
5 6
1 1 1 1 1
0 0 2
0 4 3
3 0 5
3 4 5
3 2 2
3 0 0
```

出力

[`tests/problems/fenwick_point_updates/ranges.out`](../../tests/problems/fenwick_point_updates/ranges.out)

```text
10
4
0
0
```
