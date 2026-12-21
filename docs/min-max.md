# max・min

`std::cmp::max` と `std::cmp::min` を `competition` から公開する。`use competition::*;` だけで `max(a, b)`・`min(a, b)` を呼べるようにし、`use std::cmp::{max, min};` を書く手間をなくす。

## 動機

rust-analyzer は、未 import の関数を補完に出して `use` を自動で足す。しかし `std::cmp::max`・`std::cmp::min` だけは候補に出ない（rust-analyzer 1.97 を LSP で直接動かして確かめた。同じ `std::cmp` の `max_by`・`Reverse` や `std::mem::swap` は出る。原因は特定できていない）。ライブラリから公開すれば、`use competition::*;` の下で他の関数と同じように使える。

## 抽象版のインターフェース

```rust
/// 小さい方を返す。同値のときは左の引数 `a` を返す。
pub fn min<T: Ord>(a: T, b: T) -> T;
/// 大きい方を返す。同値のときは右の引数 `b` を返す。
pub fn max<T: Ord>(a: T, b: T) -> T;
```

`std::cmp::min`・`std::cmp::max` に委譲する薄いラッパーで、独自のロジックは持たない。

## 契約

- 引数の型は `Ord` を満たす同じ型。`f64` は `Ord` を満たさないので渡せない（`f64` には `f64::max`・`f64::min` などのメソッドを使う）。
- 同値のときに返す側は `std::cmp` と同じ（`min` は `a`、`max` は `b`）。同値でも区別できる型では、この違いが見える。
- 計算量は比較 1 回。

## 使い方

```rust
use competition::*;

fn solve(a: i64, b: i64, c: i64) -> i64 {
    max(a, max(b, c)) - min(a, min(b, c))
}
```

## 検証条件

Library Checker に対応する問題はない。

- 大小の各順序（`a < b`、`a > b`）で正しい方を返すこと。
- 同値のとき、`min` は左、`max` は右を返すこと（比較に使うキーのほかに識別子を持つ構造体で確かめる）。
- 各整数型の最小値・最大値の境界。
- 空でない文字列など、`Copy` でない型でも使えること。
- `std::cmp::min`・`std::cmp::max` と結果が一致すること（乱択で比較）。
- 提出例（[`examples/min_max_range.rs`](../examples/min_max_range.rs)）が、展開後（全体・`--codeforces`）にコンパイルでき、サンプルで正しく動くこと。
