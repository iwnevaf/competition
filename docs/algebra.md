# 代数構造

> **未実装の API。** このページは #53 の仕様で、`Commutative`・`Group`・`Zero`・`Bounded`・`Additive`・`Min`・`Max` はまだ実装していない。実装 PR でこの表記を外す。既存の [`Monoid`・`One`・`Multiplicative`](monoid.md) は実装済みで、契約は変えない。

データ構造や探索が「どんな演算ができればよいか」を、型ではなくトレイト境界で表すための部品をそろえる。たとえば Fenwick 木は「可換なモノイド」、区間和は「可換な群」を要求し、セグメント木は「モノイド」だけを要求する。提出コードは使う演算に合わせて、型（`Additive<i64>` など）かトレイト実装を渡す。

## 方針

必要なのは次の二つで、使い分けは次の基準で決める。

| 求めるもの | 使う形 | 例 |
|---|---|---|
| 演算を呼び出し側が差し替える | `Monoid`（演算を表す値を受け取る） | セグメント木、Fenwick 木、`binary_pow` |
| 数の通常の四則で足りる | 値の型へのトレイト境界（`Zero + Add + Ord` など） | Dijkstra 法の距離、累積和 |

半環・環・体（`Field`）、遅延伝播の作用は、使う仕様（行列、Lazy Segment Tree）で必要になった時点で別の仕様 Issue にする。使う先のないトレイトを先に作ると形を推測で決めることになるため、今回は含めない。

## 抽象版のインターフェース

```rust
/// 既存。`op` が結合的で、`identity` が左右の単位元（契約は monoid.md）。
pub trait Monoid {
    type Value;
    fn identity(&self) -> Self::Value;
    fn op(&self, a: &Self::Value, b: &Self::Value) -> Self::Value;
}

/// `op` が可換であることを表す目印。メソッドはない。
pub trait Commutative: Monoid {}

/// 各値が逆元を持つモノイド。
pub trait Group: Monoid {
    /// `a` の逆元を返す。
    fn inv(&self, a: &Self::Value) -> Self::Value;
}

/// 加法単位元。`One` の加法版。
pub trait Zero {
    fn zero() -> Self;
}

/// 型の最小値と最大値。
pub trait Bounded {
    const MIN: Self;
    const MAX: Self;
}

/// 加法。`identity` は `T::zero()`。サイズ 0。
pub struct Additive<T>(/* PhantomData */);
/// 最小値を取る演算。`identity` は `T::MAX`。サイズ 0。
pub struct Min<T>(/* PhantomData */);
/// 最大値を取る演算。`identity` は `T::MIN`。サイズ 0。
pub struct Max<T>(/* PhantomData */);

impl<T> Additive<T> { pub const fn new() -> Self; }  // Min・Max も同様

impl<T: Zero + Clone + Add<Output = T>> Monoid for Additive<T> { type Value = T; /* ... */ }
impl<T: Zero + Clone + Add<Output = T>> Commutative for Additive<T> {}
impl<T: Zero + Clone + Add<Output = T> + Neg<Output = T>> Group for Additive<T> { /* inv(a) = -a */ }

impl<T: Bounded + Ord + Clone> Monoid for Min<T> { type Value = T; /* op = min、identity = T::MAX */ }
impl<T: Bounded + Ord + Clone> Commutative for Min<T> {}
// Max も同様（op = max、identity = T::MIN）

// プリミティブ整数型（i8〜i128、isize、u8〜u128、usize）に実装する。
impl Zero for i64 { /* ... */ }
impl Bounded for i64 { /* ... */ }
// `Fp<P>` にも `Zero` を実装する（`One` は実装済み）。
```

- モジュールは新しく `algebra` を設け、クレート直下で再エクスポートする。既存の `monoid` モジュールは動かさない。
- `Additive`・`Min`・`Max` は `Multiplicative` と同じく `new`・`Default`・`Clone`・`Copy`・`Debug` を持つサイズ 0 の型にする。

## 契約

法則はコンパイラで検査できないため、doc コメントの契約とし、テストで確かめる。`m` は演算の値、`a`・`b` は有効な値とする。

- `Commutative`: `m.op(a, b) == m.op(b, a)`。
- `Group`: `m.op(a, &m.inv(a)) == m.identity() == m.op(&m.inv(a), a)`。`inv` の結果も有効な値になる。
- `Zero`: `zero() + a == a == a + zero()`。`One` と同様に、`Add` が結合的な型に対して実装する。
- `Bounded`: `Ord` を持つ型では、すべての値 `a` について `MIN <= a <= MAX`。

具体的な型の振る舞いは次のとおり。

