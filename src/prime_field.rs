use crate::binary_power::binary_pow_mul;
use crate::monoid::One;
use std::fmt;
use std::iter::{Product, Sum};
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};
use std::str::FromStr;

/// `p` が素数なら `true` を返す。`O(√p)`。
const fn is_prime(p: u32) -> bool {
    if p < 2 {
        return false;
    }
    let mut divisor = 2;
    while divisor <= p / divisor {
        if p.is_multiple_of(divisor) {
            return false;
        }
        divisor += 1;
    }
    true
}

/// 素数 `P` で割った余りの値。`type Mint = Fp<998244353>;` のように別名を付けて使う。
///
/// `0 <= x < P` の整数を 1 つ持ち、四則演算の結果もいつも `P` で割った余りになる。
/// `P` は `2^31` 未満の素数とする。満たさない `P` で値を作ると、`cargo build` でコンパイルエラーになる。
///
/// | 操作 | 意味 |
/// |---|---|
/// | `Mint::new(v)` | 整数 `v` を `P` で割った余り（負の値でも 0 以上） |
/// | `x.value()` | 余り `0 <= x < P` を `u32` で返す |
/// | `x + y`・`x - y`・`x * y` | 和・差・積。O(1) |
/// | `x / y`・`x.inv()` | 商・逆元。O(log P)。0 で割るとパニックする |
/// | `Mint::ZERO`・`Mint::ONE`・`Mint::MODULUS` | 0・1・`P` |
///
/// `+=` などの複合代入、`usize`・`isize` との演算、`iter.sum::<Mint>()`・`iter.product::<Mint>()` も使える。
/// 整数リテラルには `x * 2usize` のように型を付ける（`x * 2` はコンパイルできない）。
/// 他の整数型は `Mint::new(v)` で直してから演算する。
/// 累乗は [`binary_pow_mul(x, e)`](fn@crate::binary_pow_mul)。文字列は `s.parse::<Mint>()` で読める。
/// `<` などは余りの大小で比べる。
///
/// ```
/// use competition::{Fp, binary_pow_mul};
/// type Mint = Fp<998244353>;
/// let x = Mint::new(-1);
/// assert_eq!(x.value(), 998244352);
/// assert_eq!(x + 2usize, Mint::ONE);
/// assert_eq!(Mint::new(1) / Mint::new(2) * Mint::new(2), Mint::ONE);
/// assert_eq!(binary_pow_mul(Mint::new(2), 10).value(), 1024);
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Fp<const P: u32>(u32);

impl<const P: u32> Fp<P> {
    const CHECK: () = assert!(
        P < 1 << 31 && is_prime(P),
        "P must be a prime less than 2^31"
    );

    /// 法 `P`。
    pub const MODULUS: u32 = {
        let () = Self::CHECK;
        P
    };

    /// 0（加法の単位元）。
    pub const ZERO: Self = Self::from_reduced(0);

    /// 1（乗法の単位元）。
    pub const ONE: Self = Self::from_reduced(1);

    /// `0 <= value < P` の値から作る。
    const fn from_reduced(value: u32) -> Self {
        let () = Self::CHECK;
        Self(value)
    }

    /// 整数 `value` を `P` で割った余りの値を作る。負の値でも `0 <= x < P` になる。O(1)。
    ///
    /// どの整数型でも、どの値でも正しい。`Mint::from(value)` と同じ。
    pub fn new<T>(value: T) -> Self
    where
        Self: From<T>,
    {
        Self::from(value)
    }

    /// `P` で割った余り `0 <= x < P` を整数で返す。O(1)。
    pub const fn value(self) -> u32 {
        self.0
    }

    /// `self * y == 1` となる `y` を `Some` で返す。`self` が 0 なら `None`。O(log P)。
    pub fn checked_inv(self) -> Option<Self> {
        if self.0 == 0 {
            return None;
        }
        let (mut a, mut b) = (i64::from(self.0), i64::from(P));
        let (mut u, mut v) = (1_i64, 0_i64);
        while b != 0 {
            let quotient = a / b;
            (a, b) = (b, a - quotient * b);
            (u, v) = (v, u - quotient * v);
        }
        debug_assert_eq!(a, 1);
        Some(Self::from_reduced(u.rem_euclid(i64::from(P)) as u32))
    }

    /// `self * y == 1` となる `y`（逆元）を返す。O(log P)。
    ///
    /// # Panics
    ///
    /// `self` が 0 のとき。
    pub fn inv(self) -> Self {
        self.checked_inv()
            .expect("the multiplicative inverse of zero does not exist")
    }

    /// `self * y == 1` となる `y` を `self^(P-2)` で求めて返す。値は [`inv`](Self::inv) と同じ。O(log P)。
    ///
    /// 通常は `inv` を使う。
    ///
    /// # Panics
    ///
    /// `self` が 0 のとき。
    pub fn inv_fermat(self) -> Self {
        assert!(
            self.0 != 0,
            "the multiplicative inverse of zero does not exist"
        );
        binary_pow_mul(self, u64::from(P - 2))
    }
}

macro_rules! impl_from_unsigned {
    ($($t:ty),*) => {
        $(
            impl<const P: u32> From<$t> for Fp<P> {
                fn from(value: $t) -> Self {
                    Self::from_reduced((value as u128 % u128::from(P)) as u32)
                }
            }
        )*
    };
}

