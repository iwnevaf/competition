use crate::{Integer, One, Zero, ceil_div, floor_div, gcd};
use std::cmp::Ordering;
use std::fmt;
use std::iter::{Product, Sum};
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

/// いつも既約で、分母が正の分数。`type Q = Rational<i64>;` のように別名を付けて使う。
///
/// `T` は符号付きの整数型。同じ数の表し方が 1 つに決まるので、`HashMap` などのキーにできる。
///
/// | 操作 | 意味 |
/// |---|---|
/// | `Q::new(a, b)` | `a / b`。`b == 0` ならパニックする |
/// | `Q::from(n)` | 整数 `n` |
/// | `x + y`・`x - y`・`x * y`・`x / y` | 四則。右辺は整数でもよい。O(log) |
/// | `x < y`・`x == y` | 数としての比較。桁あふれしない。大小は O(log)、`==` は O(1) |
/// | `x.numer()`・`x.denom()` | 既約の分子・分母（分母は正） |
/// | `x.floor()`・`x.ceil()`・`x.abs()`・`x.recip()` | 切り捨て・切り上げ・絶対値・逆数 |
///
/// `+=` などと、`iter.sum::<Q>()`・`iter.product::<Q>()` も使える。出力は `a/b`（整数でも `3/1`）。
/// 0 で割ると、release ビルドでもパニックする。
///
/// 積と商は、結果の分子・分母が `T` に収まれば正しい。`a/b` と `c/d` の和・差では、`g` を `b`・`d` の最大公約数として、途中の値
/// `a·(d/g)`・`c·(b/g)` とそれらの和・差も収まること。収まらなければ `T` の演算と同じくあふれる。
/// 分子・分母に `T::MIN` は使えない。
/// 比較やソートだけなら、約分しない [`LazyRational`] が速い。
///
/// ```
/// use competition::Rational;
/// type Q = Rational<i64>;
/// let x = Q::new(1, 2) + Q::new(1, 6);
/// assert_eq!((x.numer(), x.denom()), (2, 3));
/// assert!(x > Q::new(1, 3) && x + 1 == Q::new(5, 3));
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rational<T> {
    num: T,
    den: T,
}

/// `b > 0` のとき、`a = q·b + r`・`0 <= r < b` を満たす `(q, r)` を返す。桁あふれしない。
fn div_rem_floor<T: Integer>(a: T, b: T) -> (T, T) {
    let (q, r) = (a / b, a % b);
    if r < T::zero() {
        (q - T::one(), r + b)
    } else {
        (q, r)
    }
}

impl<T: Integer + Neg<Output = T>> Rational<T> {
    /// 既約で `den > 0` の分子・分母から、検査せずに作る。
    fn from_reduced(num: T, den: T) -> Self {
        Self { num, den }
    }

    /// 分数 `num / den` を既約にして作る。`den < 0` でもよい。O(log)。
    ///
    /// `den == 0` ならパニックする。
    pub fn new(num: T, den: T) -> Self {
        Self::checked_new(num, den).expect("有理数の分母が 0")
    }

    /// 分数 `num / den` を既約にして `Some` で返す。`den == 0` なら `None`。O(log)。
    pub fn checked_new(num: T, den: T) -> Option<Self> {
        if den == T::zero() {
            return None;
        }
        let g = gcd(num, den);
        let (num, den) = (num / g, den / g);
        Some(if den < T::zero() {
            Self::from_reduced(-num, -den)
        } else {
            Self::from_reduced(num, den)
        })
    }

    /// 整数 `n` を表す分数 `n / 1` を返す。O(1)。
    pub fn from_integer(n: T) -> Self {
        Self::from_reduced(n, T::one())
    }

    /// 既約の分子を返す。O(1)。
    pub fn numer(self) -> T {
        self.num
    }

    /// 既約の分母を返す。いつも正。O(1)。
    pub fn denom(self) -> T {
        self.den
    }

    /// `self` 以下の最大の整数を返す。負の値でも正しい（`-1/2` なら `-1`）。O(1)。
    pub fn floor(self) -> T {
        floor_div(self.num, self.den)
    }

    /// `self` 以上の最小の整数を返す。負の値でも正しい（`-1/2` なら `0`）。O(1)。
    pub fn ceil(self) -> T {
        ceil_div(self.num, self.den)
    }

    /// 逆数 `1 / self` を返す。`self` が 0 ならパニックする。O(1)。
    pub fn recip(self) -> Self {
        let zero = T::zero();
        assert!(self.num != zero, "0 の逆数は存在しない");
        if self.num < zero {
            Self::from_reduced(-self.den, -self.num)
        } else {
            Self::from_reduced(self.den, self.num)
        }
    }

