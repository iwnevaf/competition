# max・min

2 つの値の大きい方・小さい方を返す。Rust では、`use competition::*;` だけで `max(a, b)`・`min(a, b)` と書けるようにする。Nim では標準の `max`・`min` をそのまま使う。

**使い分け:** 変数をより小さい（大きい）値で更新するなら [`chmin`・`chmax`](../chmin-chmax/README.md) を使う。データ構造に渡す演算には [`Min`・`Max`](../algebra/README.md) を使う。

- ソース: [Rust](../../../src/min_max.rs)
- 内部: [トレイト、正しさ、設計の判断、検証](internals.md)

| 例題 | 使う操作 |
|---|---|
| [3 つの整数の最大値と最小値の差](../../examples/min_max_range.md) | `max`・`min` |

```rust
use competition::*;

assert_eq!(max(3, 5), 5);
assert_eq!(min(3, 5), 3);
```

```nim
import competition

doAssert max(3, 5) == 5
doAssert min(3, 5) == 3
```

## 入力

大小を比べられる同じ型の値 $a, b$ を受け取る。

## 比較

| 操作 | Rust | Nim（標準） | 返す値 |
|---|---|---|---|
| 小さい方 | `min(a, b)` | `min(a, b)` | $\min(a, b)$ |
| 大きい方 | `max(a, b)` | `max(a, b)` | $\max(a, b)$ |

- 比較は 1 回。
- **等しい値:** 大小が等しくても区別できる型では、`min` は $a$ を返す。`max` は、Rust では $b$ 、Nim では $a$ を返す。
- **Rust:** `f64` は渡せない。`x.max(y)`・`x.min(y)` を使う。

```rust
pub fn min<T: Ord>(a: T, b: T) -> T;
pub fn max<T: Ord>(a: T, b: T) -> T;
```
