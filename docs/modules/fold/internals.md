# 区間の集約の内部

[`fold`](README.md) を使うだけなら読まなくてよい。

## Rust のトレイト

```rust
pub trait FoldExt: CollectionTypes<Key = usize> {
    fn fold(&self, range: impl RangeBounds<usize>) -> Self::Value;
}

pub fn fold<C>(a: &C, range: impl RangeBounds<usize>) -> C::Value
where
    C: FoldExt + ?Sized;
```

- トレイトは `collection` モジュールに置き、他の操作別トレイトと同じくクレート直下に名前を指定して再公開する。自由関数 `fold` は `competition::collection` 配下に置き、`collection::fold(&a, l..r)` と呼ぶ。一般名を `use competition::*;` で持ち込まない方針（[コレクションの共通操作](../collection/internals.md#rust-のトレイト)）に従う。
- `CollectionTypes` を上位トレイトにする。セグメント木が `LookupExt` や `SetExt` も実装するとき、`FoldExt + LookupExt` と組み合わせても `Value` が一つに決まる。`Key = usize` は列の添字を表す。
- トレイトはモノイドを公開せず、群や可換性も要求しない。演算に必要な条件は、各構造の構築関数の型境界で表す。冪等なモノイドを使うスパーステーブルなど、群でない構造も実装できる。
- `range` に `RangeBounds<usize>` を使うので、`..`・`l..`・`..r`・`l..r`・`..=r`・`l..=r` のどれでも書ける。ジェネリックなメソッドを持つので `dyn FoldExt` にはできない。必要とする用途はまだない。
- 戻り値は値で返す。集約値の多くは計算で作られ、参照を返せないため。

## Nim での対応

`PrefixSums`・`SegmentTree`・`FenwickTree` のそれぞれに、同名の手続きを定義する。イテレータの `it.fold(init, f)` とは、引数の数で区別される。

## 設計の判断

- **接頭辞だけ答えられる構造は実装しない。** たとえば逆元のない可換モノイドを使う Fenwick 木は `fold(..r)` にしか答えられないので、`FoldExt` を実装しない。[`FenwickTree`](../fenwick-tree/README.md) は固有メソッド `prefix_fold` を持ち、接頭辞だけを返すトレイトは作らない（#43）。
- **`&self` で呼べる。** 区間集約は構造を変えない。内部の作業領域を書き換える実装（`Cell` で遅延評価するなど）を作る場合は、外から見た値が変わらないことをその構造の仕様に書く。

- 冪等なモノイド（`Min`・`Max` など）の区間を $O(1)$ で集約するスパーステーブルは、まだない。作るときは同じトレイトを実装する。

## 検証条件

`LookupExt` を同時に実装する構造では、すべての $i < n$ について `a.fold(i..i + 1) == *a.lookup(&i).unwrap()` が成り立つ。

差し替え可能な実装には[共通の検査関数](../../../tests/support/fold.rs)を使う。要素の値は、`LookupExt` を持たない構造でも検証できるように別に渡す。

```rust
/// `a` の `fold` を、`values` を `m` で左から畳み込んだ値と比べる。
fn check_fold_contract<C, M>(a: &C, m: &M, values: &[M::Value])
where
    C: FoldExt<Value = M::Value> + ?Sized,
    M: Monoid,
    M::Value: PartialEq + Debug;
```

- すべての `0 <= l <= r <= n` について、`a.fold(l..r)` が `values[l..r]` の左からの畳み込みと一致する。空区間では `m.identity()` と一致する。
- 同じ区間 `[l, r)` を、それを表せる `RangeBounds` の各形で渡しても結果が同じになる。`l..r` は常に、`l..=r - 1` は `r >= 1` のとき、`..r` と `..=r - 1` は `l == 0` のとき、`l..` は `r == n` のとき、`..` は `l == 0` かつ `r == n` のとき、`Bound` の組 `(Excluded(l - 1), Excluded(r))` と `(Excluded(l - 1), Included(r - 1))` は `l >= 1`（後者はさらに `r >= 1`）のときに使う。
- `l > r`、`r > n`、`..=usize::MAX`、始点が `Excluded(usize::MAX)` の区間でパニックする。`std::panic::catch_unwind` で確かめる。`&C` を閉包に渡すので、検査用の閉包を `AssertUnwindSafe` で包む。
- 自由関数 `collection::fold` がメソッドと同じ結果を返す。
- 非可換な演算（ $\mathbb{F}_p$ 上の一次関数の合成など）で、左右を入れ替えた畳み込みと区別できる入力を含める。
- `n = 0, 1, 2, 3` と、2 のべきでない長さを含める。乱択では長さ 0〜20 程度の小さな入力を広く試す。

Nim では、[同じ契約の検査](../../../nim/tests/fold_contract.nim)を、`l ..< r`・`l .. r` と、末尾から数えた範囲について行う。

## 検証の方法と結果

```bash
cargo test --test static_prefix_sums --test segment_tree --test fenwick_tree
nim r --hints:off nim/tests/run.nim test_prefix_sums test_segment_tree test_fenwick_tree
```
