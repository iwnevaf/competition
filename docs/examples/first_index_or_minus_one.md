# 条件を満たす最初の位置

自作の例題（問題 ID `first_index_or_minus_one`）

使うモジュール: [出力の定型](../modules/output-templates/README.md)、[遅延イテレータ（Nim）](../modules/lazy-iterator/README.md)

## 問題文

$N$ 個の整数 $a_0, \dots, a_{N-1}$ と整数 $x$ が与えられる。 $a_i \ge x$ となる最小の $i$ を求めよ。

### 入力

```text
N x
a_0 … a_{N-1}
```

### 出力

答えを出力する。条件を満たす $i$ がなければ `-1` を出力する。

### 制約

- $1 \le N \le 2 \times 10^5$
- $-10^9 \le x, a_i \le 10^9$

## 考え方

先頭から `position` で探すと、答えは `Option` で得られる。`to_signed_or_minus_one`・`orMinusOne` で、見つからない場合を $-1$ にする。時間は $O(N)$ 。

## 実装例

### Rust

[`examples/first_index_or_minus_one.rs`](../../examples/first_index_or_minus_one.rs)

```rust
use competition::{DisplayLine, IndexOrMinusOne};

/// `x` 以上になる最初の添字（0 始まり）を出力する。なければ -1。
fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    let mut tokens = input.split_whitespace();
    let n: usize = tokens.next().unwrap().parse().unwrap();
    let x: i64 = tokens.next().unwrap().parse().unwrap();
    let a: Vec<i64> = tokens.take(n).map(|t| t.parse().unwrap()).collect();
    a.iter()
        .position(|&v| v >= x)
        .to_signed_or_minus_one()
        .println();
}
```

### Nim

[`nim/examples/first_index_or_minus_one.nim`](../../nim/examples/first_index_or_minus_one.nim)

```nim
import competition

proc solve(sc: Scanner) =
  let (n, x) = (sc.nextInt, sc.nextInt)
  echo sc.ints(n).iter.position(v => v >= x).orMinusOne

solve(initScanner(stdin.readAll))
```

## サンプル

### `first`

先頭。

入力

[`tests/problems/first_index_or_minus_one/first.in`](../../tests/problems/first_index_or_minus_one/first.in)

```text
3 0
1 3 5
```

出力

[`tests/problems/first_index_or_minus_one/first.out`](../../tests/problems/first_index_or_minus_one/first.out)

```text
0
```

### `found`

見つかる。

入力

[`tests/problems/first_index_or_minus_one/found.in`](../../tests/problems/first_index_or_minus_one/found.in)

```text
4 5
1 3 5 7
```

出力

[`tests/problems/first_index_or_minus_one/found.out`](../../tests/problems/first_index_or_minus_one/found.out)

```text
2
```

### `last`

末尾。

入力

[`tests/problems/first_index_or_minus_one/last.in`](../../tests/problems/first_index_or_minus_one/last.in)

```text
3 5
1 3 5
```

出力

[`tests/problems/first_index_or_minus_one/last.out`](../../tests/problems/first_index_or_minus_one/last.out)

```text
2
```

### `none`

見つからない。

入力

[`tests/problems/first_index_or_minus_one/none.in`](../../tests/problems/first_index_or_minus_one/none.in)

```text
3 10
1 3 5
```

出力

[`tests/problems/first_index_or_minus_one/none.out`](../../tests/problems/first_index_or_minus_one/none.out)

```text
-1
```

### `single`

要素 1 個。

入力

[`tests/problems/first_index_or_minus_one/single.in`](../../tests/problems/first_index_or_minus_one/single.in)

```text
1 1
1
```

出力

[`tests/problems/first_index_or_minus_one/single.out`](../../tests/problems/first_index_or_minus_one/single.out)

```text
0
```