    /// 絶対値を返す。O(1)。
    pub fn abs(self) -> Self {
        if self.num < T::zero() { -self } else { self }
    }
}

impl<T: Integer + Neg<Output = T>> Default for Rational<T> {
    fn default() -> Self {
        Self::zero()
    }
}

impl<T: Integer + Neg<Output = T>> Zero for Rational<T> {
    /// `0/1` を返す。`Zero::zero()` と書くには `use competition::Zero;` が要る。O(1)。
    fn zero() -> Self {
        Self::from_integer(T::zero())
    }
}

impl<T: Integer + Neg<Output = T>> One for Rational<T> {
    /// `1/1` を返す。`One::one()` と書くには `use competition::One;` が要る。O(1)。
    fn one() -> Self {
        Self::from_integer(T::one())
    }
}

impl<T: Integer + Neg<Output = T>> From<T> for Rational<T> {
    fn from(n: T) -> Self {
        Self::from_integer(n)
    }
}

impl<T: Integer + Neg<Output = T>> Neg for Rational<T> {
    type Output = Self;
    fn neg(self) -> Self {
        Self::from_reduced(-self.num, self.den)
    }
}

/// Knuth の方法。途中の値 `a·(d/g)`・`c·(b/g)`・その和と、結果の分母が `T` に収まること（`self` を `a/b`、`rhs` を `c/d`、`g` を分母の最大公約数とする）。
impl<T: Integer + Neg<Output = T>> Add for Rational<T> {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        let g = gcd(self.den, rhs.den);
        let t = self.num * (rhs.den / g) + rhs.num * (self.den / g);
        let g2 = gcd(t, g);
        Self::from_reduced(t / g2, self.den / g * (rhs.den / g2))
    }
}

/// `self + (-rhs)`。条件は加算と同じ。
impl<T: Integer + Neg<Output = T>> Sub for Rational<T> {
    type Output = Self;
    #[allow(clippy::suspicious_arithmetic_impl)]
    fn sub(self, rhs: Self) -> Self {
        self + -rhs
    }
}

/// 交差して約分してから掛ける。結果の分子・分母が `T` に収まれば、途中でも桁あふれしない。
impl<T: Integer + Neg<Output = T>> Mul for Rational<T> {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        let g1 = gcd(self.num, rhs.den);
        let g2 = gcd(rhs.num, self.den);
        Self::from_reduced(
            self.num / g1 * (rhs.num / g2),
            self.den / g2 * (rhs.den / g1),
        )
    }
}

/// `self * rhs.recip()`。`rhs` が 0 なら panic。
impl<T: Integer + Neg<Output = T>> Div for Rational<T> {
    type Output = Self;
    #[allow(clippy::suspicious_arithmetic_impl)]
    fn div(self, rhs: Self) -> Self {
        self * rhs.recip()
    }
}

/// `(a + n·b) / b`。既約のままなので約分しない。`n·b` とその和が `T` に収まること。
impl<T: Integer + Neg<Output = T>> Add<T> for Rational<T> {
    type Output = Self;
    fn add(self, rhs: T) -> Self {
        Self::from_reduced(self.num + rhs * self.den, self.den)
    }
}

/// `(a − n·b) / b`。既約のままなので約分しない。`n·b` とその差が `T` に収まること。
impl<T: Integer + Neg<Output = T>> Sub<T> for Rational<T> {
    type Output = Self;
    fn sub(self, rhs: T) -> Self {
        Self::from_reduced(self.num - rhs * self.den, self.den)
    }
}

/// `self * Rational::from_integer(rhs)`。
impl<T: Integer + Neg<Output = T>> Mul<T> for Rational<T> {
    type Output = Self;
    fn mul(self, rhs: T) -> Self {
        self * Self::from_integer(rhs)
    }
}

/// `self / Rational::from_integer(rhs)`。`rhs == 0` なら panic。
impl<T: Integer + Neg<Output = T>> Div<T> for Rational<T> {
    type Output = Self;
    fn div(self, rhs: T) -> Self {
        self / Self::from_integer(rhs)
    }
}

macro_rules! impl_assign {
    ($($trait:ident, $method:ident, $op:ident);*) => {
        $(
            impl<T: Integer + Neg<Output = T>> $trait for Rational<T> {
                fn $method(&mut self, rhs: Self) {
                    *self = (*self).$op(rhs);
                }
            }

            impl<T: Integer + Neg<Output = T>> $trait<T> for Rational<T> {
                fn $method(&mut self, rhs: T) {
                    *self = (*self).$op(rhs);
                }
            }
        )*
    };
}

