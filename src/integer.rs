use crate::{One, Zero};
use std::ops::{Add, Div, Mul, Rem, Sub};

/// 整数演算に必要な境界。条件を満たす型に自動で実装する。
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

/// 非負の最大公約数を返す。両方 0 なら 0。符号付きの最小値は対象外。
/// 時間計算量は O(log min(|a|, |b|))（片方が 0 なら O(1)）。
pub fn gcd<T: Integer>(mut a: T, mut b: T) -> T {
    while b != T::zero() {
        (a, b) = (b, a % b);
    }
    abs(a)
}

/// 非負の最小公倍数を返す。片方が 0 なら 0。符号付きの最小値は対象外。
/// 結果が収まらないときは乗算と同様にオーバーフローする。計算量は [`gcd`] と同じ。
pub fn lcm<T: Integer>(a: T, b: T) -> T {
    if a == T::zero() || b == T::zero() {
        T::zero()
    } else {
        abs(a) / gcd(a, b) * abs(b)
    }
}

/// 全要素の最大公約数。空なら 0。符号付きの最小値は対象外。O(n + log max) 時間。
pub fn gcd_all<T: Integer>(values: impl IntoIterator<Item = T>) -> T {
    values.into_iter().fold(T::zero(), gcd)
}

/// 先頭から [`lcm`] を n 回適用する。空なら 1。符号付きの最小値は対象外。
/// 途中の最小公倍数も型に収まる必要がある。
pub fn lcm_all<T: Integer>(values: impl IntoIterator<Item = T>) -> T {
    values.into_iter().fold(T::one(), lcm)
}

/// a / b を負の無限大方向に丸める。0 除算と符号付きの最小値 / -1 は panic。O(1) 時間。
pub fn floor_div<T: Integer>(a: T, b: T) -> T {
    let (q, r) = (a / b, a % b);
    if r != T::zero() && (r < T::zero()) != (b < T::zero()) {
        q - T::one()
    } else {
        q
    }
}

/// a / b を正の無限大方向に丸める。0 除算と符号付きの最小値 / -1 は panic。O(1) 時間。
pub fn ceil_div<T: Integer>(a: T, b: T) -> T {
    let (q, r) = (a / b, a % b);
    if r != T::zero() && (r < T::zero()) == (b < T::zero()) {
        q + T::one()
    } else {
        q
    }
}

/// 整数演算のメソッド形。
pub trait IntegerExt: Integer {
    /// [`gcd`] と同じ。
    fn gcd(self, other: Self) -> Self {
        gcd(self, other)
    }
    /// [`lcm`] と同じ。
    fn lcm(self, other: Self) -> Self {
        lcm(self, other)
    }
    /// [`floor_div`] と同じ。
    fn floor_div(self, other: Self) -> Self {
        floor_div(self, other)
    }
    /// [`ceil_div`] と同じ。
    fn ceil_div(self, other: Self) -> Self {
        ceil_div(self, other)
    }
}
impl<T: Integer> IntegerExt for T {}

/// 整数列の最大公約数と最小公倍数を求めるメソッド。
pub trait IntegerIteratorExt: Iterator
where
    Self::Item: Integer,
{
    /// [`gcd_all`] と同じ。
    fn gcd_all(self) -> Self::Item;
    /// [`lcm_all`] と同じ。
    fn lcm_all(self) -> Self::Item;
}
impl<I: Iterator> IntegerIteratorExt for I
where
    I::Item: Integer,
{
    fn gcd_all(self) -> Self::Item {
        gcd_all(self)
    }
    fn lcm_all(self) -> Self::Item {
        lcm_all(self)
    }
}
