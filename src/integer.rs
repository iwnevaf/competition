use crate::{One, Zero};
use std::ops::{Add, Div, Mul, Rem, Sub};

/// [`gcd`] などを使える整数の型。組み込みの整数型すべてが当てはまり、個別に実装する必要はない。
pub trait Integer:
    Copy
    + Ord
    + Zero
    + One
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Rem<Output = Self>
{
}
impl<T> Integer for T where
    T: Copy
        + Ord
        + Zero
        + One
        + Add<Output = T>
        + Sub<Output = T>
        + Mul<Output = T>
        + Div<Output = T>
        + Rem<Output = T>
{
}

fn abs<T: Integer>(x: T) -> T {
    if x < T::zero() { T::zero() - x } else { x }
}

/// `a` と `b` の最大公約数（0 以上）を返す。`gcd(a, 0)` は `|a|`、`gcd(0, 0)` は 0。
///
/// 符号付き整数の最小値は渡さない。O(log min(|a|, |b|))。
///
/// ```
/// use competition::gcd;
/// assert_eq!(gcd(12, -18), 6);
/// ```
pub fn gcd<T: Integer>(mut a: T, mut b: T) -> T {
    while b != T::zero() {
        (a, b) = (b, a % b);
    }
    abs(a)
}

/// `a` と `b` の最小公倍数（0 以上）を返す。どちらかが 0 なら 0。
///
/// 符号付き整数の最小値は渡さない。結果が型に収まれば途中もあふれず、収まらないときの挙動は乗算と同じ。計算量は `gcd` と同じ。
///
/// ```
/// use competition::lcm;
/// assert_eq!(lcm(4, 6), 12);
/// ```
pub fn lcm<T: Integer>(a: T, b: T) -> T {
    if a == T::zero() || b == T::zero() {
        T::zero()
    } else {
        abs(a) / gcd(a, b) * abs(b)
    }
}

/// `values` の全要素の最大公約数（0 以上）を返す。空なら 0。
///
/// 符号付き整数の最小値は渡さない。要素数を `n` として O(n + log max)。
///
/// ```
/// use competition::gcd_all;
/// assert_eq!(gcd_all([12, 18, 8]), 2);
/// ```
pub fn gcd_all<T: Integer>(values: impl IntoIterator<Item = T>) -> T {
    values.into_iter().fold(T::zero(), gcd)
}

/// `values` の全要素の最小公倍数（0 以上）を返す。空なら 1、0 を含めば 0。
///
/// 符号付き整数の最小値は渡さない。先頭からの途中の最小公倍数も、型に収まる必要がある。
/// 要素数を `n` として、`lcm` を `n` 回呼ぶ時間がかかる。
///
/// ```
/// use competition::lcm_all;
/// assert_eq!(lcm_all([4, 6, 10]), 60);
/// ```
pub fn lcm_all<T: Integer>(values: impl IntoIterator<Item = T>) -> T {
    values.into_iter().fold(T::one(), lcm)
}

/// `a / b` を切り捨てた値 `⌊a / b⌋` を返す。負の数でも、負の無限大の方向へ丸める。
///
/// `b` が 0 のときと、符号付き整数の最小値を -1 で割ったときはパニックする。O(1)。
///
/// ```
/// use competition::floor_div;
/// assert_eq!(floor_div(-7, 2), -4); // (-7) / 2 は -3
/// ```
pub fn floor_div<T: Integer>(a: T, b: T) -> T {
    let (q, r) = (a / b, a % b);
    if r != T::zero() && (r < T::zero()) != (b < T::zero()) {
        q - T::one()
    } else {
        q
    }
}

/// `a / b` を切り上げた値 `⌈a / b⌉` を返す。負の数でも、正の無限大の方向へ丸める。
///
/// `b` が 0 のときと、符号付き整数の最小値を -1 で割ったときはパニックする。O(1)。
///
/// ```
/// use competition::ceil_div;
/// assert_eq!(ceil_div(7, 2), 4);
/// assert_eq!(ceil_div(-7, 2), -3);
/// ```
pub fn ceil_div<T: Integer>(a: T, b: T) -> T {
    let (q, r) = (a / b, a % b);
    if r != T::zero() && (r < T::zero()) == (b < T::zero()) {
        q + T::one()
    } else {
        q
    }
}