macro_rules! impl_from_signed {
    ($($t:ty),*) => {
        $(
            impl<const P: u32> From<$t> for Fp<P> {
                fn from(value: $t) -> Self {
                    Self::from_reduced((value as i128).rem_euclid(i128::from(P)) as u32)
                }
            }
        )*
    };
}

impl_from_unsigned!(u8, u16, u32, u64, u128, usize);
impl_from_signed!(i8, i16, i32, i64, i128, isize);

impl<const P: u32> Default for Fp<P> {
    fn default() -> Self {
        Self::ZERO
    }
}

impl<const P: u32> One for Fp<P> {
    /// 乗法の単位元 `Fp::ONE` を返す。
    fn one() -> Self {
        Self::ONE
    }
}

impl<const P: u32> fmt::Display for Fp<P> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

impl<const P: u32> fmt::Debug for Fp<P> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.0, f)
    }
}

/// [`Fp`] の文字列からの変換に失敗したことを表す。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseFpError(());

impl fmt::Display for ParseFpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("invalid integer literal for Fp")
    }
}

impl std::error::Error for ParseFpError {}

impl<const P: u32> FromStr for Fp<P> {
    type Err = ParseFpError;

    /// 10 進数の文字列 `s` が表す整数を `P` で割った余りを返す。O(桁数)。
    ///
    /// 省略できる符号（`+`・`-`）と 1 桁以上の数字とし、桁数に上限はない。それ以外の書式なら `Err`。
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (negative, digits) = match s.as_bytes().first() {
            Some(b'-') => (true, &s[1..]),
            Some(b'+') => (false, &s[1..]),
            _ => (false, s),
        };
        if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return Err(ParseFpError(()));
        }
        let value = digits
            .bytes()
            .fold(0, |acc, b| (acc * 10 + u64::from(b - b'0')) % u64::from(P));
        let value = Self::from_reduced(value as u32);
        Ok(if negative { -value } else { value })
    }
}

impl<const P: u32> Add for Fp<P> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        let sum = self.0 + rhs.0;
        Self(if sum >= P { sum - P } else { sum })
    }
}

impl<const P: u32> Sub for Fp<P> {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Self(if self.0 >= rhs.0 {
            self.0 - rhs.0
        } else {
            self.0 + P - rhs.0
        })
    }
}

impl<const P: u32> Mul for Fp<P> {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        Self((u64::from(self.0) * u64::from(rhs.0) % u64::from(P)) as u32)
    }
}

impl<const P: u32> Div for Fp<P> {
    type Output = Self;

    /// `z * rhs == self` となる `z` を返す。O(log P)。
    ///
    /// # Panics
    ///
    /// `rhs` が 0 のとき。
    fn div(self, rhs: Self) -> Self {
        self.mul(rhs.inv())
    }
}

impl<const P: u32> Neg for Fp<P> {
    type Output = Self;

    fn neg(self) -> Self {
        Self::ZERO - self
    }
}

macro_rules! impl_assign {
    ($($trait:ident, $method:ident, $op:ident);*) => {
        $(
            impl<const P: u32> $trait for Fp<P> {
                fn $method(&mut self, rhs: Self) {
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

/// `usize`・`isize` との演算。整数は `Fp::from` で写してから演算する。
macro_rules! impl_integer_ops {
    ($($t:ty),*) => {
        $(
            impl_integer_ops!(@op $t, Add, add, AddAssign, add_assign);
            impl_integer_ops!(@op $t, Sub, sub, SubAssign, sub_assign);
            impl_integer_ops!(@op $t, Mul, mul, MulAssign, mul_assign);
            impl_integer_ops!(@op $t, Div, div, DivAssign, div_assign);
        )*
    };
    (@op $t:ty, $trait:ident, $method:ident, $assign_trait:ident, $assign_method:ident) => {
        impl<const P: u32> $trait<$t> for Fp<P> {
            type Output = Self;

            fn $method(self, rhs: $t) -> Self {
                self.$method(Self::from(rhs))
            }
        }

        impl<const P: u32> $trait<Fp<P>> for $t {
            type Output = Fp<P>;

            fn $method(self, rhs: Fp<P>) -> Fp<P> {
                Fp::from(self).$method(rhs)
            }
        }

        impl<const P: u32> $assign_trait<$t> for Fp<P> {
            fn $assign_method(&mut self, rhs: $t) {
                *self = (*self).$method(Self::from(rhs));
            }
        }
    };
}

impl_integer_ops!(usize, isize);

impl<const P: u32> Sum for Fp<P> {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::ZERO, Add::add)
    }
}

impl<'a, const P: u32> Sum<&'a Self> for Fp<P> {
    fn sum<I: Iterator<Item = &'a Self>>(iter: I) -> Self {
        iter.copied().sum()
    }
}

impl<const P: u32> Product for Fp<P> {
    fn product<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::ONE, Mul::mul)
    }
}

impl<'a, const P: u32> Product<&'a Self> for Fp<P> {
    fn product<I: Iterator<Item = &'a Self>>(iter: I) -> Self {
        iter.copied().product()
    }
}
