# 値の位置の照会

自作の例題（問題 ID `queries_or_minus_one`）

使うモジュール: [出力の定型](../modules/output-templates/README.md)、[遅延イテレータ（Nim）](../modules/lazy-iterator/README.md)

## 問題文

$N$ 個の整数 $a_0, \dots, a_{N-1}$ と、 $Q$ 個の質問 $x_1, \dots, x_Q$ が与えられる。各質問について、 $a_i = x_j$ となる最小の $i$ を求めよ。

### 制約

- $1 \le N, Q \le 1000$
- $-10^9 \le a_i, x_j \le 10^9$

### 入力

```text
N Q
a_0 … a_{N-1}
x_1 … x_Q
```

### 出力

質問の順に、答えを空白区切りで 1 行に出力する。条件を満たす $i$ がなければ `-1` とする。

## 考え方

質問ごとに先頭から探す。答えを空白でつなぐので、Rust では文字列にする `to_string_or_minus_one` を使う。Nim の `join` は整数の列も受け取るので、`orMinusOne` のままでよい。時間は $O(NQ)$ 。

## 実装例

### Rust

[`examples/queries_or_minus_one.rs`](../../examples/queries_or_minus_one.rs)

```rust
use competition::{DisplayLine, IndexOrMinusOne};

/// クエリごとに、値が最初に現れる添字（0 始まり）または -1 を 1 行に空白区切りで出力する。
fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    let mut tokens = input.split_whitespace();
    let n: usize = tokens.next().unwrap().parse().unwrap();
    let q: usize = tokens.next().unwrap().parse().unwrap();
    let a: Vec<i64> = tokens
        .by_ref()
        .take(n)
        .map(|t| t.parse().unwrap())
        .collect();
    let queries: Vec<i64> = tokens.take(q).map(|t| t.parse().unwrap()).collect();
    let line = queries
        .iter()
        .map(|&x| a.iter().position(|&v| v == x).to_string_or_minus_one())
        .collect::<Vec<_>>()
        .join(" ");
    line.println();
}
```

### Nim

[`nim/examples/queries_or_minus_one.nim`](../../nim/examples/queries_or_minus_one.nim)

```nim
import competition
import std/strutils

proc solve(sc: Scanner) =
  let (n, q) = (sc.nextInt, sc.nextInt)
  let a = sc.ints(n)
  echo sc.ints(q).iter.map(x => a.iter.position(v => v == x).orMinusOne).collect.join(" ")

solve(initScanner(stdin.readAll))
```

## サンプル

### `all_none`

すべて見つからない。

入力

[`tests/problems/queries_or_minus_one/all_none.in`](../../tests/problems/queries_or_minus_one/all_none.in)

```text
1 1
9
8
```

出力

[`tests/problems/queries_or_minus_one/all_none.out`](../../tests/problems/queries_or_minus_one/all_none.out)

```text
-1
```

### `duplicates`

重複は最初の添字。

入力

[`tests/problems/queries_or_minus_one/duplicates.in`](../../tests/problems/queries_or_minus_one/duplicates.in)

```text
2 2
4 4
4 4
```

出力

[`tests/problems/queries_or_minus_one/duplicates.out`](../../tests/problems/queries_or_minus_one/duplicates.out)

```text
0 0
```

### `mixed`

見つかる・見つからない混在。

入力

[`tests/problems/queries_or_minus_one/mixed.in`](../../tests/problems/queries_or_minus_one/mixed.in)

```text
4 3
1 3 5 7
5 2 1
```

出力

[`tests/problems/queries_or_minus_one/mixed.out`](../../tests/problems/queries_or_minus_one/mixed.out)

```text
2 -1 0
```

### `single_query`

クエリ 1 個。

入力

[`tests/problems/queries_or_minus_one/single_query.in`](../../tests/problems/queries_or_minus_one/single_query.in)

```text
3 1
1 2 3
3
```

出力

[`tests/problems/queries_or_minus_one/single_query.out`](../../tests/problems/queries_or_minus_one/single_query.out)

```text
2
```
