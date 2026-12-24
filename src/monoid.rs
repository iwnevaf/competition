/// データ構造や `binary_pow` に渡す演算。値の型・結合的な二項演算・単位元の組を表す。
///
/// 自作の演算は、新しい型にこのトレイトを実装して表す。行列の一辺のように実行時に決まる値は、フィールドに持たせる。
/// `m` と値 `a`・`b`・`c` について、次を満たすように実装する。可換でなくてよい。
///
/// - 結合則: `m.op(&m.op(a, b), c) == m.op(a, &m.op(b, c))`
/// - 単位元: `m.op(&m.identity(), a) == a == m.op(a, &m.identity())`
///
/// 和・最小値・最大値・積には、用意済みの [`Additive`](crate::Additive)・[`Min`](crate::Min)・[`Max`](crate::Max)・[`Multiplicative`] を使う。
///
/// ```
/// use competition::{Monoid, SegmentTree};
///
/// struct Concat; // 文字列の連結
///
/// impl Monoid for Concat {
///     type Value = String;
///     fn identity(&self) -> String {
///         String::new()
///     }
///     fn op(&self, a: &String, b: &String) -> String {
///         format!("{a}{b}")
///     }
/// }
///
/// let a = SegmentTree::new(["x", "y", "z"].map(String::from), Concat);
/// assert_eq!(a.fold(1..), "yz");
/// ```
pub trait Monoid {
    /// 演算の対象となる値の型。`identity` と `op` が返す値はこの型の有効な値にする。
    type Value;

    /// 単位元 `e` を返す。すべての値 `a` で `e · a == a == a · e`（`·` は [`op`](Monoid::op)）。
    fn identity(&self) -> Self::Value;

    /// `a` を左、`b` を右に置いて演算した値 `a · b` を返す。
    fn op(&self, a: &Self::Value, b: &Self::Value) -> Self::Value;
}

/// 乗法の単位元を持つ型。組み込みの整数型・`Fp`・有理数に実装している。
pub trait One {
    /// 乗法の単位元 `1` を返す。`i64::one()` と書くには `use competition::One;` が要る。すべての値 `a` で `1 * a == a == a * 1`。
    fn one() -> Self;
}

macro_rules! impl_one {
    ($($t:ty),*) => {
        $(
            impl One for $t {
                /// 乗法の単位元 `1` を返す。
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

/// 積のモノイド。演算は `a * b`、単位元は [`One::one`]。`Multiplicative::<i64>::new()` と書いて作る。
///
/// `T` の乗算は結合的であるとする。あふれたときの挙動は `T` の乗算に従う。可換とはみなさないので、`FenwickTree` には渡せない。
///
/// `m.op(&a, &b)`・`m.identity()` を直接呼ぶには `use competition::Monoid;` が要る。
///
/// ```
/// use competition::{Multiplicative, SegmentTree};
/// let a = SegmentTree::new([2, 3, 5], Multiplicative::new());
/// assert_eq!(a.fold(1..3), 15);
/// ```
pub struct Multiplicative<T>(std::marker::PhantomData<fn() -> T>);

impl<T> Multiplicative<T> {
    /// 積のモノイドを作る。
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

    /// 積の単位元 `T::one()` を返す。
    fn identity(&self) -> T {
        T::one()
    }

    /// 積 `a * b` を返す。
    fn op(&self, a: &T, b: &T) -> T {
        a.clone() * b.clone()
    }
}