- `Additive<T>` の演算は `T` の `Add`、逆元は `T` の `Neg` で、オーバーフロー時の挙動も `T` に従う。符号付き整数の最小値の逆元は `Neg` と同じくオーバーフローし、契約の範囲外とする。符号なし整数には `Neg` がないので `Group` にならない。
- 浮動小数点数は `Ord` がなく、結合則も丸めで厳密には成り立たないため、`Zero`・`Bounded` を実装せず、`Additive`・`Min`・`Max` の対象外とする。必要になった時点で扱いを決める。
- `Min`・`Max` で同値だが区別できる値（`Ord` が `Eq` より粗い型）を比べた場合は、`std::cmp::min`・`max` と同じ側を返す（`min` は左、`max` は右）。左右の順序を保つ演算として、非可換な型でも `op(a, b)` の `a` が左にある。
- `Multiplicative<T>` は `Commutative` にしない。`T` が行列のように可換でない場合があるため。乗法で可換性が必要になった時点で、実装する型を絞るか別の方法を決める。
- `Monoid` の `Value` に対する `Clone` は要求しない（既存と同じ）。ただし `Additive`・`Min`・`Max` は `T: Clone` を要求する。

## 利用側の例（擬似）

仕様を決めるために並べた擬似 `solve`。Fenwick 木とセグメント木の API は #43・#39 で決め、ここでは演算の渡し方だけを確かめる。

```rust
// 一点加算・区間和（Fenwick 木）。区間和は `Group + Commutative` が必要。
let mut bit = Fenwick::new(n, Additive::<i64>::new());
bit.add(p, x);
let sum = bit.range(l, r);

// 一点代入・区間和（セグメント木）。`Monoid` だけで足りる。
let mut seg = SegTree::new(n, Additive::<i64>::new());
seg.set(p, x);
let sum = seg.fold(l, r);

// 区間の最小値。`Min` は可換だが逆元がないので、Fenwick 木の区間照会は使えない。
let mut seg = SegTree::new(n, Min::<i64>::new());

// 一点代入・区間の写像合成。非可換な演算は呼び出し側で `Monoid` を実装する。
struct Compose;
impl Monoid for Compose {
    type Value = (Mint, Mint); // x ↦ a·x + b
    fn identity(&self) -> (Mint, Mint) { (Mint::ONE, Mint::ZERO) }
    fn op(&self, f: &(Mint, Mint), g: &(Mint, Mint)) -> (Mint, Mint) {
        // 左から先に適用する: (g ∘ f)(x) = g.0·(f.0·x + f.1) + g.1
        (f.0 * g.0, g.0 * f.1 + g.1)
    }
}
let mut seg = SegTree::new(n, Compose);

// 数の演算で足りる例（Dijkstra 法の距離）。`Monoid` は使わない。
fn dijkstra<T: Zero + Copy + Ord + Add<Output = T>>(graph: &Graph<T>, start: usize) -> Vec<Option<T>>;
```

境界は次のとおり。Fenwick 木の区間照会は `Group + Commutative`、接頭辞の照会と一点加算は `Commutative` で足りる。セグメント木は `Monoid` だけで、可換性は仮定しない（#39）。非可換な演算を `Commutative` に渡せないことは、トレイト境界でコンパイル時に分かる。

## ヘルパーの範囲

提供するのは `Additive`・`Min`・`Max` と、それぞれの `new` だけとする。提出コードの `Additive::<i64>::new()` は短く、型を指定する手間が必要だが、既存の `Multiplicative::new()` と書き方がそろう。Fenwick 木・セグメント木で加法だけを使う場合の短縮形（`Fenwick::new_add(n)` など）は、それぞれの仕様 Issue（#43・#39）で、実際の提出例の比較にもとづいて決める。`Compose` のような単一の問題専用の演算はライブラリに入れない。

## 検証条件

実装 PR でテストにする。法則は、演算を渡すとモノイド・可換・群の法則を検査する共通の契約テスト関数にまとめ、固定ケースと乱択の両方に適用する。愚直解は不要で、法則そのものが仕様である。

- `Zero`・`Bounded`: 各整数型で `zero() == 0`、`MIN`・`MAX` が型の最小・最大値と一致する。
- `Additive`: 各整数型（符号なしを含む）で結合則・可換性・単位元。符号付き整数と `Fp<P>` で逆元。最小値の逆元は契約の範囲外なので乱択から除く。
- `Min`・`Max`: 各整数型で結合則・可換性・単位元。`MIN`・`MAX` を含む値、同じ値どうし、空の畳み込みが単位元になること。
- 非可換な演算（`Compose` など）は `Monoid` を実装でき、`op` の左右の順序が保たれること。
- `Fp<P>` が `Zero` を実装し、`Additive<Fp<P>>` が `Group` になること。
- 提出形: 実装 PR ではこの部品だけを使う小さな例（`Additive`・`Min`・`Max` と `binary_pow`）をコンパイルして動作を確かめる。データ構造での利用は #43・#39 の実装 PR で確かめる。

対応する Library Checker の問題 ID はない。後続の Fenwick 木・セグメント木・Dijkstra 法の問題で間接的に検証する。
