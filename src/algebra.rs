use crate::monoid::Monoid;
use crate::prime_field::Fp;
use std::marker::PhantomData;
use std::ops::{Add, Neg};

/// 演算 `op` が可換であることを表す目印。メソッドはない。
///
/// モノイドの値 `m` と有効な値 `a`・`b` について、`m.op(a, b) == m.op(b, a)` を満たさなければならない。
pub trait Commutative: Monoid {}

/// 各値が逆元を持つモノイド。
///
/// モノイドの値 `m` と有効な値 `a` について、
/// `m.op(a, &m.inv(a)) == m.identity() == m.op(&m.inv(a), a)` を満たさなければならない。
/// `inv` の結果も有効な値になる。
pub trait Group: Monoid {
    /// `a` の逆元を返す。
    fn inv(&self, a: &Self::Value) -> Self::Value;
}

/// 加法単位元を返す。
///
/// `Add` が結合的な型に対して実装する。すべての値 `a` について `zero() + a == a == a + zero()`。
pub trait Zero {
    /// 加法単位元。
    fn zero() -> Self;
}

/// 型の最小値と最大値。
///
/// `Ord` を持つ型では、すべての値 `a` について `MIN <= a <= MAX`。
pub trait Bounded {
    /// 最小値。
    const MIN: Self;
    /// 最大値。
    const MAX: Self;
}

macro_rules! impl_integer {
    ($($t:ty),*) => {
        $(
            impl Zero for $t {
                fn zero() -> Self {
                    0
                }
            }

            impl Bounded for $t {
                const MIN: Self = <$t>::MIN;
                const MAX: Self = <$t>::MAX;
            }
        )*
    };
}

impl_integer!(
    i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize
);

impl<const P: u32> Zero for Fp<P> {
    fn zero() -> Self {
        Self::ZERO
    }
}

macro_rules! define_operation {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        pub struct $name<T>(PhantomData<fn() -> T>);

        impl<T> $name<T> {
            /// モノイドを作る。
            pub const fn new() -> Self {
                Self(PhantomData)
            }
        }

        impl<T> Default for $name<T> {
            fn default() -> Self {
                Self::new()
            }
        }

        impl<T> Clone for $name<T> {
            fn clone(&self) -> Self {
                *self
            }
        }

        impl<T> Copy for $name<T> {}

        impl<T> std::fmt::Debug for $name<T> {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(stringify!($name))
            }
        }
    };
}

define_operation!(
    /// `T` の加算 `Add` を演算、[`Zero::zero`] を単位元とするモノイド。サイズは 0。
    ///
    /// `Neg` を持つ `T` では逆元を `-a` とする [`Group`] にもなる。
    /// オーバーフロー時の挙動は `T` の演算に従う。符号付き整数の最小値の逆元は `Neg` と同じくオーバーフローし、契約の範囲外とする。
    /// 浮動小数点数は対象外。
    Additive
);

define_operation!(
    /// 最小値を取る演算と、単位元 [`Bounded::MAX`] のモノイド。サイズは 0。
    ///
    /// 同値で区別できる値を比べたときは `std::cmp::min` と同じく左の引数を返す。
    Min
);

define_operation!(
    /// 最大値を取る演算と、単位元 [`Bounded::MIN`] のモノイド。サイズは 0。
    ///
    /// 同値で区別できる値を比べたときは `std::cmp::max` と同じく右の引数を返す。
    Max
);

impl<T: Zero + Clone + Add<Output = T>> Monoid for Additive<T> {
    type Value = T;

    fn identity(&self) -> T {
        T::zero()
    }

    fn op(&self, a: &T, b: &T) -> T {
        a.clone() + b.clone()
    }
}

impl<T: Zero + Clone + Add<Output = T>> Commutative for Additive<T> {}

impl<T: Zero + Clone + Add<Output = T> + Neg<Output = T>> Group for Additive<T> {
    fn inv(&self, a: &T) -> T {
        -a.clone()
    }
}

impl<T: Bounded + Ord + Clone> Monoid for Min<T> {
    type Value = T;

    fn identity(&self) -> T {
        T::MAX
    }

    fn op(&self, a: &T, b: &T) -> T {
        std::cmp::min(a.clone(), b.clone())
    }
}

impl<T: Bounded + Ord + Clone> Commutative for Min<T> {}

impl<T: Bounded + Ord + Clone> Monoid for Max<T> {
    type Value = T;

    fn identity(&self) -> T {
        T::MIN
    }

    fn op(&self, a: &T, b: &T) -> T {
        std::cmp::max(a.clone(), b.clone())
    }
}

impl<T: Bounded + Ord + Clone> Commutative for Max<T> {}
