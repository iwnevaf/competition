# 整数範囲の二分探索

単調な条件が切り替わる位置を、整数の範囲から $O(\log n)$ 回の判定で求める。条件が偽から真に変わるなら `first_true`、真から偽に変わるなら `last_true` を使う。

**使い分け:** 整列した値の中での順位を何度も調べるなら、[座標圧縮](../coordinate-compression/README.md)の `lower_bound`・`upper_bound` も使える。

- ソース: [Rust](../../../src/binary_search.rs) · [Nim](../../../nim/src/competition/binary_search.nim)
- 内部: [トレイト、正しさ、検証](internals.md)

| 例題 | 使う操作 |
|---|---|
| [整数の k 乗根](../../examples/library_checker_kth_root_integer.md) | `last_true` |
| [数当て](../../examples/scanner_guess_number.md) | `last_true`（Nim では `lastTrue`） |

```rust
use competition::first_true;

let a = [2, 5, 7, 11];
assert_eq!(first_true(0..a.len(), |i| a[i] >= 5), 1);
```

```nim
import competition

let a = [2, 5, 7, 11]
doAssert firstTrue(0 ..< a.len, i => a[i] >= 5) == 1
```

## 入力

整数の範囲と、整数を受け取って真偽を返す条件 $p$ を受け取る。範囲は半開区間 $[l, r)$ で表し、長さを $n = r - l$ とする。Nim で両端を含む `a .. b` を渡したときは、 $l = a$ 、 $r = b + 1$ とみなす。

- $l \le r$ とする。 $l = r$ なら空の範囲になる（`a .. b` では $a = b + 1$ のとき）。 $l > r$ なら、条件を呼ばずに Rust ではパニックし、Nim では `Defect` になる。
- 条件は $[l, r)$ の中で単調とする。単調でないときに返る値は定めない。
- 組み込みの整数型すべてで使える。負の値を含む範囲や、型の最小値・最大値を端とする範囲でもよい。

## 境界の探索

| 操作 | Rust | Nim | 条件の並び | 返す値 |
|---|---|---|---|---|
| 最初の真 | `first_true(l..r, p)`、`(l..r).first_true(p)` | `firstTrue(l ..< r, p)` | 偽 … 偽 真 … 真 | $\min \lbrace x \in [l, r) \mid p(x) \rbrace$ 。なければ $r$ |
| 最後の真 | `last_true(l..r, p)`、`(l..r).last_true(p)` | `lastTrue(l ..< r, p)` | 真 … 真 偽 … 偽 | $\max \lbrace x \in [l, r) \mid p(x) \rbrace$ を `Some`・`some` で返す。なければ `None`・`none` |

- **計算量:** 条件を呼ぶ回数は $O(\log(n + 1))$ 、追加のメモリは $O(1)$ 。空の範囲では一度も呼ばない。
- 条件に $r$ を渡すことはない。
- **Rust:** メソッドの形で呼ぶには `use competition::BinarySearchRangeExt;` が要る。条件はクロージャで書き、`&mut` で外の変数を変えてもよい。
- **Nim:** 条件は `x => a[x] >= k` の形で書く。両端を含む `a .. b` も渡せて、該当する値がない `firstTrue` は $b + 1$ を返す。`a .. high(T)` で該当する値がなければ、返す値を表せないので `Defect` になる。範囲の両端は同じ整数型にする（`int` と `int64` は混ぜてよい）。それ以外はコンパイルエラーになる。符号なし整数で空になりうる範囲は、[規約](../../nim/conventions.md#範囲)のとおり `int` で書く。

```rust
pub fn first_true<T: BinarySearchInteger>(range: Range<T>, predicate: impl FnMut(T) -> bool) -> T;
pub fn last_true<T: BinarySearchInteger>(
    range: Range<T>,
    predicate: impl FnMut(T) -> bool,
) -> Option<T>;

fn first_true(self, predicate: impl FnMut(T) -> bool) -> T;         // BinarySearchRangeExt
fn last_true(self, predicate: impl FnMut(T) -> bool) -> Option<T>;  // BinarySearchRangeExt
```

```nim
template firstTrue*[A, B: SomeInteger](range: HSlice[A, B]; f: untyped): untyped  # 整数を返す
template lastTrue*[A, B: SomeInteger](range: HSlice[A, B]; f: untyped): untyped   # Option を返す
```
