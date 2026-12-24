# 代数構造の内部

[`Additive`・`Min`・`Max`](README.md) を使うだけなら読まなくてよい。

## Rust のトレイト

| 型 | 条件 | 実装するトレイト |
|---|---|---|
| `Additive<T>` | `T: Zero + Clone + Add<Output = T>` | `Monoid`・`Commutative` |
| `Additive<T>` | さらに `T: Neg<Output = T>` | `Group` |
| `Min<T>`・`Max<T>` | `T: Bounded + Ord + Clone` | `Monoid`・`Commutative` |

- `Zero`・`Bounded` は、プリミティブ整数型（`i8`〜`i128`、`isize`、`u8`〜`u128`、`usize`）に実装している。`Zero` は `Fp<P>`・`Rational`・`LazyRational` にも実装している。
- `Additive`・`Min`・`Max` は `Multiplicative` と同じく、`new`・`Default`・`Clone`・`Copy`・`Debug` を持つサイズ 0 の型にする。

## Nim での対応

`Group` は `concept` で、`inv(m, a)` があれば当てはまる。可換性は手続きの有無では表せないので、型を受け取るテンプレート `isCommutative(M)` を目印にし、既定を `false` とする。`Bounded` は作らず、標準の `low(T)`・`high(T)` を使う。符号なし整数の `Additive` は `inv` を持たないので、`Group` にならない。

## 設計の判断

必要なのは次の二つで、使い分けは次の基準で決める。

| 求めるもの | 使う形 | 例 |
|---|---|---|
| 演算を呼び出し側が差し替える | `Monoid`（演算を表す値を受け取る） | セグメント木、Fenwick 木、`binary_pow` |
| 数の通常の四則で足りる | 値の型へのトレイト境界（`Zero + Add + Ord` など） | Dijkstra 法の距離、累積和 |

半環・環・体（`Field`）、遅延伝播の作用は、使う仕様（行列、Lazy Segment Tree）で必要になった時点で別の仕様 Issue にする。使う先のないトレイトを先に作ると形を推測で決めることになるため、今回は含めない。

- `Min`・`Max` で同値だが区別できる値を比べた場合は、Rust の `std::cmp::min`・`max` と同じ側を返す。Nim の標準の `max` は左を返すので、`Max` の `op` では自前で選ぶ。
- `Multiplicative<T>` は `Commutative` にしない。`T` が行列のように可換でない場合があるためである。乗法で可換性が必要になった時点で、実装する型を絞るか別の方法を決める。
- 浮動小数点数は、Rust では `Ord` がなく、結合則も丸めで厳密には成り立たないため、`Zero`・`Bounded` を実装しない。必要になった時点で扱いを決める。
- 用意する演算は `Additive`・`Min`・`Max` だけとする。一次関数の合成のような、単一の問題専用の演算はライブラリに入れない。

## 検証条件

両方の言語で、次を確かめる。法則は、演算を渡すとモノイド・可換・群の法則を検査する共通の契約テストにまとめ、固定ケースと乱択の両方に適用する。

- 型の定数: 各整数型で `zero` が 0、最小値・最大値が型の端と一致する。
- `Additive`: 各整数型（符号なしを含む）で結合則・可換性・単位元。符号付き整数と有限体で逆元。最小値の逆元は契約の範囲外なので乱択から除く。
- `Min`・`Max`: 各整数型で結合則・可換性・単位元。型の端の値、同じ値どうし、空の畳み込みが単位元になること。
- 非可換な演算で、`op` の左右の順序が保たれること。

Library Checker に対応する問題はない。提出形は[例題](../../examples/algebra_additive_min_max.md)で確かめ、[セグメント木](../segment-tree/internals.md#検証条件)・[Fenwick 木](../fenwick-tree/internals.md)・[Dijkstra 法](../dijkstra/internals.md)の問題でも間接的に検証する。

## 検証の方法と結果

```bash
cargo test --test algebra
nim r --hints:off nim/tests/run.nim test_algebra
```
