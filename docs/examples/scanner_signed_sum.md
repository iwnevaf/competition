# 整数の総和

自作の例題（問題 ID `scanner_signed_sum`）

使うモジュール: [Scanner](../modules/scanner/README.md)

## 問題文

$N$ 個の整数 $a_1, \dots, a_N$ が与えられる。総和を求めよ。

### 入力

```text
N
a_1 … a_N
```

値は、空白・タブ・改行のどれで区切られていてもよく、間に余分な空白や空行があってもよい。`+7` や `-0` と書かれていることもある。

### 出力

答えを出力する。

### 制約

- $1 \le N \le 2 \times 10^5$
- $-2^{63} \le a_i < 2^{63}$

## 考え方

`i64s(n)` で $N$ 個の値を読む。総和は $2^{63}$ を超えることがあるので、Rust では `i128` に広げてから足す。

**Nim の制限:** Nim 版は `int`（64 ビット）で足すので、先頭からの和が、途中も含めてすべて $-2^{63}$ 以上 $2^{63}$ 未満のときだけ正しい。外れると `OverflowDefect` になる。サンプルの `over_i64` と `under_i64` には使えない（128 ビット整数は、ライブラリで扱わない）。

## 実装例

### Rust

[`examples/scanner_signed_sum.rs`](../../examples/scanner_signed_sum.rs)

```rust
use competition::Scanner;

fn solve(input: &str) -> i128 {
    let mut sc = Scanner::new(input);
    let n = sc.usize();
    sc.i64s(n).into_iter().map(i128::from).sum::<i128>()
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    println!("{}", solve(&input));
}
```

### Nim

[`nim/examples/scanner_signed_sum.nim`](../../nim/examples/scanner_signed_sum.nim)

```nim
import competition

proc solve(sc: Scanner) =
  echo sc.ints(sc.nextInt).iter.sum

solve(initScanner(stdin.readAll))
```

## サンプル

### `basic`

負の値。

入力

[`tests/problems/scanner_signed_sum/basic.in`](../../tests/problems/scanner_signed_sum/basic.in)

```text
3
1 -2 3
```

出力

[`tests/problems/scanner_signed_sum/basic.out`](../../tests/problems/scanner_signed_sum/basic.out)

```text
2
```

### `i64_bounds`

`i64` の両端。

入力

[`tests/problems/scanner_signed_sum/i64_bounds.in`](../../tests/problems/scanner_signed_sum/i64_bounds.in)

```text
2
9223372036854775807 -9223372036854775808
```

出力

[`tests/problems/scanner_signed_sum/i64_bounds.out`](../../tests/problems/scanner_signed_sum/i64_bounds.out)

```text
-1
```

### `multiline`

値が複数行に分かれ、タブを含む。

入力

[`tests/problems/scanner_signed_sum/multiline.in`](../../tests/problems/scanner_signed_sum/multiline.in)

```text
3
1
	2
3
```

出力

[`tests/problems/scanner_signed_sum/multiline.out`](../../tests/problems/scanner_signed_sum/multiline.out)

```text
6
```

### `over_i64`

総和が `i64` を超える。

入力

[`tests/problems/scanner_signed_sum/over_i64.in`](../../tests/problems/scanner_signed_sum/over_i64.in)

```text
10
1000000000000000000 1000000000000000000 1000000000000000000 1000000000000000000 1000000000000000000 1000000000000000000 1000000000000000000 1000000000000000000 1000000000000000000 1000000000000000000
```

出力

[`tests/problems/scanner_signed_sum/over_i64.out`](../../tests/problems/scanner_signed_sum/over_i64.out)

```text
10000000000000000000
```

### `plus_sign`

`+` の符号（`str::parse` が受け付ける）。

入力

[`tests/problems/scanner_signed_sum/plus_sign.in`](../../tests/problems/scanner_signed_sum/plus_sign.in)

```text
2
+7 -3
```

出力

[`tests/problems/scanner_signed_sum/plus_sign.out`](../../tests/problems/scanner_signed_sum/plus_sign.out)

```text
4
```

### `single`

N の下限。

入力

[`tests/problems/scanner_signed_sum/single.in`](../../tests/problems/scanner_signed_sum/single.in)

```text
1
-5
```

出力

[`tests/problems/scanner_signed_sum/single.out`](../../tests/problems/scanner_signed_sum/single.out)

```text
-5
```

### `under_i64`

総和が `i64` を下回る。

入力

[`tests/problems/scanner_signed_sum/under_i64.in`](../../tests/problems/scanner_signed_sum/under_i64.in)

```text
10
-1000000000000000000 -1000000000000000000 -1000000000000000000 -1000000000000000000 -1000000000000000000 -1000000000000000000 -1000000000000000000 -1000000000000000000 -1000000000000000000 -1000000000000000000
```

出力

[`tests/problems/scanner_signed_sum/under_i64.out`](../../tests/problems/scanner_signed_sum/under_i64.out)

```text
-10000000000000000000
```

### `zero`

`-0`。

入力

[`tests/problems/scanner_signed_sum/zero.in`](../../tests/problems/scanner_signed_sum/zero.in)

```text
2
0 -0
```

出力

[`tests/problems/scanner_signed_sum/zero.out`](../../tests/problems/scanner_signed_sum/zero.out)

```text
0
```
