# 代数構造

データ構造に渡す演算のうち、和（`Additive`）・最小値（`Min`）・最大値（`Max`）を用意する。あわせて、演算が可換なことや逆元を持つことを示す方法と、型の加法の単位元・最小値・最大値を定める。

**使い分け:** 演算の法則と、自作の演算の書き方は[モノイド](../monoid/README.md)にある。積には [`Multiplicative`](../monoid/README.md#乗法) を使う。

- ソース: [Rust](../../../src/algebra.rs) · [Nim](../../../nim/src/competition/algebra.nim)
- 内部: [トレイト、設計の判断、検証](internals.md)

| 例題 | 使う操作 |
|---|---|
| [配列の総和・最小値・最大値](../../examples/algebra_additive_min_max.md) | `Additive`・`Min`・`Max` |
| [一点加算・区間和](../../examples/library_checker_point_add_range_sum.md) | `Additive` |
| [一点更新・区間の最小値](../../examples/segment_tree_range_min.md) | `Min` |

```rust
use competition::{Additive, Max, Min, Monoid};

let a = [3_i64, -1, 4];
let (add, min) = (Additive::new(), Min::new());
assert_eq!(a.iter().fold(add.identity(), |x, y| add.op(&x, y)), 6);
assert_eq!(a.iter().fold(min.identity(), |x, y| min.op(&x, y)), -1);
assert_eq!(Max::<i64>::new().identity(), i64::MIN);
```

```nim
import competition

let a = [3, -1, 4]
let (add, smaller) = (Additive[int](), Min[int]())
doAssert a.iter.fold(identity(add), (x, y) => op(add, x, y)) == 6
doAssert a.iter.fold(identity(smaller), (x, y) => op(smaller, x, y)) == -1
doAssert identity(Max[int]()) == low(int)
```

## 値

`Additive`・`Min`・`Max` の値 $m$ は、型 `T` の値の二項演算 $\cdot$ と、その単位元 $e$ を表す。すべての $x$ で $e \cdot x = x \cdot e = x$ が成り立つ。 $x \cdot y = y \cdot x = e$ となる $y$ を $x$ の**逆元**と呼ぶ。

## 用意している演算

`i64`・`int` は例で、組み込みの整数型すべてで使える。

| Rust | Nim | $x \cdot y$ | 単位元 $e$ | $x$ の逆元 | 可換 |
|---|---|---|---|---|---|
| `Additive::<i64>::new()` | `Additive[int]()` | $x + y$ | $0$ | $-x$ | はい |
| `Min::<i64>::new()` | `Min[int]()` | $\min(x, y)$ | 型の最大値 | なし | はい |
| `Max::<i64>::new()` | `Max[int]()` | $\max(x, y)$ | 型の最小値 | なし | はい |

- 演算を直接使うには、Rust では `use competition::Monoid;` を添えて `m.op(&x, &y)`・`m.identity()`、Nim では `op(m, x, y)`・`identity(m)` と書く。逆元は、Rust では `use competition::Group;` を添えて `m.inv(&x)`、Nim では `inv(m, x)` で求める。どれも $O(1)$ 。
- **あふれ:** `Additive` で値があふれたときの挙動は、値の型の加算に従う。符号付き整数の最小値の逆元は型に収まらないので、使わない。符号なし整数には逆元がない。
- 浮動小数点数は、和の結合則が丸めで成り立たないため、対象外とする。Nim の `zero(float)` は使えるが、`Additive[float]` は対象外である。
- `Additive` は、[有限体](../prime-field/README.md)と[有理数](../rational/README.md)でも使える。
- 大小が等しくても区別できる値では、`Min` は左の値、`Max` は右の値を返す。

```rust
pub struct Additive<T>(/* 非公開 */);  // Min・Max も同じ形
pub const fn new() -> Self;
```

```nim
type Additive*[T] = object   # Min・Max も同じ形
```

## 可換性と逆元

使えるデータ構造は、演算の性質で決まる。性質が足りなければ、コンパイルエラーになる。

| 性質 | 満たすべき法則 | Rust | Nim | 必要とするもの |
|---|---|---|---|---|
| 可換 | すべての $x, y$ で $x \cdot y = y \cdot x$ | `Commutative` を実装 | `isCommutative` を `true` にする | [Fenwick 木](../fenwick-tree/README.md) |
| 逆元がある | すべての $x$ に $x \cdot x^{-1} = x^{-1} \cdot x = e$ となる $x^{-1}$ がある | `Group` を実装 | `inv(m, a)` を定義 | [静的な累積和](../prefix-sums/README.md)、Fenwick 木の `fold(l..r)`・`set`・`swap` |

自作の演算では、[モノイド](../monoid/README.md#定義の書き方)の定義に加えて次のように書く。例は、ビットごとの排他的論理和である。

```rust
use competition::{Commutative, FenwickTree, Group, Monoid};

struct Xor;

impl Monoid for Xor {
    type Value = u64;
    fn identity(&self) -> u64 {
        0
    }
    fn op(&self, a: &u64, b: &u64) -> u64 {
        a ^ b
    }
}
impl Commutative for Xor {}
impl Group for Xor {
    fn inv(&self, a: &u64) -> u64 {
        *a
    }
}

assert_eq!(FenwickTree::new([1, 2, 4], Xor).fold(1..3), 6);
```

```nim
import competition

type Xor = object

proc identity(m: Xor): int = 0
proc op(m: Xor; a, b: int): int = a xor b
template isCommutative(M: typedesc[Xor]): bool = true
proc inv(m: Xor; a: int): int = a

doAssert [1, 2, 4].fenwickTree(Xor()).fold(1 ..< 3) == 6
```

```rust
pub trait Commutative: Monoid {}

pub trait Group: Monoid {
    fn inv(&self, a: &Self::Value) -> Self::Value;
}
```

```nim
type Group* = concept m                          # Monoid で、inv(m, a) を定義した型
template isCommutative*(M: typedesc): bool       # 既定は false
```

## 型の定数

| 値 | Rust | Nim | 定義 |
|---|---|---|---|
| 加法の単位元 | `i64::zero()` | `zero(int)` | すべての $x$ で $0 + x = x + 0 = x$ となる $0$ |
| 最小値 | `<i64 as Bounded>::MIN` | `low(int)`（標準） | すべての $x$ で $\mathrm{MIN} \le x$ |
| 最大値 | `<i64 as Bounded>::MAX` | `high(int)`（標準） | すべての $x$ で $x \le \mathrm{MAX}$ |

Rust で `i64::zero()` と書くには `use competition::Zero;`、`Bounded` の定数には `use competition::Bounded;` が要る。

自作の値の型を `Additive` で使うには、加算 `+` と `zero` を定義する（逆元には単項の `-` も）。`Min`・`Max` で使うには、大小比較と、最小値・最大値を定義する。Rust では `Zero`・`Bounded` に加えて、`Clone`（`Min`・`Max` では `Ord` も）を実装し、Nim では `zero(T)`・`low(T)`・`high(T)` を多重定義する。

```rust
pub trait Zero {
    fn zero() -> Self;
}

pub trait Bounded {
    const MIN: Self;
    const MAX: Self;
}
```

```nim
template zero*[T: SomeNumber](t: typedesc[T]): T
```
