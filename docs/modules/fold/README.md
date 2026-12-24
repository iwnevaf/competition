# 区間の集約（fold）

列の連続する区間の値を、演算で左から順にまとめる。[`PrefixSums`](../prefix-sums/README.md)・[`SegmentTree`](../segment-tree/README.md)・[`FenwickTree`](../fenwick-tree/README.md) に共通の操作で、データ構造を差し替えても、照会の行は `a.fold(l..r)` のまま変わらない。

**使い分け:** 次の表から、更新の有無と演算の性質で選ぶ。演算は、どれも結合則を満たすものとする。演算の性質は[代数構造](../algebra/README.md#可換性と逆元)で説明する。

| 更新 | 演算に必要な性質 | データ構造 | 照会 | 更新 1 回 |
|---|---|---|---|---|
| なし | 群（単位元と逆元がある） | [`PrefixSums`](../prefix-sums/README.md) | $O(1)$ | — |
| 一点を足す | 可換群（可換で、単位元と逆元がある） | [`FenwickTree`](../fenwick-tree/README.md) | $O(\log n)$ | $O(\log n)$ |
| 一点を置き換える | モノイド（単位元がある） | [`SegmentTree`](../segment-tree/README.md) | $O(\log n)$ | $O(\log n)$ |

逆元のない可換な演算（`Min`・`Max` など）の `FenwickTree` では、先頭からの区間を集約する `prefix_fold`・`prefixFold` だけを使える。

- ソース: [Rust](../../../src/collection.rs) · [Nim（`prefix_sums`）](../../../nim/src/competition/prefix_sums.nim) · [Nim（`segment_tree`）](../../../nim/src/competition/segment_tree.nim) · [Nim（`fenwick_tree`）](../../../nim/src/competition/fenwick_tree.nim)
- 内部: [トレイト、設計の判断、検証](internals.md)

```rust
use competition::{Additive, FenwickTree, PrefixSums, SegmentTree};

let v = [3_i64, 1, 4, 1];
assert_eq!(PrefixSums::new(v, Additive::new()).fold(1..3), 5);
assert_eq!(FenwickTree::new(v, Additive::new()).fold(1..3), 5);
assert_eq!(SegmentTree::new(v, Additive::new()).fold(1..3), 5);
```

```nim
import competition

let v = [3, 1, 4, 1]
let m = Additive[int]()
doAssert initPrefixSums(v, m).fold(1 ..< 3) == 5
doAssert v.fenwickTree(m).fold(1 ..< 3) == 5
doAssert v.segmentTree(m).fold(1 ..< 3) == 5
```

## 状態

データ構造 `a` は、列 $(a_0, \dots, a_{n-1})$ と、演算 $\cdot$ 、単位元 $e$ を表す。

## 操作

| 操作 | Rust | Nim | 返す値 |
|---|---|---|---|
| 区間の集約 | `a.fold(l..r)` | `a.fold(l ..< r)` | $a_l \cdot a_{l+1} \cdots a_{r-1}$ 。 $l = r$ なら $e$ |
| 全体の集約 | `a.fold(..)` | `a.fold` | $a_0 \cdot a_1 \cdots a_{n-1}$ 。 $n = 0$ なら $e$ |

- 区間は $0 \le l \le r \le n$ とする。それ以外では、Rust ではパニックし、Nim では `Defect` になる。Rust の `..=usize::MAX` のように、半開区間に直すと添字があふれる範囲でもパニックする。
- 左にある要素を、必ず演算の左の引数に渡す。可換でない演算でも順序が保たれる。
- **Rust:** `..`・`l..`・`..r`・`l..=r` も使える。`fold` は各データ構造の固有メソッドなので、`use` は要らない。データ構造の型を限定しない関数を書くときは、`FoldExt` を条件にする。`collection::fold(&a, l..r)` とも書ける。
- **Nim:** `l .. r`（両端を含む）と、`l .. ^1` のように末尾から数えた範囲も使える。

```rust
use competition::{FoldExt, PrefixSums};

fn middle<C: FoldExt + ?Sized>(a: &C) -> C::Value {
    a.fold(1..3)
}

assert_eq!(middle(&PrefixSums::from_unsigned([2_u64, 3, 5, 7])), 8);
```

```rust
fn fold(&self, range: impl RangeBounds<usize>) -> Self::Value;  // FoldExt
```

```nim
# M は演算の型。FenwickTree・PrefixSums も同じ形
proc fold*[M, A, B](a: SegmentTree[M]; range: HSlice[A, B]): Value(M)
proc fold*[M](a: SegmentTree[M]): Value(M)
```
