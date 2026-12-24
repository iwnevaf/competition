# 比の降順ソート

自作の例題（問題 ID `lazy_rational_ratio_sort`）

使うモジュール: [有理数](../modules/rational/README.md)

## 問題文

$N$ 個の品物があり、 $i$ 番目の品物の価値は $v_i$ 、重さは $w_i$ である。比 $\frac{v_i}{w_i}$ の大きい順に品物の番号を並べ、最大の比を既約分数で求める。比が等しい品物は、番号の小さい順に並べる。

**入力**

```text
N
v_1 w_1
⋮
v_N w_N
```

**出力**

1 行目に品物の番号（1 始まり）を空白区切りで、2 行目に最大の比を `分子/分母` の形で出力する。

**制約**

- $1 \le N \le 2 \times 10^5$
- $0 \le v_i \le 10^9$
- $1 \le w_i \le 10^9$

## 考え方

比較だけが多いので、約分しない `LazyRational` を使う。比較は交差積で行うので $O(1)$ で、分子・分母が $10^9$ 以下なら `i64` に収まる。安定なソートを使えば、比の等しい品物は番号の順に並ぶ。

出力する最大の比だけを `Rational` に変換して約分する。

## 実装例

### Rust

[`examples/lazy_rational_ratio_sort.rs`](../../examples/lazy_rational_ratio_sort.rs)

```rust
use competition::{LazyRational, Rational};
use std::cmp::Reverse;

type L = LazyRational<i64>;
type Q = Rational<i64>;

/// 品物 (v_i, w_i) を比 v_i / w_i の大きい順に並べた番号（1 始まり）と、最大の比を既約分数で返す。
/// 0 <= v_i <= 10^9、1 <= w_i <= 10^9 なので、比較の交差積は i64 に収まる。比が等しい品物は番号順。
fn solve(input: &str) -> (Vec<usize>, Q) {
    let mut tokens = input.split_whitespace();
    let mut next = || -> i64 { tokens.next().unwrap().parse().unwrap() };
    let n = next() as usize;
    let items: Vec<(i64, i64)> = (0..n).map(|_| (next(), next())).collect();
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|&i| Reverse(L::new(items[i].0, items[i].1)));
    let (v, w) = items[order[0]];
    let best = Q::from(L::new(v, w));
    (order.into_iter().map(|i| i + 1).collect(), best)
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    let (order, best) = solve(&input);
    let order: Vec<String> = order.iter().map(ToString::to_string).collect();
    println!("{}", order.join(" "));
    println!("{best}");
}
```

### Nim

[`nim/examples/lazy_rational_ratio_sort.nim`](../../nim/examples/lazy_rational_ratio_sort.nim)

```nim
import competition
import std/[algorithm, strutils]

proc solve(sc: Scanner) =
  let n = sc.nextInt
  let ratios = sc.readSeq(n, s => initLazyRational(s.nextInt, s.nextInt))
  var order = (0 ..< n).iter.collect
  order.sort((i, j) => cmp(ratios[j], ratios[i]))
  echo order.iter.map(i => i + 1).collect.join(" ")
  echo ratios[order[0]].toRational

solve(initScanner(stdin.readAll))
```

## サンプル

### `basic`

小さい例。

入力

[`tests/problems/lazy_rational_ratio_sort/basic.in`](../../tests/problems/lazy_rational_ratio_sort/basic.in)

```text
3
1 2
3 4
2 3
```

出力

[`tests/problems/lazy_rational_ratio_sort/basic.out`](../../tests/problems/lazy_rational_ratio_sort/basic.out)

```text
2 3 1
3/4
```

### `all_zero`

比がすべて 0。

入力

[`tests/problems/lazy_rational_ratio_sort/all_zero.in`](../../tests/problems/lazy_rational_ratio_sort/all_zero.in)

```text
3
0 1
0 2
0 1
```

出力

[`tests/problems/lazy_rational_ratio_sort/all_zero.out`](../../tests/problems/lazy_rational_ratio_sort/all_zero.out)

```text
1 2 3
0/1
```

### `integer_best`

最大の比が整数になる。約分して、分母の 1 を付けて出力する。

入力

[`tests/problems/lazy_rational_ratio_sort/integer_best.in`](../../tests/problems/lazy_rational_ratio_sort/integer_best.in)

```text
2
6 3
1 1
```

出力

[`tests/problems/lazy_rational_ratio_sort/integer_best.out`](../../tests/problems/lazy_rational_ratio_sort/integer_best.out)

```text
1 2
2/1
```

### `single`

1 個だけの場合。

入力

[`tests/problems/lazy_rational_ratio_sort/single.in`](../../tests/problems/lazy_rational_ratio_sort/single.in)

```text
1
0 5
```

出力

[`tests/problems/lazy_rational_ratio_sort/single.out`](../../tests/problems/lazy_rational_ratio_sort/single.out)

```text
1
0/1
```

### `ties`

比が等しい品物を番号の順に並べる。

入力

[`tests/problems/lazy_rational_ratio_sort/ties.in`](../../tests/problems/lazy_rational_ratio_sort/ties.in)

```text
5
1 2
2 4
3 3
3 6
5 5
```

出力

[`tests/problems/lazy_rational_ratio_sort/ties.out`](../../tests/problems/lazy_rational_ratio_sort/ties.out)

```text
3 5 1 2 4
1/1
```

### `upper`

$10^9$ 付近の値と、差がごく小さい比。

入力

[`tests/problems/lazy_rational_ratio_sort/upper.in`](../../tests/problems/lazy_rational_ratio_sort/upper.in)

```text
7
999999999 1000000000
1000000000 999999999
1000000000 1000000000
999999998 999999999
0 1000000000
1000000000 1
1 1000000000
```

出力

[`tests/problems/lazy_rational_ratio_sort/upper.out`](../../tests/problems/lazy_rational_ratio_sort/upper.out)

```text
6 2 3 1 4 7 5
1000000000/1
```
