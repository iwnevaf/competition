# 一点更新・区間の最小値

自作の例題（問題 ID `segment_tree_range_min`）

使うモジュール: [`SegmentTree`](../modules/segment-tree/README.md)、[代数構造](../modules/algebra/README.md)

## 問題文

長さ $N$ の整数列 $a_0, \dots, a_{N-1}$ がある。次の $Q$ 個のクエリを順に処理せよ。

- `0 p x`: $a_p$ を $\min(a_p, x)$ に置き換える。
- `1 p x`: $a_p$ を $x$ に置き換える。
- `2 l r`: $\min(a_l, a_{l+1}, \dots, a_{r-1})$ を出力する。
- `3 p`: $a_p$ を出力する。

### 入力

1 行目に $N$ と $Q$、2 行目に $a_0, \dots, a_{N-1}$ が空白区切りで与えられる。続く $Q$ 行に、クエリが 1 行に 1 つずつ与えられる。

### 出力

種類 2・3 のクエリごとに、答えを 1 行に出力する。

### 制約

- $1 \le N, Q \le 5 \times 10^5$
- $\lvert a_i \rvert \le 10^9$、 $\lvert x \rvert \le 10^9$
- $0 \le p < N$ 、 $0 \le l < r \le N$
- 実行時間は 1 ケース 5 秒以内

答えは一意なので、出力をそのまま比べる。

## 考え方

最小値を取る演算はモノイドで、単位元は型の最大値である。種類 0 は `chmin_at`、種類 1 は `set`、種類 2 は `fold`、種類 3 は `a[p]` に対応する。値が大きくなる代入もあるので、更新のたびに区間の値を作り直すセグメント木を使う。全体の計算量は $O(N + Q \log N)$。

## 実装例

### Rust

[`examples/segment_tree_range_min.rs`](../../examples/segment_tree_range_min.rs)

```rust
use competition::{ChminAtExt, Min, SegmentTree};
use std::io::{self, Write};

fn solve(input: &str) -> io::Result<()> {
    let mut tokens = input
        .split_ascii_whitespace()
        .map(|t| t.parse::<i64>().unwrap());
    let mut next = || tokens.next().unwrap();
    let (n, q) = (next() as usize, next() as usize);
    let mut a = SegmentTree::new((0..n).map(|_| next()), Min::<i64>::new());
    let mut out = io::BufWriter::new(io::stdout().lock());
    for _ in 0..q {
        match next() {
            0 => {
                let p = next() as usize;
                a.chmin_at(p, next());
            }
            1 => {
                let p = next() as usize;
                a.set(p, next());
            }
            2 => {
                let l = next() as usize;
                writeln!(out, "{}", a.fold(l..next() as usize))?;
            }
            _ => writeln!(out, "{}", a[next() as usize])?,
        }
    }
    out.flush()
}

fn main() -> io::Result<()> {
    solve(&io::read_to_string(io::stdin())?)
}
```

### Nim

[`nim/examples/segment_tree_range_min.nim`](../../nim/examples/segment_tree_range_min.nim)

```nim
import competition

proc solve(sc: Scanner) =
  let (n, q) = (sc.nextInt, sc.nextInt)
  var a = sc.ints(n).segmentTree(Min[int]())
  for _ in 0 ..< q:
    case sc.nextInt
    of 0:
      let (p, x) = (sc.nextInt, sc.nextInt)
      a.chminAt(p, x)
    of 1:
      let (p, x) = (sc.nextInt, sc.nextInt)
      a.set(p, x)
    of 2:
      let (l, r) = (sc.nextInt, sc.nextInt)
      stdout.writeLine a.fold(l ..< r)
    else: stdout.writeLine a[sc.nextInt]

solve(initScanner(stdin.readAll))
```

## サンプル

### `basic`

今の値より大きい値での更新は無視し、小さい値での更新は反映する。

入力

[`tests/problems/segment_tree_range_min/basic.in`](../../tests/problems/segment_tree_range_min/basic.in)

```text
5 6
5 3 8 6 2
2 0 5
0 2 9
2 0 4
0 2 1
2 0 4
3 2
```

出力

[`tests/problems/segment_tree_range_min/basic.out`](../../tests/problems/segment_tree_range_min/basic.out)

```text
2
3
1
1
```

### `single`

$N = 1$。負の値と、代入で値を大きくする場合を含む。

入力

[`tests/problems/segment_tree_range_min/single.in`](../../tests/problems/segment_tree_range_min/single.in)

```text
1 4
0
0 0 -1000000000
3 0
1 0 1000000000
2 0 1
```

出力

[`tests/problems/segment_tree_range_min/single.out`](../../tests/problems/segment_tree_range_min/single.out)

```text
-1000000000
1000000000
```

### `non_power`

長さが 2 のべきでなく、同じ最小値が複数ある。

入力

[`tests/problems/segment_tree_range_min/non_power.in`](../../tests/problems/segment_tree_range_min/non_power.in)

```text
3 3
4 4 4
1 0 9
2 0 3
2 0 1
```

出力

[`tests/problems/segment_tree_range_min/non_power.out`](../../tests/problems/segment_tree_range_min/non_power.out)

```text
4
9
```
