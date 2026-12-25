# 3 つの整数の最大値と最小値の差

自作の例題（問題 ID `min_max_range`）

使うモジュール: [max・min](../modules/min-max/README.md)、[Scanner](../modules/scanner/README.md)

## 問題文

3 つの整数 $A, B, C$ が与えられる。最大値と最小値の差を求める。

### 入力

```text
A B C
```

### 出力

差を 1 行に出力する。

### 制約

- 入力の値と答えは、64 ビット符号付き整数に収まる

## 考え方

$\max(A, \max(B, C)) - \min(A, \min(B, C))$ を計算する。Rust では、`use competition::*;` だけで `max`・`min` を関数の形で呼べる。

## 実装例

### Rust

[`examples/min_max_range.rs`](../../examples/min_max_range.rs)

```rust
use competition::*;

/// 3 つの整数の最大値と最小値の差を求める。
fn solve(sc: &mut Scanner) -> i64 {
    let v = sc.i64s(3);
    max(v[0], max(v[1], v[2])) - min(v[0], min(v[1], v[2]))
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    println!("{}", solve(&mut Scanner::new(input)));
}

#[cfg(test)]
mod tests {
    use super::{Scanner, solve};

    #[test]
    fn range_of_three() {
        assert_eq!(solve(&mut Scanner::new("3 1 4")), 3);
        assert_eq!(solve(&mut Scanner::new("5 5 5")), 0);
        assert_eq!(solve(&mut Scanner::new("-2 7 0")), 9);
    }
}
```

### Nim

[`nim/examples/min_max_range.nim`](../../nim/examples/min_max_range.nim)

```nim
import competition

proc solve(sc: Scanner) =
  let (a, b, c) = (sc.nextInt, sc.nextInt, sc.nextInt)
  echo max(a, max(b, c)) - min(a, min(b, c))

solve(initScanner(stdin.readAll))
```

## サンプル

### `equal`

3 つとも等しい。

入力

[`tests/problems/min_max_range/equal.in`](../../tests/problems/min_max_range/equal.in)

```text
5 5 5
```

出力

[`tests/problems/min_max_range/equal.out`](../../tests/problems/min_max_range/equal.out)

```text
0
```

### `mixed`

最大値と最小値が異なる位置にある。

入力

[`tests/problems/min_max_range/mixed.in`](../../tests/problems/min_max_range/mixed.in)

```text
3 1 4
```

出力

[`tests/problems/min_max_range/mixed.out`](../../tests/problems/min_max_range/mixed.out)

```text
3
```

### `negative`

負の数を含む。

入力

[`tests/problems/min_max_range/negative.in`](../../tests/problems/min_max_range/negative.in)

```text
-2 7 0
```

出力

[`tests/problems/min_max_range/negative.out`](../../tests/problems/min_max_range/negative.out)

```text
9
```