impl_assign!(
    AddAssign, add_assign, add;
    SubAssign, sub_assign, sub;
    MulAssign, mul_assign, mul;
    DivAssign, div_assign, div
);

/// 連分数展開で比べる。どの値でも桁あふれしない。O(log min(b, d)) 時間。
impl<T: Integer + Neg<Output = T>> Ord for Rational<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        let (mut a, mut b, mut c, mut d) = (self.num, self.den, other.num, other.den);
        let mut reversed = false;
        let order = loop {
            let (q1, r1) = div_rem_floor(a, b);
            let (q2, r2) = div_rem_floor(c, d);
            if q1 != q2 {
                break q1.cmp(&q2);
            }
            let zero = T::zero();
            match (r1 == zero, r2 == zero) {
                (true, true) => break Ordering::Equal,
                (true, false) => break Ordering::Less,
                (false, true) => break Ordering::Greater,
                // r1/b と r2/d の大小は、b/r1 と d/r2 の大小の逆。
                (false, false) => {
                    (a, b, c, d) = (b, r1, d, r2);
                    reversed = !reversed;
                }
            }
        };
        if reversed { order.reverse() } else { order }
    }
}

impl<T: Integer + Neg<Output = T>> PartialOrd for Rational<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<T: fmt::Display> fmt::Display for Rational<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.num, self.den)
    }
}

impl<T: fmt::Debug> fmt::Debug for Rational<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}/{:?}", self.num, self.den)
    }
}

impl<T: Integer + Neg<Output = T>> Sum for Rational<T> {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::zero(), Add::add)
    }
}

impl<'a, T: Integer + Neg<Output = T>> Sum<&'a Self> for Rational<T> {
    fn sum<I: Iterator<Item = &'a Self>>(iter: I) -> Self {
        iter.copied().sum()
    }
}

impl<T: Integer + Neg<Output = T>> Product for Rational<T> {
    fn product<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::one(), Mul::mul)
    }
}

impl<'a, T: Integer + Neg<Output = T>> Product<&'a Self> for Rational<T> {
    fn product<I: Iterator<Item = &'a Self>>(iter: I) -> Self {
        iter.copied().product()
    }
}

/// 分母が正の分数。約分は [`reduce`](Self::reduce) と [`Rational`] への変換のときだけ行う。
///
/// `T` は符号付きの整数型。作るのも比べるのも O(1) なので、比のソートに向く。
///
/// | 操作 | 意味 |
/// |---|---|
/// | `LazyRational::new(a, b)` | `a / b`。`b == 0` ならパニックする |
/// | `x < y`・`x == y` | 数としての比較（`2/4 == 1/2`）。O(1) |
/// | `x + y`・`x - y`・`x * y`・`x / y` | 四則。右辺は整数でもよい。O(1) |
/// | `x.numer()`・`x.denom()` | 分子・分母。既約とは限らない |
/// | `x.floor()`・`x.ceil()`・`x.abs()`・`x.recip()` | 切り捨て・切り上げ・絶対値・逆数 |
/// | `x.reduce()`・`Rational::from(x)` | 既約にする。O(log) |
///
/// `a/b` と `c/d` は `a·d` と `c·b` で比べる。`|a|·d` と `|c|·b` が `T` に収まること。`i64` なら、分子・分母の
/// 絶対値が 3×10⁹ 以下で足りる。四則も、公式どおりの分子・分母と途中の値が収まること。
/// 演算を重ねると分母が積で増えるので、和を重ねるなら `Rational` を使う。
/// 0 で割ると、release ビルドでもパニックする。分子・分母に `T::MIN` は使えない。
///
/// `Hash` は実装しない。`HashMap` などのキーにするときは `Rational` に変換する。
///
/// ```
/// use competition::LazyRational;
/// let mut v = [(1, 2), (3, 4), (2, 3)].map(|(a, b)| LazyRational::new(a, b));
/// v.sort();
/// assert_eq!(v.map(|x| (x.numer(), x.denom())), [(1, 2), (2, 3), (3, 4)]);
/// ```
#[derive(Clone, Copy)]
pub struct LazyRational<T> {
    num: T,
    den: T,
}

impl<T: Integer + Neg<Output = T>> LazyRational<T> {
    /// `den > 0` の分子・分母から、検査せずに作る。
    fn from_raw(num: T, den: T) -> Self {
        Self { num, den }
    }

