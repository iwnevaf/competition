use crate::monoid::{Monoid, Multiplicative, One};

/// 底を固定して、いろいろな指数のべき乗を求める表。計算した二乗を保持して使い回す。
///
/// - 作る: [`new`](BinaryPower::new)（任意のモノイド）、[`new_mul`](BinaryPower::new_mul)（乗算）
/// - 求める: [`pow`](BinaryPower::pow)
///
/// 1 回だけ求めるなら [`binary_pow`]・[`binary_pow_mul`] を使う。
///
/// ```
/// use competition::BinaryPower;
/// let mut powers = BinaryPower::new_mul(3_u64);
/// assert_eq!(powers.pow(4), 81);
/// assert_eq!(powers.pow(0), 1);
/// ```
pub struct BinaryPower<M: Monoid> {
    squares: Vec<M::Value>,
    monoid: M,
}

impl<M: Monoid> BinaryPower<M> {
    /// 底を `base`、演算を `monoid` とする表を作る。演算はまだ行わない。
    ///
    /// 使っている間に、`monoid` の演算の文脈（法など）を変えてはならない。変わる場合は作り直す。
    pub fn new(base: M::Value, monoid: M) -> Self {
        Self {
            squares: vec![base],
            monoid,
        }
    }

    /// 底の `exponent` 乗、つまり底を `exponent` 個並べて演算した値を返す。0 乗は単位元を返す。
    ///
    /// 演算は `exponent` の二進数での桁数 `L` に対して O(L) 回で、計算済みの二乗は使い回す。可換でなくてよい。
    pub fn pow(&mut self, mut exponent: u64) -> M::Value {
        let mut result = self.monoid.identity();
        if exponent == 0 {
            return result;
        }

        let bits = exponent.ilog2() as usize + 1;
        while self.squares.len() < bits {
            let previous = &self.squares[self.squares.len() - 1];
            let square = self.monoid.op(previous, previous);
            self.squares.push(square);
        }

        for square in &self.squares[..bits] {
            if exponent & 1 == 1 {
                result = self.monoid.op(&result, square);
            }
            exponent >>= 1;
        }
        result
    }
}

impl<T: One + Clone + std::ops::Mul<Output = T>> BinaryPower<Multiplicative<T>> {
    /// 底を `base`、演算を乗算 `*` とする表を作る。`BinaryPower::new(base, Multiplicative::new())` と同じ。
    pub fn new_mul(base: T) -> Self {
        Self::new(base, Multiplicative::new())
    }
}

/// `base` の `exponent` 乗、つまり `base` を `exponent` 個並べて `monoid` で演算した値を返す。
///
/// 0 乗は単位元を返す。演算は O(log exponent) 回で、可換でなくてよい。
/// 演算が普通の乗算なら [`binary_pow_mul`]、同じ底で何度も求めるなら [`BinaryPower`] を使う。
///
/// ```
/// use competition::{Additive, binary_pow};
/// assert_eq!(binary_pow(3_i64, 4, Additive::new()), 12); // 3 + 3 + 3 + 3
/// ```
pub fn binary_pow<M: Monoid>(base: M::Value, exponent: u64, monoid: M) -> M::Value {
    BinaryPower::new(base, monoid).pow(exponent)
}

/// `base` の `exponent` 乗を、乗算 `*` で求めて返す。0 乗は 1 を返す。
///
/// 乗算は O(log exponent) 回。あふれたときの挙動は `T` の乗算に従う。余りを求めるなら [`Fp`](crate::Fp) を使う。
///
/// ```
/// use competition::{Fp, binary_pow_mul};
/// assert_eq!(binary_pow_mul(3_u64, 4), 81);
/// assert_eq!(binary_pow_mul(Fp::<7>::new(3), 4).value(), 4);
/// ```
pub fn binary_pow_mul<T: One + Clone + std::ops::Mul<Output = T>>(base: T, exponent: u64) -> T {
    binary_pow(base, exponent, Multiplicative::new())
}
