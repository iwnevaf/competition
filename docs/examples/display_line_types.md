# さまざまな値の出力

自作の例題（問題 ID `display_line_types`）

使うモジュール: [出力の定型](../modules/output-templates/README.md)

## 問題文

整数 $n$ が与えられる。次の 7 つの値を、この順に 1 行ずつ出力せよ。

1. 整数 $n$
2. $n / 4$ の値（小数。割り切れるときは小数点を付けない）
3. 文字列 `n=` に続けて $n$
4. 文字 `x`
5. 文字列 `日本語`
6. 空文字列
7. 点 $(n, -n)$ 。`(n, -n)` の形で、 $n$ と $-n$ を値に置き換える

### 制約

- $-10^6 \le n \le 10^6$

### 入力

```text
n
```

### 出力

7 行を出力する。6 行目は空行になる。

## 考え方

`x.println()` が、`Display` を実装したどの型でも `println!("{x}")` と同じ行を出力することを確かめる例である。独自の型 `Point` も、`Display` を実装すれば使える。

## 実装例

### Rust

[`examples/display_line_types.rs`](../../examples/display_line_types.rs)

```rust
use competition::DisplayLine;
use std::fmt;

struct Point(i64, i64);

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.0, self.1)
    }
}

/// 整数 n を読み、さまざまな `Display` の値を `println` で出力する。
fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    let n: i64 = input.trim().parse().unwrap();
    n.println();
    (n as f64 / 4.0).println();
    format!("n={n}").println();
    'x'.println();
    "日本語".println();
    "".println();
    Point(n, -n).println();
}
```

### Nim

Nim 版はない。Nim では標準の `echo` で足りるので、`println` に当たる操作を用意していない。

## サンプル

### `negative`

負の値。

入力

[`tests/problems/display_line_types/negative.in`](../../tests/problems/display_line_types/negative.in)

```text
-3
```

出力

[`tests/problems/display_line_types/negative.out`](../../tests/problems/display_line_types/negative.out)

```text
-3
-0.75
n=-3
x
日本語

(-3, 3)
```

### `positive`

正の値。

入力

[`tests/problems/display_line_types/positive.in`](../../tests/problems/display_line_types/positive.in)

```text
7
```

出力

[`tests/problems/display_line_types/positive.out`](../../tests/problems/display_line_types/positive.out)

```text
7
1.75
n=7
x
日本語

(7, -7)
```

### `zero`

0 と、整数に見える小数。

入力

[`tests/problems/display_line_types/zero.in`](../../tests/problems/display_line_types/zero.in)

```text
0
```

出力

[`tests/problems/display_line_types/zero.out`](../../tests/problems/display_line_types/zero.out)

```text
0
0
n=0
x
日本語

(0, 0)
```
