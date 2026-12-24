# 繰り返し二乗法

値の $n$ 乗を $O(\log n)$ 回の演算で求める。整数の積のほか、行列の積や写像の合成など、[モノイド](../monoid/README.md)であれば何でも使える。

**使い分け:** 1 回だけ求めるなら `binary_pow`、同じ底で多くの指数を処理するなら、計算を使い回す `BinaryPower` を使う。演算が普通の乗算なら、名前に `mul` の付く短縮形を使う。

- ソース: [Rust](../../../src/binary_power.rs) · [Nim](../../../nim/src/competition/binary_power.nim)
- 内部: [トレイト、正しさ、設計の判断、検証](internals.md)

| 例題 | 使う操作 |
|---|---|
| [行列のべき乗](../../examples/library_checker_pow_of_matrix.md) | `binary_pow` |
| [配列の総和・最小値・最大値](../../examples/algebra_additive_min_max.md) | `binary_pow` |

```rust
use competition::{Additive, BinaryPower, binary_pow, binary_pow_mul};

assert_eq!(binary_pow_mul(3_u64, 4), 81);
assert_eq!(binary_pow(3_i64, 4, Additive::new()), 12); // 3 + 3 + 3 + 3

let mut powers = BinaryPower::new_mul(3_u64);
assert_eq!(powers.pow(4), 81);
assert_eq!(powers.pow(2), 9);
```

```nim
import competition

doAssert binaryPowMul(3, 4) == 81
doAssert binaryPow(3, 4, Additive[int]()) == 12 # 3 + 3 + 3 + 3

var powers = initBinaryPowerMul(3)
doAssert powers.pow(4) == 81
doAssert powers.pow(2) == 9
```

## 入力

モノイド $m = (M, \cdot, e)$ 、底 $a \in M$ 、整数の指数 $n \ge 0$ を受け取り、次の値を求める。

$$
a^0 = e, \qquad a^n = \underbrace{a \cdot a \cdots a}_{n \text{ 個}}
$$

- Rust の指数は `u64`、Nim の指数は `int` で、Nim では負なら `Defect` になる。
- **値の範囲:** 途中で $a^2, a^4, a^8, \dots$ も計算する。計算するのは $2^k \le n$ となる $a^{2^k}$ までなので、整数の積のように絶対値が増えていく演算では、 $a^n$ が型に収まれば途中もあふれない。ただし `BinaryPower` は、過去に渡した最大の指数までの値を持つ。
- 法のある計算では、値の型を[有限体](../prime-field/README.md)にする。

## べき乗

$L$ を $n$ の二進数での桁数とする（ $n \ge 1$ で $L = \lfloor \log_2 n \rfloor + 1$ ）。

| 操作 | Rust | Nim | 返す値 | 演算の回数 |
|---|---|---|---|---|
| 任意の演算で 1 回 | `binary_pow(a, n, m)` | `binaryPow(a, n, m)` | $a^n$ | $2L - 1$ 以下 |
| 乗算で 1 回 | `binary_pow_mul(a, n)` | `binaryPowMul(a, n)` | $a^n$ | $2L - 1$ 以下 |
| 底を固定する | `BinaryPower::new(a, m)` | `initBinaryPower(a, m)` | 底 $a$ の表 `p` | 0 |
| 底を固定する（乗算） | `BinaryPower::new_mul(a)` | `initBinaryPowerMul(a)` | 底 $a$ の表 `p` | 0 |
| 固定した底のべき乗 | `p.pow(n)` | `p.pow(n)` | $a^n$ | 表が足りれば $L$ 以下。足りない分は 1 項につき 1 回 |

- $n = 0$ なら、演算をせずに単位元を返す。
- `pow` は表を伸ばすことがあるので、`p` は変更できる変数（Rust では `let mut`、Nim では `var`）に置く。表は 64 要素以下。
- `p` を使っている間に、演算の文脈（法など）を変えてはならない。
- 乗算の版は、[`Multiplicative`](../monoid/README.md#乗法) を渡すのと同じ。

```rust
pub fn binary_pow<M: Monoid>(base: M::Value, exponent: u64, monoid: M) -> M::Value;
pub fn binary_pow_mul<T: One + Clone + std::ops::Mul<Output = T>>(base: T, exponent: u64) -> T;

pub struct BinaryPower<M: Monoid> { /* 非公開 */ }
pub fn new(base: M::Value, monoid: M) -> Self;
pub fn new_mul(base: T) -> Self;                 // M = Multiplicative<T>
pub fn pow(&mut self, exponent: u64) -> M::Value;
```

```nim
proc binaryPow*[V; M: Monoid](base: sink V; e: int; m: M): Value(M)
proc binaryPowMul*[T](base: sink T; e: int): T

type BinaryPower*[M] = object
proc initBinaryPower*[V; M: Monoid](base: sink V; m: M): BinaryPower[M]
proc initBinaryPowerMul*[T](base: sink T): BinaryPower[Multiplicative[T]]
proc pow*[M](p: var BinaryPower[M]; e: int): Value(M)
```
