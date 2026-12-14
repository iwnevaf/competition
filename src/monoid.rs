/// 値の型と結合的な二項演算、その単位元の組。
///
/// 演算や単位元が実行時の文脈（行列の一辺など）を必要とする場合は、実装する型の値に持たせる。
/// モノイドの値 `m` について、`Value` のうち `m` の文脈で有効な値（行列なら要素数が一辺の 2 乗のもの）を有効な値と呼ぶ。
/// 引数に渡せるのは有効な値だけで、`identity` と `op` は有効な値を返す。
/// `m` と有効な値 `a`・`b`・`c` について、次を満たさなければならない。可換性は仮定しない。
///
/// - 結合則: `m.op(&m.op(a, b), c) == m.op(a, &m.op(b, c))`
/// - 左右単位元: `m.op(&m.identity(), a) == a == m.op(a, &m.identity())`
pub trait Monoid {
    /// 演算の対象となる値の型。
    type Value;

    /// 左右の単位元を返す。
    fn identity(&self) -> Self::Value;

    /// `a` と `b` をこの順に演算した値を返す。
    fn op(&self, a: &Self::Value, b: &Self::Value) -> Self::Value;
}

/// 乗法単位元を返す。
pub trait One {
    /// 乗法単位元。
    fn one() -> Self;
}

macro_rules! impl_one {
    ($($t:ty),*) => {
        $(
            impl One for $t {
                fn one() -> Self {
                    1
                }
            }
        )*
    };
}

impl_one!(
    i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize
);

/// `T` の乗算 `Mul` を演算、[`One::one`] を単位元とするモノイド。サイズは 0。
///
/// `op` は両辺を複製して乗算する。乗算が結合的で `T::one()` が左右の単位元であることを前提とする。
/// オーバーフロー時の挙動は `T` の乗算に従う。
pub struct Multiplicative<T>(std::marker::PhantomData<fn() -> T>);

impl<T> Multiplicative<T> {
    /// モノイドを作る。
    pub const fn new() -> Self {
        Self(std::marker::PhantomData)
    }
}

impl<T> Default for Multiplicative<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Clone for Multiplicative<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Multiplicative<T> {}

impl<T> std::fmt::Debug for Multiplicative<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Multiplicative")
    }
}

impl<T: One + Clone + std::ops::Mul<Output = T>> Monoid for Multiplicative<T> {
    type Value = T;

    fn identity(&self) -> T {
        T::one()
    }

    fn op(&self, a: &T, b: &T) -> T {
        a.clone() * b.clone()
    }
}