    /// 分数 `num / den` を、約分せずに作る。`den < 0` なら分子・分母の符号を反転する。O(1)。
    ///
    /// `den == 0` ならパニックする。
    pub fn new(num: T, den: T) -> Self {
        Self::checked_new(num, den).expect("有理数の分母が 0")
    }

    /// 分数 `num / den` を、約分せずに `Some` で返す。`den == 0` なら `None`。O(1)。
    pub fn checked_new(num: T, den: T) -> Option<Self> {
        let zero = T::zero();
        if den == zero {
            None
        } else if den < zero {
            Some(Self::from_raw(-num, -den))
        } else {
            Some(Self::from_raw(num, den))
        }
    }

    /// 整数 `n` を表す分数 `n / 1` を返す。O(1)。
    pub fn from_integer(n: T) -> Self {
        Self::from_raw(n, T::one())
    }

    /// 持っている分子を返す。既約とは限らない。O(1)。
    pub fn numer(self) -> T {
        self.num
    }

    /// 持っている分母を返す。いつも正だが、既約とは限らない。O(1)。
    pub fn denom(self) -> T {
        self.den
    }

    /// `self` 以下の最大の整数を返す。負の値でも正しい（`-1/2` なら `-1`）。O(1)。
    pub fn floor(self) -> T {
        floor_div(self.num, self.den)
    }

    /// `self` 以上の最小の整数を返す。負の値でも正しい（`-1/2` なら `0`）。O(1)。
    pub fn ceil(self) -> T {
        ceil_div(self.num, self.den)
    }

    /// 逆数 `1 / self` を返す。`self` が 0 ならパニックする。O(1)。
    pub fn recip(self) -> Self {
        let zero = T::zero();
        assert!(self.num != zero, "0 の逆数は存在しない");
        if self.num < zero {
            Self::from_raw(-self.den, -self.num)
        } else {
            Self::from_raw(self.den, self.num)
        }
    }

    /// 絶対値を返す。O(1)。
    pub fn abs(self) -> Self {
        if self.num < T::zero() { -self } else { self }
    }

    /// 同じ値を既約の分子・分母で表した `LazyRational` を返す。O(log)。
    pub fn reduce(self) -> Self {
        let g = gcd(self.num, self.den);
        Self::from_raw(self.num / g, self.den / g)
    }
}

impl<T: Integer + Neg<Output = T>> Default for LazyRational<T> {
    fn default() -> Self {
        Self::zero()
    }
}

impl<T: Integer + Neg<Output = T>> Zero for LazyRational<T> {
    /// `0/1` を返す。`Zero::zero()` と書くには `use competition::Zero;` が要る。O(1)。
    fn zero() -> Self {
        Self::from_integer(T::zero())
    }
}

impl<T: Integer + Neg<Output = T>> One for LazyRational<T> {
    /// `1/1` を返す。`One::one()` と書くには `use competition::One;` が要る。O(1)。
    fn one() -> Self {
        Self::from_integer(T::one())
    }
}

impl<T: Integer + Neg<Output = T>> From<T> for LazyRational<T> {
    fn from(n: T) -> Self {
        Self::from_integer(n)
    }
}

/// 既約のまま変換する。O(1) 時間。
impl<T: Integer + Neg<Output = T>> From<Rational<T>> for LazyRational<T> {
    fn from(r: Rational<T>) -> Self {
        Self::from_raw(r.num, r.den)
    }
}

/// 約分して変換する。分子・分母は `l.reduce()` と同じ。O(log min(|num|, den)) 時間。
impl<T: Integer + Neg<Output = T>> From<LazyRational<T>> for Rational<T> {
    fn from(l: LazyRational<T>) -> Self {
        let l = l.reduce();
        Self::from_reduced(l.num, l.den)
    }
}

impl<T: Integer + Neg<Output = T>> Neg for LazyRational<T> {
    type Output = Self;
    fn neg(self) -> Self {
        Self::from_raw(-self.num, self.den)
    }
}

/// `self` を `a/b`、`rhs` を `c/d` として `(a·d + c·b) / (b·d)`。途中の値と結果が `T` に収まること。
impl<T: Integer + Neg<Output = T>> Add for LazyRational<T> {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self::from_raw(self.num * rhs.den + rhs.num * self.den, self.den * rhs.den)
    }
}

/// `self` を `a/b`、`rhs` を `c/d` として `(a·d − c·b) / (b·d)`。途中の値と結果が `T` に収まること。
impl<T: Integer + Neg<Output = T>> Sub for LazyRational<T> {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self::from_raw(self.num * rhs.den - rhs.num * self.den, self.den * rhs.den)
    }
}

