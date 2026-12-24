# 有理数

分数を、誤差なしに四則演算・比較できる数として扱う。値はいつも分母が正の分数で、符号や約分の書き忘れをなくせる。

**使い分け:** 約分する時機の違う 2 つの型があり、相互に変換できる。

| 型 | 約分 | 四則・比較 | 向く用途 |
|---|---|---|---|
| `Rational` | いつも既約にする | $O(\log)$ （ Nim の比較は $O(1)$ ） | 和を重ねる計算、`HashSet`・`Table` のキー、既約分数の出力 |
| `LazyRational` | `reduce` を呼んだときだけ | $O(1)$ | 入力から作った比のソートや比較 |

剰余で答える問題では [`Fp`](../prime-field/README.md) を使う。

- ソース: [Rust](../../../src/rational.rs) · [Nim](../../../nim/src/competition/rational.nim)
- 内部: [トレイト、正しさ、設計の判断、検証](internals.md)

| 例題 | 使う操作 |
|---|---|
| [分数の和と傾きの種類数](../../examples/rational_fraction_sum.md) | `Rational`、`sum`、集合のキー |
| [比の降順ソート](../../examples/lazy_rational_ratio_sort.md) | `LazyRational` の比較、`Rational` への変換 |

```rust
use competition::{LazyRational, Rational};

type Q = Rational<i64>;

let x = Q::new(1, 2) + Q::new(1, 6);
assert_eq!(x, Q::new(2, 3));
assert_eq!((x.numer(), x.denom()), (2, 3));
assert!(LazyRational::new(1_i64, 3) < LazyRational::new(2, 5));
```

```nim
import competition

let x = initRational(1, 2) + initRational(1, 6)
doAssert x == initRational(2, 3)
doAssert (x.numer, x.denom) == (2, 3)
doAssert initLazyRational(1, 3) < initLazyRational(2, 5)
```

## 値

`Rational`・`LazyRational` の値 $x$ は、有理数 $\frac{a}{b}$ を表す。分子 $a$ と分母 $b$ は型 `T` の整数で、いつも $b > 0$ になる。

- `Rational` は、いつも既約（ $\gcd(a, b) = 1$ ）で、 $0$ は $\frac{0}{1}$ とする。同じ数の表し方は 1 つに決まる。
- `LazyRational` は、約分していない分子・分母のまま持つ。 $\frac{2}{4}$ と $\frac{1}{2}$ は、表し方が違っても `==` で等しい。
- `T` は、組み込みの符号付き整数（Nim では 64 ビット以下）とする。Nim の `Natural` などの範囲型は、コンパイルエラーになる。`int` に変換してから渡す。
- `T` の最小値は、分子・分母に使えない。演算の結果に現れる場合も対象外とする。Nim では、`-d:danger` を付けても `Defect` になる。

### 桁あふれ

結果の分子・分母が `T` に収まることを前提とする。途中の値の扱いは、言語によって違う。表では、演算する 2 つの値を $\frac{a}{b}$ と $\frac{c}{d}$ とする。

| | Rust | Nim |
|---|---|---|
| `Rational` の積・商 | 結果が収まれば正しい | 結果が収まれば正しい |
| `Rational` の和・差 | 途中の値 $a \cdot \frac{d}{g}$ ・ $c \cdot \frac{b}{g}$ と、それらの和・差も収まること（ $g = \gcd(b, d)$ ） | 結果が収まれば正しい |
| `LazyRational` の四則 | 公式どおりの $ad$ ・ $cb$ ・ $ad \pm cb$ ・ $bd$ などが収まること | 公式どおりの分子・分母が収まれば正しい |
| `Rational` の比較 | いつも正しい | いつも正しい |
| `LazyRational` の比較 | $\lvert a \rvert d$ と $\lvert c \rvert b$ が収まること | いつも正しい |
| 収まらないとき | 整数の演算と同じ。debug ビルドではパニックし、release ビルドでは値が回る | `-d:danger` でも `Defect` |

- `LazyRational` は、演算を重ねると分母が積で増える。途中で `reduce` するか、`Rational` を使う。
- Rust で `i64` の `LazyRational` を比べるときは、分子・分母の絶対値を $3 \times 10^9$ 以下にする。それより大きければ `i128` を使う。
- Nim で通った解法を Rust に移すときは、途中の値が収まるかを確かめる。

## 生成と変換

`Rational` で書く。`LazyRational` でも、Rust では型名を変え、Nim では `initLazyRational`・`checkedLazyRational`・`toLazyRational` とする。

| 操作 | Rust | Nim | 返す値 |
|---|---|---|---|
| 分数 | `Rational::new(a, b)` | `initRational(a, b)` | $\frac{a}{b}$ 。 $b < 0$ でもよい |
| 分母が 0 かもしれない分数 | `Rational::checked_new(a, b)` | `checkedRational(a, b)` | $b \ne 0$ なら `Some`・`some`、 $b = 0$ なら `None`・`none` |
| 整数 | `Rational::from_integer(n)`・`Rational::from(n)` | `n.toRational` | $\frac{n}{1}$ |
| `LazyRational` から | `Rational::from(l)` | `l.toRational` | 同じ値の既約分数 |
| `Rational` から | `LazyRational::from(r)` | `r.toLazyRational` | 同じ値 |
| 0 と 1 | `Zero::zero()`・`One::one()` | `zero(Rational[int])`・`one(Rational[int])` | $\frac{0}{1}$ ・ $\frac{1}{1}$ |

