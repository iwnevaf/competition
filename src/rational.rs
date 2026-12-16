use crate::{Integer, One, Zero, ceil_div, floor_div, gcd};
use std::cmp::Ordering;
use std::fmt;
use std::iter::{Product, Sum};
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

/// 既約で分母が正の形に、常に正規化した有理数。0 は 0/1。
///
/// `T` は符号付きのプリミティブ整数型。分子・分母と演算の結果に `T::MIN` が現れる入力は対象外。
/// 演算の途中の値が `T` に収まらないときの挙動は `T` の演算に従う（debug は panic）。
/// 収まる条件はメソッドごとに記す。
///
/// 生成と四則は `O(log)`（`gcd` を使う）、右辺が `T` の加減算は `O(1)`、
/// 比較は連分数展開で `O(log min(b, d))`（`b`・`d` は分母）で、どの値でも桁あふれしない。
/// 表現が一意なので、`Eq`・`Hash` はフィールドの比較になる。
///
/// # Panics
///
/// 分母が 0 の `new`、0 による `/`・`/=`（右辺が `Rational<T>` でも `T` でも）、0 の `recip`。
/// release ビルドでも panic する。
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

    /// `num / den` を既約にして作る。`den == 0` で panic。O(log min(|num|, |den|)) 時間。
    pub fn new(num: T, den: T) -> Self {
        Self::checked_new(num, den).expect("有理数の分母が 0")
    }

    /// `num / den` を既約にして作る。`den == 0` なら `None`。O(log min(|num|, |den|)) 時間。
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

    /// `n / 1`。O(1) 時間。
    pub fn from_integer(n: T) -> Self {
        Self::from_reduced(n, T::one())
    }

    /// 既約の分子。O(1) 時間。
    pub fn numer(self) -> T {
        self.num
    }

    /// 既約の分母。常に正。O(1) 時間。
    pub fn denom(self) -> T {
        self.den
    }

    /// ⌊self⌋。O(1) 時間。
    pub fn floor(self) -> T {
        floor_div(self.num, self.den)
    }

    /// ⌈self⌉。O(1) 時間。
    pub fn ceil(self) -> T {
        ceil_div(self.num, self.den)
    }

    /// 逆数。0 で panic。O(1) 時間。
    pub fn recip(self) -> Self {
        let zero = T::zero();
        assert!(self.num != zero, "0 の逆数は存在しない");
        if self.num < zero {
            Self::from_reduced(-self.den, -self.num)
        } else {
            Self::from_reduced(self.den, self.num)
        }
    }

    /// 絶対値。O(1) 時間。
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
    fn zero() -> Self {
        Self::from_integer(T::zero())
    }
}

impl<T: Integer + Neg<Output = T>> One for Rational<T> {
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

/// Knuth の方法。途中の値 `a·(d/g)`・`c·(b/g)`・その和と、結果の分母が `T` に収まること。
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
