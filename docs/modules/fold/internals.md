# 区間集約トレイト（FoldExt）

[`FoldExt`](../../../src/collection.rs) は、列の半開区間をモノイドの演算で左から順に集約する[コレクションの操作別トレイト](../collection/README.md)。データ構造ごとの得意な条件は異なるが、呼び出しは `a.fold(l..r)` にそろえる。用途に合う構造を選べば、`solve` の照会の行は変えずに済む。

| 更新 | 演算に必要な条件 | 構造 | 区間集約の時間 | 仕様 |
|---|---|---|---|---|
| なし | 群 | [静的な累積和 `PrefixSums`](../prefix-sums/internals.md#静的な累積和-prefixsums) | O(1) | #101 |
| 一点代入 | モノイド | [セグメント木 `SegmentTree`](../segment-tree/README.md) | O(log n) | #39 |
| 一点加算 | 可換群 | [Fenwick 木 `FenwickTree`](../fenwick-tree/README.md) | O(log n) | #43 |
| なし | 冪等なモノイド（Min・Max など） | スパーステーブル | O(1) | 未起票 |

現在は `PrefixSums`・`SegmentTree`・`FenwickTree` が `FoldExt` を実装している。最後の行は今後の適用先を示す。

## 抽象版のインターフェース

```rust
pub trait FoldExt: CollectionTypes<Key = usize> {
    fn fold(&self, range: impl RangeBounds<usize>) -> Self::Value;
}

pub fn fold<C>(a: &C, range: impl RangeBounds<usize>) -> C::Value
where
    C: FoldExt + ?Sized;
```

- トレイトは `collection` モジュールに置き、他の操作別トレイトと同じくクレート直下に名前を指定して再公開する。自由関数 `fold` は `competition::collection` 配下に置き、`collection::fold(&a, l..r)` と呼ぶ。一般名を `use competition::*;` で持ち込まない方針（[collection.md](../collection/internals.md#公開-api)）に従う。
- `CollectionTypes` を上位トレイトにする。セグメント木が `LookupExt` や `SetExt` も実装するとき、`FoldExt + LookupExt` と組み合わせても `Value` が一つに決まる。`Key = usize` は列の添字を表す。
- トレイトはモノイドを公開せず、群や可換性も要求しない。演算に必要な条件は、各構造の構築関数の型境界で表す。冪等なモノイドを使うスパーステーブルなど、群でない構造も実装できる。
- `range` に `RangeBounds<usize>` を使うので、`..`・`l..`・`..r`・`l..r`・`..=r`・`l..=r` のどれでも書ける。ジェネリックなメソッドを持つので `dyn FoldExt` にはできない。必要とする用途はまだない。
- 戻り値は値で返す。集約値の多くは計算で作られ、参照を返せないため。

## 契約

`a` を `FoldExt` を実装する値、`n` を要素数、`m` をその構造が使うモノイド、`v_0, …, v_{n-1}` を要素の値とする。

- **区間の解釈:** `range` の始点 `s` と終点 `e` をスライスの添字と同じ規則で求める。始点は `Included(s)` なら `s`、`Excluded(s)` なら `s + 1`、`Unbounded` なら 0。終点は `Included(e)` なら `e + 1`、`Excluded(e)` なら `e`、`Unbounded` なら `n`。
- **戻り値:** `s <= e <= n` のとき、`m.op` を左から順に適用した $v_s \cdot v_{s+1} \cdots v_{e-1}$ を返す。演算の左右を入れ替えないので、非可換な演算でも順序が保たれる。
- **空区間:** `s == e` のときは `m.identity()` と等しい値を返す。空の列の `fold(..)` も同じ。
- **パニック:** `s > e`、`e > n`、または `s + 1`・`e + 1` が `usize` で表せないとき（`Excluded(usize::MAX)` の始点や `..=usize::MAX`）は、`slice[range]` と同じくパニックする。メッセージは定めない。
- **接頭辞だけ答えられる構造は実装しない。** たとえば逆元のない可換モノイドを使う Fenwick 木は `fold(..r)` にしか答えられないので、`FoldExt` を実装しない。[`FenwickTree`](../fenwick-tree/README.md) は固有メソッド `prefix_fold` を持ち、接頭辞だけを返すトレイトは作らない（#43）。
- **計算量と演算の回数は、構造ごとの文書に書く。** トレイトでは定めない。
- **`&self` で呼べる。** 区間集約は構造を変えない。内部の作業領域を書き換える実装（`Cell` で遅延評価するなど）を作る場合は、外から見た値が変わらないことをその構造の仕様に書く。

`LookupExt` を同時に実装する構造では、すべての `i < n` について `a.fold(i..i + 1) == *a.lookup(&i).unwrap()` が成り立つ。要素を保持しない構造には `LookupExt` を要求しない（[collection.md](../collection/internals.md#後続の木への適用)）。

## 使用例

```rust
use competition::{FoldExt, PrefixSums, collection};

fn middle<C: FoldExt + ?Sized>(a: &C) -> C::Value {
    a.fold(1..3)
}

let a = PrefixSums::from_unsigned([2_u64, 3, 5, 7]);
assert_eq!(middle(&a), 8);
assert_eq!(collection::fold(&a, ..=2), 10);
```

## 契約テスト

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
- 非可換な演算（$\mathbb{F}_p$ 上の一次関数の合成など）で、左右を入れ替えた畳み込みと区別できる入力を含める。
- `n = 0, 1, 2, 3` と、2 のべきでない長さを含める。乱択では長さ 0〜20 程度の小さな入力を広く試す。

[`PrefixSums` のテスト](../../../tests/static_prefix_sums.rs)は `cargo test --test static_prefix_sums` で実行できる。#39・#43 の実装でも同じ関数を使う。各構造の更新操作を挟んだ検証は、それぞれの仕様で追加する。