/// `a.gcd(b)`・`a.lcm(b)`・`a.floor_div(b)`・`a.ceil_div(b)` を呼べるようにするトレイト。
pub trait IntegerExt: Integer {
    /// `self` と `other` の最大公約数（0 以上）を返す。`x.gcd(0)` は `|x|`、`0.gcd(0)` は 0。
    ///
    /// 符号付き整数の最小値は渡さない。O(log min(|self|, |other|))。
    fn gcd(self, other: Self) -> Self {
        gcd(self, other)
    }
    /// `self` と `other` の最小公倍数（0 以上）を返す。どちらかが 0 なら 0。
    ///
    /// 符号付き整数の最小値は渡さない。結果が型に収まれば途中もあふれず、収まらないときの挙動は乗算と同じ。計算量は `gcd` と同じ。
    fn lcm(self, other: Self) -> Self {
        lcm(self, other)
    }
    /// `self / other` を切り捨てた値 `⌊self / other⌋` を返す。負の数でも、負の無限大の方向へ丸める。
    ///
    /// `other` が 0 のときと、符号付き整数の最小値を -1 で割ったときはパニックする。O(1)。
    fn floor_div(self, other: Self) -> Self {
        floor_div(self, other)
    }
    /// `self / other` を切り上げた値 `⌈self / other⌉` を返す。負の数でも、正の無限大の方向へ丸める。
    ///
    /// `other` が 0 のときと、符号付き整数の最小値を -1 で割ったときはパニックする。O(1)。
    fn ceil_div(self, other: Self) -> Self {
        ceil_div(self, other)
    }
}
impl<T: Integer> IntegerExt for T {}

/// イテレータから `v.iter().copied().gcd_all()`・`.lcm_all()` を呼べるようにするトレイト。
pub trait IntegerIteratorExt: Iterator
where
    Self::Item: Integer,
{
    /// イテレータの全要素の最大公約数（0 以上）を返す。空なら 0。
    ///
    /// 符号付き整数の最小値は渡さない。要素数を `n` として O(n + log max)。
    ///
    /// ```
    /// use competition::IntegerIteratorExt;
    /// assert_eq!([12, 18, 8].iter().copied().gcd_all(), 2);
    /// ```
    fn gcd_all(self) -> Self::Item;
    /// イテレータの全要素の最小公倍数（0 以上）を返す。空なら 1、0 を含めば 0。
    ///
    /// 符号付き整数の最小値は渡さない。先頭からの途中の最小公倍数も、型に収まる必要がある。
    /// 要素数を `n` として、`lcm` を `n` 回呼ぶ時間がかかる。
    ///
    /// ```
    /// use competition::IntegerIteratorExt;
    /// assert_eq!([4, 6, 10].iter().copied().lcm_all(), 60);
    /// ```
    fn lcm_all(self) -> Self::Item;
}
impl<I: Iterator> IntegerIteratorExt for I
where
    I::Item: Integer,
{
    /// イテレータの全要素の最大公約数（0 以上）を返す。空なら 0。
    ///
    /// 符号付き整数の最小値は渡さない。要素数を `n` として O(n + log max)。
    fn gcd_all(self) -> Self::Item {
        gcd_all(self)
    }
    /// イテレータの全要素の最小公倍数（0 以上）を返す。空なら 1、0 を含めば 0。
    ///
    /// 符号付き整数の最小値は渡さない。先頭からの途中の最小公倍数も、型に収まる必要がある。
    /// 要素数を `n` として、`lcm` を `n` 回呼ぶ時間がかかる。
    fn lcm_all(self) -> Self::Item {
        lcm_all(self)
    }
}
