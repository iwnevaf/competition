# 約分と切り上げ

自作の例題（問題 ID `integer_gcd_ceil_div`）

使うモジュール: [整数の補助](../modules/integer/README.md)

## 問題文

分数 $P / Q$ を既約分数 $P' / Q'$ （ $Q' > 0$ ）に直し、あわせて $\lceil P / Q \rceil$ を求める。

**入力**

```text
P Q
```

**出力**

$P'$ 、 $Q'$ 、 $\lceil P / Q \rceil$ を空白区切りで 1 行に出力する。

**制約**

- $-2^{63} < P < 2^{63}$
- $1 \le Q < 2^{63}$

## 考え方

$g = \gcd(P, Q)$ で分子と分母を割る。 $Q > 0$ なので $g > 0$ であり、分母は正のままになる。

切り上げをよくある式 `(P + Q - 1) / Q` で書くと、 $P$ が負のときに誤り、 $P$ が大きいとあふれる。`ceil_div` はどちらも起こさない。

## 実装例

### Rust

[`examples/integer_gcd_ceil_div.rs`](../../examples/integer_gcd_ceil_div.rs)

```rust
use competition::{ceil_div, gcd};

/// 分数 p/q を約分し、分子・分母と切り上げた整数を返す。q は正、p は i64::MIN 以外。
fn solve(input: &str) -> (i64, i64, i64) {
    let mut tokens = input.split_whitespace();
    let p: i64 = tokens.next().unwrap().parse().unwrap();
    let q: i64 = tokens.next().unwrap().parse().unwrap();
    let g = gcd(p, q);
    (p / g, q / g, ceil_div(p, q))
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    let (p, q, rounded) = solve(&input);
    println!("{p} {q} {rounded}");
}
```

### Nim

[`nim/examples/integer_gcd_ceil_div.nim`](../../nim/examples/integer_gcd_ceil_div.nim)

```nim
import competition

proc solve(sc: Scanner) =
  let (p, q) = (sc.nextInt, sc.nextInt)
  let g = gcd(p, q)
  echo p div g, " ", q div g, " ", ceilDiv(p, q)

solve(initScanner(stdin.readAll))
```

## サンプル

### `below_one`

1 より小さい正の分数で、分母が型の最大値。

入力

[`tests/problems/integer_gcd_ceil_div/below_one.in`](../../tests/problems/integer_gcd_ceil_div/below_one.in)

```text
1 9223372036854775807
```

出力

[`tests/problems/integer_gcd_ceil_div/below_one.out`](../../tests/problems/integer_gcd_ceil_div/below_one.out)

```text
1 9223372036854775807 1
```

### `large`

分子が型の最大値。分子に足してから割るとあふれる。

入力

[`tests/problems/integer_gcd_ceil_div/large.in`](../../tests/problems/integer_gcd_ceil_div/large.in)

```text
9223372036854775807 2
```

出力

[`tests/problems/integer_gcd_ceil_div/large.out`](../../tests/problems/integer_gcd_ceil_div/large.out)

```text
9223372036854775807 2 4611686018427387904
```

### `negative`

負の分数。0 の方向への丸めと切り上げが一致する。

入力

[`tests/problems/integer_gcd_ceil_div/negative.in`](../../tests/problems/integer_gcd_ceil_div/negative.in)

```text
-7 2
```

出力

[`tests/problems/integer_gcd_ceil_div/negative.out`](../../tests/problems/integer_gcd_ceil_div/negative.out)

```text
-7 2 -3
```

### `negative_exact`

負で割り切れる。

入力

[`tests/problems/integer_gcd_ceil_div/negative_exact.in`](../../tests/problems/integer_gcd_ceil_div/negative_exact.in)

```text
-12 4
```

出力

[`tests/problems/integer_gcd_ceil_div/negative_exact.out`](../../tests/problems/integer_gcd_ceil_div/negative_exact.out)

```text
-3 1 -3
```

### `positive`

正で約分できる。

入力

[`tests/problems/integer_gcd_ceil_div/positive.in`](../../tests/problems/integer_gcd_ceil_div/positive.in)

```text
10 4
```

出力

[`tests/problems/integer_gcd_ceil_div/positive.out`](../../tests/problems/integer_gcd_ceil_div/positive.out)

```text
5 2 3
```

### `zero`

分子が 0。

入力

[`tests/problems/integer_gcd_ceil_div/zero.in`](../../tests/problems/integer_gcd_ceil_div/zero.in)

```text
0 5
```

出力

[`tests/problems/integer_gcd_ceil_div/zero.out`](../../tests/problems/integer_gcd_ceil_div/zero.out)

```text
0 1 0
```
