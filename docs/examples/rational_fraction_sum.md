# 分数の和と傾きの種類数

自作の例題（問題 ID `rational_fraction_sum`）

使うモジュール: [有理数](../modules/rational/README.md)

## 問題文

$N$ 個の正の整数 $a_1, \dots, a_N$ がある。次の 2 つを求める。

- $\displaystyle \sum_{i=1}^{N} \frac{1}{a_i}$ を既約分数で表したときの分子と分母
- 原点と点 $(a_i, i)$ を通る直線の傾きの種類数

### 入力

```text
N
a_1 a_2 … a_N
```

### 出力

1 行目に分子と分母を空白区切りで、2 行目に傾きの種類数を出力する。

### 制約

- $1 \le N \le 1000$
- $1 \le a_i \le 40$

## 考え方

分数をいつも既約で持つ `Rational` を使う。 $a_i \le 40$ なので、和の分母は $\mathrm{lcm}(1, \dots, 40) \approx 5.3 \times 10^{15}$ の約数になる。和は $N$ 以下なので、分子も $5.4 \times 10^{18}$ 以下で、`i64`・`int` に収まる。

傾きは $\frac{i}{a_i}$ である。`Rational` は同じ数の表し方が 1 つに決まるので、集合に入れて異なるものを数えられる。

## 実装例

### Rust

[`examples/rational_fraction_sum.rs`](../../examples/rational_fraction_sum.rs)

```rust
use competition::Rational;
use std::collections::HashSet;

type Q = Rational<i64>;

/// Σ 1/a_i を既約分数で求め、原点と点 (a_i, i) を結ぶ直線の傾きの種類数も数える。
/// 1 <= a_i <= 40 なので、分母 lcm(a_i) <= lcm(1..40) は i64 に収まる。
fn solve(input: &str) -> (Q, usize) {
    let mut tokens = input.split_whitespace();
    let n: usize = tokens.next().unwrap().parse().unwrap();
    let a: Vec<i64> = (0..n)
        .map(|_| tokens.next().unwrap().parse().unwrap())
        .collect();
    let sum: Q = a.iter().map(|&x| Q::new(1, x)).sum();
    let slopes: HashSet<Q> = (1..).zip(&a).map(|(i, &x)| Q::new(i, x)).collect();
    (sum, slopes.len())
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    let (sum, kinds) = solve(&input);
    println!("{} {}", sum.numer(), sum.denom());
    println!("{kinds}");
}
```

### Nim

[`nim/examples/rational_fraction_sum.nim`](../../nim/examples/rational_fraction_sum.nim)

```nim
import competition
import std/sets

proc solve(sc: Scanner) =
  let a = sc.ints(sc.nextInt)
  let sum = a.iter.map(x => initRational(1, x)).sum
  let slopes = a.iter.enumerate.map((i, x) => initRational(i + 1, x)).collect(HashSet)
  echo sum.numer, " ", sum.denom
  echo slopes.len

solve(initScanner(stdin.readAll))
```

## サンプル

### `basic`

和が整数になる。整数でも分母の 1 を出力する。

入力

[`tests/problems/rational_fraction_sum/basic.in`](../../tests/problems/rational_fraction_sum/basic.in)

```text
3
2 3 6
```

出力

[`tests/problems/rational_fraction_sum/basic.out`](../../tests/problems/rational_fraction_sum/basic.out)

```text
1 1
2
```

### `all_denominators`

$1$ から $40$ までの分母をすべて使う場合と、すべて等しい傾き。

入力

[`tests/problems/rational_fraction_sum/all_denominators.in`](../../tests/problems/rational_fraction_sum/all_denominators.in)

```text
40
1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31 32 33 34 35 36 37 38 39 40
```

出力

[`tests/problems/rational_fraction_sum/all_denominators.out`](../../tests/problems/rational_fraction_sum/all_denominators.out)

```text
2078178381193813 485721041551200
1
```

### `largest_denominator`

和の分母が最大（ $\mathrm{lcm}(1, \dots, 40)$ ）になる場合。

入力

[`tests/problems/rational_fraction_sum/largest_denominator.in`](../../tests/problems/rational_fraction_sum/largest_denominator.in)

```text
12
32 27 25 7 11 13 17 19 23 29 31 37
```

出力

[`tests/problems/rational_fraction_sum/largest_denominator.out`](../../tests/problems/rational_fraction_sum/largest_denominator.out)

```text
3567355476534953 5342931457063200
12
```

### `largest_value`

$a_i$ の上限。

入力

[`tests/problems/rational_fraction_sum/largest_value.in`](../../tests/problems/rational_fraction_sum/largest_value.in)

```text
3
40 40 40
```

出力

[`tests/problems/rational_fraction_sum/largest_value.out`](../../tests/problems/rational_fraction_sum/largest_value.out)

```text
3 40
3
```

### `reduce`

途中で約分が起きる。

入力

[`tests/problems/rational_fraction_sum/reduce.in`](../../tests/problems/rational_fraction_sum/reduce.in)

```text
5
4 4 4 4 2
```

出力

[`tests/problems/rational_fraction_sum/reduce.out`](../../tests/problems/rational_fraction_sum/reduce.out)

```text
3 2
5
```

### `same_slope`

傾きがすべて等しい。

入力

[`tests/problems/rational_fraction_sum/same_slope.in`](../../tests/problems/rational_fraction_sum/same_slope.in)

```text
4
1 2 3 4
```

出力

[`tests/problems/rational_fraction_sum/same_slope.out`](../../tests/problems/rational_fraction_sum/same_slope.out)

```text
25 12
1
```

### `single`

1 個だけの場合。

入力

[`tests/problems/rational_fraction_sum/single.in`](../../tests/problems/rational_fraction_sum/single.in)

```text
1
1
```

出力

[`tests/problems/rational_fraction_sum/single.out`](../../tests/problems/rational_fraction_sum/single.out)

```text
1 1
1
```
