# 素数を法とする有限体（Fp）

素数 $P$ で割った余りの計算を、普通の数と同じ四則演算で書けるようにする。「答えを 998244353 で割った余りで求める」問題で、余りをとる書き忘れと桁あふれをなくせる。

**使い分け:** 法は、コンパイル時に決まる $2^{31}$ 未満の素数に限る。合成数や、実行時に入力から決まる法には使えない。正確な値の分数が欲しいなら[有理数](../rational/README.md)を使う。

- ソース: [Rust](../../../src/prime_field.rs) · [Nim](../../../nim/src/competition/prime_field.nim)
- 内部: [トレイト、正しさ、設計の判断、検証](internals.md)

| 例題 | 使う操作 |
|---|---|
| [行列の積](../../examples/library_checker_matrix_product.md) | `+=`・`*` |
| [一次関数の区間合成](../../examples/prefix_sums_composite.md) | `inv`、四則 |
| [一点代入・区間の一次関数合成](../../examples/library_checker_point_set_range_composite.md) | 四則 |

```rust
use competition::{Fp, binary_pow_mul};

type Mint = Fp<998_244_353>;

let a = Mint::new(-1);
assert_eq!(a.value(), 998_244_352);
assert_eq!(a + 2usize, Mint::ONE);
assert_eq!(Mint::new(1) / Mint::new(2) * Mint::new(2), Mint::ONE);
assert_eq!(binary_pow_mul(Mint::new(2), 10).value(), 1024);
```

```nim
import competition

type Mint = Fp[998244353]

let a = Mint.init(-1)
doAssert a.value == 998244352
doAssert a + 2 == one(Mint)
doAssert Mint.init(1) / Mint.init(2) * Mint.init(2) == one(Mint)
doAssert binaryPowMul(Mint.init(2), 10).value == 1024
```

## 値

`Fp<P>`・`Fp[P]` の値 $x$ は、有限体 $\mathbb{F}_P = \mathbb{Z} / P\mathbb{Z}$ の要素を表す。 $0 \le x < P$ の整数（代表元）を 1 つ持ち、どの演算の結果も代表元に直す。

- $P$ は $2^{31}$ 未満の素数とする。998244353・1000000007 など。満たさない $P$ はコンパイルエラーになる。Rust では、値を作る箇所があるときに報告される。`cargo check` や rust-analyzer では検出されず、`cargo build`・`cargo test` で検出される。
- `type Mint = Fp<998_244_353>;`・`type Mint = Fp[998244353]` のように別名を付けて使う。以下では `Mint` と書く。
- 整数 $v$ を $P$ で割った、 $0$ 以上 $P$ 未満の余りを $v \bmod P$ と書く。負の $v$ でも $0$ 以上になる。

## 変換

| 操作 | Rust | Nim | 返す値 |
|---|---|---|---|
| 整数から | `Mint::new(v)`・`Mint::from(v)` | `Mint.init(v)` | $v \bmod P$ |
| 代表元 | `x.value()` | `x.value` | $0 \le x < P$ の整数。型は、Rust では `u32`、Nim では `int` |
| 法 | `Mint::MODULUS` | `Mint.modulus` | $P$ |
| 0 と 1 | `Mint::ZERO`・`Mint::ONE` | `zero(Mint)`・`one(Mint)` | $0$ ・ $1$ |
| 出力 | `println!("{x}")` | `echo x` | 代表元の 10 進表記 |
| 文字列から | `s.parse::<Mint>()`・`sc.read::<Mint>()` | `parse(Mint, s)`・`sc.read(Mint)` | 10 進数 $v$ について $v \bmod P$ |

- 整数からの変換は、組み込みのどの整数型でも、どの値でも正しい。
- 文字列は、省略できる符号と 1 桁以上の数字とする。桁数に上限はない。書式が違えば、Rust の `parse` は `Err(ParseFpError)` を返し、Nim の `parse` は `ValueError` を送出する。[`Scanner`](../scanner/README.md) から直接読める。
- `Mint::default()` と、Nim で `var x: Mint` と宣言しただけの値は $0$ 。

