# 配列の総和・最小値・最大値

自作の例題（問題 ID `algebra_additive_min_max`）

使うモジュール: [代数構造](../modules/algebra/README.md)、[繰り返し二乗法](../modules/binary-power/README.md)

## 問題文

長さ $N$ の整数列 $A$ と、整数 $K$ が与えられる。 $A$ の総和 $S$ 、最小値、最大値と、 $S$ を $K$ 個足した値を求める。

空の列では、総和を $0$ 、最小値を 64 ビット符号付き整数の最大値、最大値を 64 ビット符号付き整数の最小値とする。

### 入力

```text
N K
A_0 A_1 … A_{N-1}
```

$N = 0$ のとき、値の行はないか、空行になる。

### 出力

4 つの値を空白区切りで 1 行に出力する。

### 制約

- $0 \le N \le 2 \times 10^5$ 、 $0 \le K$
- 入力と出力の値、および計算の途中の和は、64 ビット符号付き整数に収まる

## 考え方

データ構造を使わずに、演算だけを確かめる例である。総和・最小値・最大値は、どれも「単位元から始めて、左から順に演算する」という同じ形の畳み込みになる。演算を `Additive`・`Min`・`Max` と変えるだけでよく、空の列の答えも単位元として決まる。

$S$ を $K$ 個足した値は、加算についての $S$ の $K$ 乗なので、`binary_pow` に `Additive` を渡して $O(\log K)$ 回の加算で求める。 $K = 0$ なら単位元の $0$ になる。

## 実装例

### Rust

[`examples/algebra_additive_min_max.rs`](../../examples/algebra_additive_min_max.rs)

```rust
use competition::{Additive, Max, Min, Monoid, binary_pow};

/// 配列の総和・最小・最大と、総和を `k` 回足した値を返す。
fn solve(input: &str) -> (i64, i64, i64, i64) {
    let mut tokens = input.split_whitespace();
    let n: usize = tokens.next().unwrap().parse().unwrap();
    let k: u64 = tokens.next().unwrap().parse().unwrap();
    let a: Vec<i64> = tokens.take(n).map(|token| token.parse().unwrap()).collect();

    let (add, min, max) = (Additive::<i64>::new(), Min::<i64>::new(), Max::<i64>::new());
    let sum = a.iter().fold(add.identity(), |x, y| add.op(&x, y));
    let smallest = a.iter().fold(min.identity(), |x, y| min.op(&x, y));
    let largest = a.iter().fold(max.identity(), |x, y| max.op(&x, y));
    (sum, smallest, largest, binary_pow(sum, k, add))
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    let (sum, smallest, largest, repeated) = solve(&input);
    println!("{sum} {smallest} {largest} {repeated}");
}
```

### Nim

[`nim/examples/algebra_additive_min_max.nim`](../../nim/examples/algebra_additive_min_max.nim)

```nim
import competition

proc solve(sc: Scanner) =
  let (n, k) = (sc.nextInt, sc.nextInt)
  let a = sc.ints(n)
  let (add, smaller, larger) = (Additive[int](), Min[int](), Max[int]())
  let sum = a.iter.fold(identity(add), (x, y) => op(add, x, y))
  let smallest = a.iter.fold(identity(smaller), (x, y) => op(smaller, x, y))
  let largest = a.iter.fold(identity(larger), (x, y) => op(larger, x, y))
  echo sum, " ", smallest, " ", largest, " ", binaryPow(sum, k, add)

solve(initScanner(stdin.readAll))
```

## サンプル

### `empty`

空の列。それぞれの単位元になる。

入力

[`tests/problems/algebra_additive_min_max/empty.in`](../../tests/problems/algebra_additive_min_max/empty.in)

```text
0 5
```

出力

[`tests/problems/algebra_additive_min_max/empty.out`](../../tests/problems/algebra_additive_min_max/empty.out)

```text
0 9223372036854775807 -9223372036854775808 0
```

### `mixed`

正の数と負の数が混ざる列。

入力

[`tests/problems/algebra_additive_min_max/mixed.in`](../../tests/problems/algebra_additive_min_max/mixed.in)

```text
5 3
3 -1 4 1 -5
```

出力

[`tests/problems/algebra_additive_min_max/mixed.out`](../../tests/problems/algebra_additive_min_max/mixed.out)

```text
2 -5 4 6
```

### `negative`

負の数だけの列と、大きな $K$。

入力

[`tests/problems/algebra_additive_min_max/negative.in`](../../tests/problems/algebra_additive_min_max/negative.in)

```text
3 1000000000000
-1 -2 -3
```

出力

[`tests/problems/algebra_additive_min_max/negative.out`](../../tests/problems/algebra_additive_min_max/negative.out)

```text
-6 -3 -1 -6000000000000
```

### `single`

要素が 1 個で、 $K = 0$。

入力

[`tests/problems/algebra_additive_min_max/single.in`](../../tests/problems/algebra_additive_min_max/single.in)

```text
1 0
7
```

出力

[`tests/problems/algebra_additive_min_max/single.out`](../../tests/problems/algebra_additive_min_max/single.out)

```text
7 7 7 0
```