/// `(a·c) / (b·d)`。結果が `T` に収まること。
impl<T: Integer + Neg<Output = T>> Mul for LazyRational<T> {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        Self::from_raw(self.num * rhs.num, self.den * rhs.den)
    }
}

/// `(a·d) / (b·c)`。`rhs` が 0 なら panic。結果が `T` に収まること。
impl<T: Integer + Neg<Output = T>> Div for LazyRational<T> {
    type Output = Self;
    #[allow(clippy::suspicious_arithmetic_impl)]
    fn div(self, rhs: Self) -> Self {
        self * rhs.recip()
    }
}

/// `(a + n·b) / b`。`n·b` とその和が `T` に収まること。
impl<T: Integer + Neg<Output = T>> Add<T> for LazyRational<T> {
    type Output = Self;
    fn add(self, rhs: T) -> Self {
        Self::from_raw(self.num + rhs * self.den, self.den)
    }
}

/// `(a − n·b) / b`。`n·b` とその差が `T` に収まること。
impl<T: Integer + Neg<Output = T>> Sub<T> for LazyRational<T> {
    type Output = Self;
    fn sub(self, rhs: T) -> Self {
        Self::from_raw(self.num - rhs * self.den, self.den)
    }
}

/// `(a·n) / b`。`a·n` が `T` に収まること。
impl<T: Integer + Neg<Output = T>> Mul<T> for LazyRational<T> {
    type Output = Self;
    fn mul(self, rhs: T) -> Self {
        Self::from_raw(self.num * rhs, self.den)
    }
}

/// `a / (b·n)`。`n < 0` なら符号を分子へ移す。`n == 0` なら panic。`b·n` が `T` に収まること。
impl<T: Integer + Neg<Output = T>> Div<T> for LazyRational<T> {
    type Output = Self;
    #[allow(clippy::suspicious_arithmetic_impl)]
    fn div(self, rhs: T) -> Self {
        Self::new(self.num, self.den * rhs)
    }
}

macro_rules! impl_lazy_assign {
    ($($trait:ident, $method:ident, $op:ident);*) => {
        $(
            impl<T: Integer + Neg<Output = T>> $trait for LazyRational<T> {
                fn $method(&mut self, rhs: Self) {
                    *self = (*self).$op(rhs);
                }
            }

            impl<T: Integer + Neg<Output = T>> $trait<T> for LazyRational<T> {
                fn $method(&mut self, rhs: T) {
                    *self = (*self).$op(rhs);
                }
            }
        )*
    };
}

impl_lazy_assign!(
    AddAssign, add_assign, add;
    SubAssign, sub_assign, sub;
    MulAssign, mul_assign, mul;
    DivAssign, div_assign, div
);

/// `a/b` と `c/d` を、交差積 `a·d == c·b` で比べる（`2/4 == 1/2`）。O(1) 時間。
impl<T: Integer + Neg<Output = T>> PartialEq for LazyRational<T> {
    fn eq(&self, other: &Self) -> bool {
        self.num * other.den == other.num * self.den
    }
}

impl<T: Integer + Neg<Output = T>> Eq for LazyRational<T> {}

/// `a/b` と `c/d` を、交差積 `a·d` と `c·b` で比べる。`|a|·d`・`|c|·b` が `T` に収まること。O(1) 時間。
impl<T: Integer + Neg<Output = T>> Ord for LazyRational<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.num * other.den).cmp(&(other.num * self.den))
    }
}

impl<T: Integer + Neg<Output = T>> PartialOrd for LazyRational<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// 保持している分子・分母を約分せずに `"n/d"` と出力する。
impl<T: fmt::Display> fmt::Display for LazyRational<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.num, self.den)
    }
}

impl<T: fmt::Debug> fmt::Debug for LazyRational<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}/{:?}", self.num, self.den)
    }
}

impl<T: Integer + Neg<Output = T>> Sum for LazyRational<T> {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::zero(), Add::add)
    }
}

impl<'a, T: Integer + Neg<Output = T>> Sum<&'a Self> for LazyRational<T> {
    fn sum<I: Iterator<Item = &'a Self>>(iter: I) -> Self {
        iter.copied().sum()
    }
}

impl<T: Integer + Neg<Output = T>> Product for LazyRational<T> {
    fn product<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::one(), Mul::mul)
    }
}

impl<'a, T: Integer + Neg<Output = T>> Product<&'a Self> for LazyRational<T> {
    fn product<I: Iterator<Item = &'a Self>>(iter: I) -> Self {
        iter.copied().product()
    }
}
