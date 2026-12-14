use crate::monoid::{Monoid, Multiplicative, One};

/// 固定した底のべき乗をモノイドの演算で求める。二乗した値は必要な分だけ保持して再利用する。
pub struct BinaryPower<M: Monoid> {
    squares: Vec<M::Value>,
    monoid: M,
}

impl<M: Monoid> BinaryPower<M> {
    /// 底 `base` とモノイド `monoid` を保持する。構築時に演算は行わない。
    ///
    /// `base` は `monoid` の文脈で有効な値でなければならない。二乗した値を再利用するため、
    /// このインスタンスを使う間は単位元と演算の結果を決める文脈（法など）を変えてはならない。
    /// 文脈が変わる場合は新しい `BinaryPower` を作る。
    pub fn new(base: M::Value, monoid: M) -> Self {
        Self {
            squares: vec![base],
            monoid,
        }
    }

    /// 底の `exponent` 乗を返す。指数が 0 なら演算せず単位元を返す。
    ///
    /// 指数のビット長を `L` とすると、未計算の二乗を最大 `L - 1` 回行い、
    /// さらに立っているビットごとに 1 回演算する。底を含め最大 64 要素を保持する。
    /// 単位元は呼び出しごとに 1 回作る。演算は左から順に適用するため、可換でなくてよい。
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
    /// 乗算 `Mul` と単位元 [`One::one`] で `BinaryPower::new(base, Multiplicative::new())` を作る。
    pub fn new_mul(base: T) -> Self {
        Self::new(base, Multiplicative::new())
    }
}

/// モノイド `monoid` の演算で `base` の `exponent` 乗を返す。指数が 0 なら単位元を返す。
///
/// 演算回数は [`BinaryPower::pow`] と同じ。正の指数のビット長を `L` とすると、
/// 一時的な表の要素数は `O(L)` で、関数が戻るときに破棄する。
pub fn binary_pow<M: Monoid>(base: M::Value, exponent: u64, monoid: M) -> M::Value {
    BinaryPower::new(base, monoid).pow(exponent)
}

/// 乗算 `Mul` と単位元 [`One::one`] で `base` の `exponent` 乗を返す。
///
/// `binary_pow(base, exponent, Multiplicative::new())` と同じ。
pub fn binary_pow_mul<T: One + Clone + std::ops::Mul<Output = T>>(base: T, exponent: u64) -> T {
    binary_pow(base, exponent, Multiplicative::new())
}