```rust
pub struct Fp<const P: u32>(/* 非公開 */);

pub fn new<T>(value: T) -> Self
where
    Self: From<T>;
pub const fn value(self) -> u32;

pub const MODULUS: u32;
pub const ZERO: Self;
pub const ONE: Self;
```

```nim
type Fp*[P: static int] = object
proc init*[P: static int](t: typedesc[Fp[P]]; x: SomeInteger): Fp[P]
proc value*[P: static int](x: Fp[P]): int
proc modulus*[P: static int](t: typedesc[Fp[P]]): int
proc zero*[P: static int](t: typedesc[Fp[P]]): Fp[P]
proc one*[P: static int](t: typedesc[Fp[P]]): Fp[P]
proc parse*[P: static int](t: typedesc[Fp[P]]; s: openArray[char]): Fp[P]
```

## 四則演算

| 操作 | Rust・Nim | 返す値 | 計算量 |
|---|---|---|---|
| 和・差・積 | `x + y`・`x - y`・`x * y` | $(x + y) \bmod P$ ・ $(x - y) \bmod P$ ・ $xy \bmod P$ | $O(1)$ |
| 符号の反転 | `-x` | $-x \bmod P$ | $O(1)$ |
| 商 | `x / y` | $z y \equiv x \pmod P$ となる $z$ | $O(\log P)$ |

- `+=`・`-=`・`*=`・`/=` も使える。
- 商は $y \ne 0$ を前提とする。 $y = 0$ なら、Rust では release ビルドでもパニックし、Nim では `Defect` になる。
- 整数とも、左右どちらに置いても演算できる。整数は先に $P$ で割った余りに直す。
  - **Rust:** `usize` と `isize` だけを使える。整数リテラルには `x * 2usize` のように型を付ける（`x * 2` は `i32` とみなされ、コンパイルできない）。他の整数型は `Mint::new(v)` で直してから演算する。
  - **Nim:** `int` を使える。`x * 2` と書ける。
- 和と積は、Rust では `iter.sum::<Mint>()`・`iter.product::<Mint>()`、Nim では `it.sum`・`it.product` でまとめて求められる。空なら $0$ ・ $1$ 。
- 累乗 $x^e$ は、[`binary_pow_mul(x, e)`・`binaryPowMul(x, e)`](../binary-power/README.md) で $O(\log e)$ で求める。 $0^0 = 1$ とする。

## 逆元

$x y \equiv 1 \pmod P$ となる $y$ を返す。 $O(\log P)$ 。

| Rust | Nim | $x = 0$ のとき |
|---|---|---|
| `x.inv()` | `x.inv` | Rust ではパニックし、Nim では `Defect` |
| `x.checked_inv()` | `x.checkedInv` | `None`・`none`。それ以外では $y$ を `Some`・`some` で返す |
| `x.inv_fermat()` | `x.invFermat` | `inv` と同じ |

`inv_fermat` は $x^{P-2}$ で求める版で、値は `inv` と同じ。通常は `inv` を使う。

```rust
pub fn inv(self) -> Self;
pub fn checked_inv(self) -> Option<Self>;
pub fn inv_fermat(self) -> Self;
```

```nim
proc inv*[P: static int](x: Fp[P]): Fp[P]
proc checkedInv*[P: static int](x: Fp[P]): Option[Fp[P]]
proc invFermat*[P: static int](x: Fp[P]): Fp[P]
```

## 比較

`==` は同じ要素か、`<` などは代表元の大小で比べる。`HashMap`・`BTreeMap`・`Table`・[`SortedTable`](../sorted-table/README.md) のキーにもできる。剰余に数としての大小はないので、`min`・`max` をとっても、元の数の最小値・最大値にはならない。
