use crate::monoid::Monoid;
use crate::prime_field::Fp;
use std::marker::PhantomData;
use std::ops::{Add, Neg};

/// 演算が可換なモノイドの目印。メソッドはなく、自作の演算では `impl Commutative for 型 {}` と書く。
///
/// すべての値 `a`・`b` で `m.op(a, b) == m.op(b, a)` でなければならない。`FenwickTree` に渡す演算に必要。
pub trait Commutative: Monoid {}

/// すべての値に逆元があるモノイド。`PrefixSums` や、`FenwickTree` の区間の集約に渡す演算に必要。
///
/// 自作の演算では、[`Monoid`] に加えて逆元 `inv` を実装する。
pub trait Group: Monoid {
    /// `a` の逆元 `b` を返す。`a · b == e == b · a`（`·` は演算、`e` は単位元）。
    fn inv(&self, a: &Self::Value) -> Self::Value;
}

/// 加法の単位元を持つ型。組み込みの整数型・`Fp`・有理数に実装している。
pub trait Zero {
    /// 加法の単位元 `0` を返す。`i64::zero()` と書くには `use competition::Zero;` が要る。すべての値 `a` で `0 + a == a == a + 0`。
    fn zero() -> Self;
}

/// 最小値と最大値のある型。組み込みの整数型に実装している。[`Min`]・[`Max`] の単位元に使う。
pub trait Bounded {
    /// 型の最小値。すべての値 `a` で `MIN <= a`。
    const MIN: Self;
    /// 型の最大値。すべての値 `a` で `a <= MAX`。
    const MAX: Self;
}

macro_rules! impl_integer {
    ($($t:ty),*) => {
        $(
            impl Zero for $t {
                /// 加法の単位元 `0` を返す。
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
    /// 加法の単位元 `Fp::ZERO` を返す。
    fn zero() -> Self {
        Self::ZERO
    }
}

macro_rules! define_operation {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        pub struct $name<T>(PhantomData<fn() -> T>);

        impl<T> $name<T> {
            /// この演算を表す値を作る。データ構造の構築時に渡す。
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
    /// 和のモノイド。演算は `a + b`、単位元は `0`、逆元は `-a`。`Additive::<i64>::new()` と書いて作る。
    ///
    /// 組み込みの整数型・`Fp`・有理数で使える。符号なし整数には逆元がない。符号付き整数の最小値の逆元は使わない。
    /// 浮動小数点数は対象外。あふれたときの挙動は `T` の加算に従う。
    ///
    /// `m.op(&a, &b)`・`m.identity()` を直接呼ぶには `use competition::Monoid;` が要る。
    ///
    /// ```
    /// use competition::{Additive, SegmentTree};
    /// let a = SegmentTree::new([3_i64, 1, 4], Additive::new());
    /// assert_eq!(a.fold(0..2), 4);
    /// ```
    Additive
);

define_operation!(
    /// 最小値のモノイド。演算は `min(a, b)`、単位元は型の最大値。`Min::<i64>::new()` と書いて作る。
    ///
    /// 大小が等しくても区別できる値では、左の値を返す。
    ///
    /// `m.op(&a, &b)`・`m.identity()` を直接呼ぶには `use competition::Monoid;` が要る。
    ///
    /// ```
    /// use competition::{Min, SegmentTree};
    /// let a = SegmentTree::new([3_i64, 1, 4], Min::new());
    /// assert_eq!(a.fold(0..2), 1);
    /// ```
    Min
);

define_operation!(
    /// 最大値のモノイド。演算は `max(a, b)`、単位元は型の最小値。`Max::<i64>::new()` と書いて作る。
    ///
    /// 大小が等しくても区別できる値では、右の値を返す。
    ///
    /// `m.op(&a, &b)`・`m.identity()` を直接呼ぶには `use competition::Monoid;` が要る。
    ///
    /// ```
    /// use competition::{Max, SegmentTree};
    /// let a = SegmentTree::new([3_i64, 1, 4], Max::new());
    /// assert_eq!(a.fold(0..2), 3);
    /// ```
    Max
);

impl<T: Zero + Clone + Add<Output = T>> Monoid for Additive<T> {
    type Value = T;

    /// 和の単位元 `0` を返す。
    fn identity(&self) -> T {
        T::zero()
    }

    /// 和 `a + b` を返す。
    fn op(&self, a: &T, b: &T) -> T {
        a.clone() + b.clone()
    }
}

impl<T: Zero + Clone + Add<Output = T>> Commutative for Additive<T> {}

impl<T: Zero + Clone + Add<Output = T> + Neg<Output = T>> Group for Additive<T> {
    /// `a` の逆元 `-a` を返す。符号付き整数の最小値は渡さない。
    fn inv(&self, a: &T) -> T {
        -a.clone()
    }
}

impl<T: Bounded + Ord + Clone> Monoid for Min<T> {
    type Value = T;

    /// 最小値の単位元（型の最大値）を返す。
    fn identity(&self) -> T {
        T::MAX
    }

    /// 小さい方を返す。等しければ `a`。
    fn op(&self, a: &T, b: &T) -> T {
        std::cmp::min(a.clone(), b.clone())
    }
}

impl<T: Bounded + Ord + Clone> Commutative for Min<T> {}

impl<T: Bounded + Ord + Clone> Monoid for Max<T> {
    type Value = T;

    /// 最大値の単位元（型の最小値）を返す。
    fn identity(&self) -> T {
        T::MIN
    }

    /// 大きい方を返す。等しければ `b`。
    fn op(&self, a: &T, b: &T) -> T {
        std::cmp::max(a.clone(), b.clone())
    }
}

impl<T: Bounded + Ord + Clone> Commutative for Max<T> {}
