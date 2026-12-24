# モノイド

[セグメント木](../segment-tree/README.md)や[繰り返し二乗法](../binary-power/README.md)などに渡す「演算」を表す。結合則を満たし単位元があれば、行列の積や写像の合成のように可換でない演算も使える。

**使い分け:** 和・最小値・最大値には、用意済みの [`Additive`・`Min`・`Max`](../algebra/README.md) を使う。積には、このモジュールの `Multiplicative` を使う。それ以外の演算は、次のように自分で定義する。

- ソース: [Rust](../../../src/monoid.rs) · [Nim](../../../nim/src/competition/monoid.nim)
- 内部: [トレイト、設計の判断、検証](internals.md)

| 例題 | 使う操作 |
|---|---|
| [行列のべき乗](../../examples/library_checker_pow_of_matrix.md) | 自作のモノイド |
| [一点代入・区間の一次関数合成](../../examples/library_checker_point_set_range_composite.md) | 自作のモノイド |
| [一次関数の区間合成](../../examples/prefix_sums_composite.md) | 自作のモノイド（逆元あり） |

```rust
use competition::{Monoid, binary_pow};

struct MatMul {
    size: usize,
}

impl Monoid for MatMul {
    type Value = Vec<u64>; // 一辺 size の正方行列。長さは size * size

    fn identity(&self) -> Vec<u64> {
        (0..self.size * self.size)
            .map(|index| u64::from(index / self.size == index % self.size))
            .collect()
    }

    fn op(&self, a: &Vec<u64>, b: &Vec<u64>) -> Vec<u64> {
        let size = self.size;
        (0..size * size)
            .map(|index| {
                let (row, column) = (index / size, index % size);
                (0..size).map(|k| a[row * size + k] * b[k * size + column]).sum()
            })
            .collect()
    }
}

let fibonacci = vec![1, 1, 1, 0];
assert_eq!(binary_pow(fibonacci, 10, MatMul { size: 2 }), vec![89, 55, 55, 34]);
```

```nim
import competition

type MatMul = object
  size: int

proc identity(m: MatMul): seq[int] =
  result = newSeq[int](m.size * m.size)
  for i in 0 ..< m.size: result[i * m.size + i] = 1

proc op(m: MatMul; a, b: seq[int]): seq[int] =
  result = newSeq[int](m.size * m.size)
  for i in 0 ..< m.size:
    for j in 0 ..< m.size:
      for k in 0 ..< m.size: result[i * m.size + j] += a[i * m.size + k] * b[k * m.size + j]

doAssert binaryPow(@[1, 1, 1, 0], 10, MatMul(size: 2)) == @[89, 55, 55, 34]
```

## 満たすべき法則

モノイド $m$ は、値の集合 $M$ 、二項演算 $\cdot : M \times M \to M$ 、単位元 $e \in M$ の組を表す。すべての $x, y, z \in M$ について、次を満たすように定義する。

- 結合則: $(x \cdot y) \cdot z = x \cdot (y \cdot z)$
- 単位元: $e \cdot x = x \cdot e = x$

可換である必要はない。ライブラリは、左にある値を必ず `op` の左の引数に渡す。

**値の範囲:** $M$ は、値の型のうち $m$ にとって意味のある値の集合とする。上の `MatMul` なら、長さが `size * size` の列だけが $M$ の値である。 $M$ にない値を渡したときの結果は定めない。`identity` と `op` は $M$ の値を返すように書く。

法則はコンパイラでは検査できない。

## 定義の書き方

| 定義するもの | Rust（`impl Monoid for 型`） | Nim（最上位の `proc`） | 返す値 |
|---|---|---|---|
| 値の型 | `type Value = …;` | `identity` の返り値の型 | |
| 単位元 | `fn identity(&self) -> Self::Value` | `proc identity(m: 型): V` | $e$ |
| 演算 | `fn op(&self, a: &Self::Value, b: &Self::Value) -> Self::Value` | `proc op(m: 型; a, b: V): V` | $a \cdot b$ |

- 行列の一辺や法のように、実行時に決まる値が要る場合は、上の `MatMul` のようにフィールドに持たせる。
- 途中で文脈（フィールドの値など）が変わると、別のモノイドになる。前の演算で求めた値を持つ `BinaryPower` やデータ構造は作り直す。
- **Rust:** 自作のモノイドでは、値の型に `Clone` は要らない。
- **Nim:** 型と手続きは、`solve` などの手続きの中ではなく、最上位に置く。定義すれば、宣言しなくてもモノイドとして使える。
- 演算が可換なこと、逆元があることを使うデータ構造に渡すときは、[代数構造](../algebra/README.md#可換性と逆元)のとおりに追加で定義する。

```rust
pub trait Monoid {
    type Value;
    fn identity(&self) -> Self::Value;
    fn op(&self, a: &Self::Value, b: &Self::Value) -> Self::Value;
}
```

```nim
type Monoid* = concept m                         # 上の 2 つを定義した型がすべて当てはまる
template Value*(M: typedesc): typedesc           # モノイド M の値の型
```

## 乗法

| 操作 | Rust | Nim | 値 |
|---|---|---|---|
| 積のモノイド | `Multiplicative::<i64>::new()` | `Multiplicative[int]()` | $x \cdot y = xy$ 、 $e = 1$ |
| 乗法の単位元 | `i64::one()` | `one(int)` | $1$ |

- 組み込みの整数型と、[有限体](../prime-field/README.md)・[有理数](../rational/README.md)で使える。Nim の `one` は浮動小数にも使える。
- 自作の型で使うには、乗算 `*` と乗法の単位元を定義する。単位元は、Rust では `One` を実装し、Nim では `one(T)` を多重定義する。Rust では `Clone` も要る。
- Rust で `i64::one()` と書くには `use competition::One;` が要る。
- 値があふれたときの挙動は、値の型の乗算に従う。
- 可換とはみなさない。行列のように、乗算が可換でない型があるためである。

```rust
pub struct Multiplicative<T>(/* 非公開 */);
pub const fn new() -> Self;

pub trait One {
    fn one() -> Self;
}
```

```nim
type Multiplicative*[T] = object
template one*[T: SomeNumber](t: typedesc[T]): T
```
