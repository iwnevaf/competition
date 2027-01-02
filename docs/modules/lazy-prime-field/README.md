# 遅延評価する有限体（LazyFp）

> **未実装**（実装は [#167](https://github.com/iwnevaf/competition/issues/167)）

素数 $P$ で割った余りを分数のまま持ち、逆元の計算を、値を取り出すときまで遅らせる。除算を何度も重ねる計算が速くなる。

**使い分け:** 基本は [`Fp`](../prime-field/README.md) を使い、除算を重ねる変数だけを `LazyFp` にする。

| 使うもの | 除算 1 回 | 値の取り出し | 1 要素 | 向く用途 |
|---|---|---|---|---|
| `Fp` | $O(\log P)$ | $O(1)$ | 4 バイト | 加減乗が中心の計算、配列や DP の表、大小の比較、キー |
| `LazyFp` | $O(1)$ | $O(\log P)$ | 8 バイト | 分母がばらばらの和や、前の結果で割る漸化式で、最後に少数の値だけを使う |

除算の結果を 1 つずつ出力するような計算では、取り出すたびに逆元を計算するので速くならない。

- 内部: [トレイト、正しさ、設計の判断、検証](internals.md)

| 例題 | 使う操作 |
|---|---|
| [分数の和（剰余）](../../examples/lazy_fp_fraction_sum.md) | `/`、和 |
| [連分数の値（剰余）](../../examples/lazy_fp_continued_fraction.md) | `Fp` と混ぜた四則 |

```rust
use competition::{Fp, LazyFp};

type Mint = Fp<998_244_353>;
type LazyMint = LazyFp<998_244_353>;

let x = LazyMint::new(1) / LazyMint::new(2) + LazyMint::new(1) / LazyMint::new(3);
assert_eq!(x, LazyMint::new(5) / LazyMint::new(6));
assert_eq!(x.value(), 831_870_295); // ここで初めて逆元を計算する

// Fp の配列と混ぜて使う
let a = [Mint::new(2), Mint::new(3)];
let y = a[0] + a[1] / x; // 2 + 3 / (5/6) = 28/5
assert_eq!(Mint::from(y) * 5usize, Mint::new(28));
```

```nim
import competition

type Mint = Fp[998244353]
type LazyMint = LazyFp[998244353]

let x = LazyMint.init(1) / LazyMint.init(2) + LazyMint.init(1) / LazyMint.init(3)
doAssert x == LazyMint.init(5) / LazyMint.init(6)
doAssert x.value == 831870295 # ここで初めて逆元を計算する

# Fp の配列と混ぜて使う
let a = [Mint.init(2), Mint.init(3)]
let y = a[0] + a[1] / x # 2 + 3 / (5/6) = 28/5
doAssert y.toFp * 5 == Mint.init(28)
```

## 値

`LazyFp<P>`・`LazyFp[P]` の値 $x$ は、有限体 $\mathbb{F}_P$ の要素を表す。分子 $p$ と分母 $q$ （ $q \ne 0$ ）を $\mathbb{F}_P$ の要素として持ち、 $x = p q^{-1}$ とする。

- $P$ は `Fp` と同じく $2^{31}$ 未満の素数とする。満たさない $P$ の扱いも [`Fp`](../prime-field/README.md#値) と同じ。
- 同じ要素でも、分子と分母の組は 1 つに決まらない。組が違っても、表す要素が同じなら `==` で等しい。
- `type Mint = Fp<998_244_353>;`・`type LazyMint = LazyFp<998_244_353>;` のように付けた別名を、以下では `Mint`・`LazyMint` と書く。整数 $v$ を $P$ で割った、 $0$ 以上 $P$ 未満の余りを $v \bmod P$ と書く。

以下で「失敗」は、Rust では release ビルドでもパニックし、Nim では `Defect` になることを指す。

## 変換

| 操作 | Rust | Nim | 返す値 | 計算量 |
|---|---|---|---|---|
| 整数から | `LazyMint::new(v)`・`LazyMint::from(v)` | `LazyMint.init(v)` | $v \bmod P$ | $O(1)$ |
| `Fp` から | `LazyMint::new(a)`・`LazyMint::from(a)` | `a.toLazyFp` | 同じ要素 | $O(1)$ |
| `Fp` へ | `Mint::from(x)` | `x.toFp` | 同じ要素 | $O(\log P)$ |
| 代表元 | `x.value()` | `x.value` | $x$ に等しい、 $0$ 以上 $P$ 未満の整数。型は、Rust では `u32`、Nim では `int` | $O(\log P)$ |
| 出力 | `println!("{x}")` | `echo x` | 代表元の 10 進表記 | $O(\log P)$ |
| 文字列から | `s.parse::<LazyMint>()`・`sc.read::<LazyMint>()` | `parse(LazyMint, s)`・`sc.read(LazyMint)` | 10 進数 $v$ について $v \bmod P$ | $O(\text{桁数})$ |
| 法 | `LazyMint::MODULUS` | `LazyMint.modulus` | $P$ | $O(1)$ |
| 0 と 1 | `LazyMint::ZERO`・`LazyMint::ONE` | `zero(LazyMint)`・`one(LazyMint)` | $0$ ・ $1$ | $O(1)$ |

- **`Fp` への変換・`value`・出力は、呼ぶたびに逆元を計算する。** 結果は保存しないので、何度も使う値は `Fp` に変換して持つ。
- 受け取れる整数型と文字列の書式、書式が違うときの挙動は [`Fp`](../prime-field/README.md#変換) と同じ。
- `LazyMint::default()` と、Nim で `var x: LazyMint` と宣言しただけの値は $0$ 。

```rust
pub struct LazyFp<const P: u32> { /* 非公開 */ }

pub fn new<T>(value: T) -> Self
where
    Self: From<T>;
pub fn value(self) -> u32;

pub const MODULUS: u32;
pub const ZERO: Self;
pub const ONE: Self;

impl<const P: u32> From<Fp<P>> for LazyFp<P>;
impl<const P: u32> From<LazyFp<P>> for Fp<P>;
```

```nim
type LazyFp*[P: static int] = object
proc init*[P: static int](t: typedesc[LazyFp[P]]; x: SomeInteger): LazyFp[P]
proc toLazyFp*[P: static int](x: Fp[P]): LazyFp[P]
proc toFp*[P: static int](x: LazyFp[P]): Fp[P]
proc value*[P: static int](x: LazyFp[P]): int
proc modulus*[P: static int](t: typedesc[LazyFp[P]]): int
proc zero*[P: static int](t: typedesc[LazyFp[P]]): LazyFp[P]
proc one*[P: static int](t: typedesc[LazyFp[P]]): LazyFp[P]
proc parse*[P: static int](t: typedesc[LazyFp[P]]; s: openArray[char]): LazyFp[P]
```

## 四則演算

$x, y$ の少なくとも一方を `LazyFp` とする。もう一方は `LazyFp`・`Fp`・整数のどれでもよく、左右どちらに置いてもよい。結果は `LazyFp` になり、どれも $O(1)$ で、逆元を計算しない。

| 操作 | Rust・Nim | 返す値 |
|---|---|---|
| 和・差・積 | `x + y`・`x - y`・`x * y` | $\mathbb{F}_P$ での $x + y$ ・ $x - y$ ・ $xy$ |
| 符号の反転 | `-x` | $-x$ |
| 商 | `x / y` | $z y = x$ となる $z$ |

- **`Fp` どうしの `a / b` は、結果を `LazyFp` に入れる場合でも `Fp` の除算になり、 $O(\log P)$ かかる。** `LazyMint::from(a) / b`・`a.toLazyFp / b` のように、どちらかを先に `LazyFp` にする。
- 商は $y \ne 0$ を前提とする。 $y = 0$ なら、値を取り出すときではなく、除算をした時点で失敗する。
- `+=`・`-=`・`*=`・`/=` も使える。左辺は `LazyFp`、右辺は `LazyFp`・`Fp`・整数とする。
- 整数は、 $P$ で割った余りに直してから演算する。使える整数は、Rust では `usize` と `isize`（リテラルは `x * 2usize` のように書く）、Nim では `int`。
- `LazyFp` の列の和と積は、Rust では `iter.sum::<LazyMint>()`・`iter.product::<LazyMint>()`、Nim では `it.sum`・`it.product` で求められる。空なら $0$ ・ $1$ 。
- 累乗は、[`binary_pow_mul(x, e)`・`binaryPowMul(x, e)`](../binary-power/README.md) で $O(\log e)$ で求める。

## 逆元

$x y = 1$ となる $y$ を、`LazyFp` で返す。分子と分母を入れ替えるだけなので $O(1)$ 。

| Rust | Nim | $x = 0$ のとき |
|---|---|---|
| `x.inv()` | `x.inv` | 失敗する |
| `x.checked_inv()` | `x.checkedInv` | `None`・`none`。それ以外では $y$ を `Some`・`some` で返す |

```rust
pub fn inv(self) -> Self;
pub fn checked_inv(self) -> Option<Self>;
```

```nim
proc inv*[P: static int](x: LazyFp[P]): LazyFp[P]
proc checkedInv*[P: static int](x: LazyFp[P]): Option[LazyFp[P]]
```

## 比較

`==` は、 $\mathbb{F}_P$ の要素として等しいかを $O(1)$ で返す。両辺とも `LazyFp` とする。

`<` などの大小の比較はできず、`HashMap`・`BTreeMap`・`Table`・[`SortedTable`](../sorted-table/README.md) のキーにもできない（どちらもコンパイルエラーになる）。必要なら `Fp` に変換してから使う。