- 分数の生成で $b = 0$ なら、Rust では release ビルドでもパニックし、Nim では `Defect` になる。無限大は表せない。
- 既約にする操作（`Rational` の生成と、`LazyRational` からの変換）は $O(\log)$ 、その他は $O(1)$ 。
- Rust で `zero()`・`one()` を呼ぶには `use competition::{One, Zero};` が要る。
- `Rational::default()` と、Nim で `var x: Rational[int]` と宣言しただけの値は $\frac{0}{1}$ 。

```rust
pub struct Rational<T> { /* 非公開 */ }
pub struct LazyRational<T> { /* 非公開 */ }

// LazyRational も同じ
pub fn new(num: T, den: T) -> Self;
pub fn checked_new(num: T, den: T) -> Option<Self>;
pub fn from_integer(n: T) -> Self;
```

```nim
proc initRational*[T: SomeSignedInt](num, den: T): Rational[T]
proc checkedRational*[T: SomeSignedInt](num, den: T): Option[Rational[T]]
proc toRational*[T: SomeSignedInt](n: T): Rational[T]
proc toRational*[T](x: LazyRational[T]): Rational[T]
proc initLazyRational*[T: SomeSignedInt](num, den: T): LazyRational[T]
proc checkedLazyRational*[T: SomeSignedInt](num, den: T): Option[LazyRational[T]]
proc toLazyRational*[T: SomeSignedInt](n: T): LazyRational[T]
proc toLazyRational*[T](x: Rational[T]): LazyRational[T]
```

## 読み取り

$x = \frac{a}{b}$ とする。`reduce` だけは $O(\log)$ 、その他は $O(1)$ 。

| Rust | Nim | 返す値 |
|---|---|---|
| `x.numer()`・`x.denom()` | `x.numer`・`x.denom` | 持っている分子 $a$ ・分母 $b$ 。`LazyRational` では既約とは限らない |
| `x.floor()` | `x.floor` | $\lfloor x \rfloor$ （ $x$ 以下の最大の整数） |
| `x.ceil()` | `x.ceil` | $\lceil x \rceil$ （ $x$ 以上の最小の整数） |
| `x.abs()` | `x.abs` | $\lvert x \rvert$ |
| `x.recip()` | `x.recip` | $\frac{1}{x}$ 。 $x = 0$ なら、Rust ではパニックし、Nim では `Defect` |
| `x.reduce()` | `x.reduce` | 既約にした `LazyRational`。`Rational` にはない |
| `println!("{x}")` | `echo x` | `a/b`。整数でも `3/1` のように分母を付け、`LazyRational` では約分しない |

```rust
pub fn numer(self) -> T;
pub fn denom(self) -> T;
pub fn floor(self) -> T;
pub fn ceil(self) -> T;
pub fn recip(self) -> Self;
pub fn abs(self) -> Self;
pub fn reduce(self) -> Self;  // LazyRational だけ
```

```nim
proc numer*[T](x: Rational[T] | LazyRational[T]): T
proc denom*[T](x: Rational[T] | LazyRational[T]): T
proc floor*[T](x: Rational[T] | LazyRational[T]): T
proc ceil*[T](x: Rational[T] | LazyRational[T]): T
proc recip*[T](x: Rational[T]): Rational[T]  # LazyRational も同じ
proc abs*[T](x: Rational[T]): Rational[T]    # LazyRational も同じ
proc reduce*[T](x: LazyRational[T]): LazyRational[T]
```

## 四則演算と比較

| 操作 | Rust・Nim | 返す値 |
|---|---|---|
| 四則 | `x + y`・`x - y`・`x * y`・`x / y`・`-x` | 数としての結果 |
| 整数との四則 | `x + n`・`x - n`・`x * n`・`x / n` | $n$ を $\frac{n}{1}$ とみなした結果。整数は右側だけに置ける |
| 比較 | `x == y`・`x < y` など | 数としての比較 |

- `+=` などの複合代入も使え、右辺は整数でもよい。`Rational` と `LazyRational` の演算や比較には、どちらかに変換してから使う。
- 0 で割ると、Rust では release ビルドでもパニックし、Nim では `Defect` になる。
- 和と積は、Rust では `iter.sum::<Rational<i64>>()`・`product`、Nim では `it.sum`・`it.product` でも求められる。空なら $0$ ・ $1$ 。
- **計算量:** `Rational` の四則と、Rust での `Rational` の大小の比較は $O(\log)$ 。`Rational` の `==`、整数との和・差、`LazyRational` の四則と比較、Nim での `Rational` の比較は $O(1)$ 。
- **キー:** `Rational` は `HashSet`・`HashMap`・`Table` のキーにできる。`LazyRational` はハッシュ値を持たないので、`Rational` に変換してから使う。

`std/rationals` にも `Rational` と `toRational` がある。Nim では、`std/rationals` を同時に `import` しない。
