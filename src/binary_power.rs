use std::ops::Mul;

/// 固定した底のべき乗を求める。二乗した値は必要な分だけ保持して再利用する。
pub struct BinaryPower<T> {
    squares: Vec<T>,
    identity: T,
}

impl<T: Clone + Mul<Output = T>> BinaryPower<T> {
    /// 底 `base` と乗法単位元 `identity` を保持する。構築時に乗算は行わない。
    ///
    /// 乗算は結合的で、`identity` は左右の単位元でなければならない。
    pub fn new(base: T, identity: T) -> Self {
        Self {
            squares: vec![base],
            identity,
        }
    }

    /// 底の `exponent` 乗を返す。指数が 0 なら乗算せず単位元を返す。
    ///
    /// 指数のビット長を `L` とすると、未計算の二乗を最大 `L - 1` 回行い、
    /// さらに立っているビットごとに 1 回乗算する。底を含め最大 64 要素を保持する。
    /// オーバーフロー時の挙動は `T` の乗算に従う。
    pub fn pow(&mut self, mut exponent: u64) -> T {
        let mut result = self.identity.clone();
        if exponent == 0 {
            return result;
        }

        let bits = exponent.ilog2() as usize + 1;
        while self.squares.len() < bits {
            let previous = self.squares.last().unwrap();
            self.squares.push(previous.clone() * previous.clone());
        }

        for square in &self.squares[..bits] {
            if exponent & 1 == 1 {
                result = result * square.clone();
            }
            exponent >>= 1;
        }
        result
    }
}

/// `base` の `exponent` 乗を返す。指数が 0 なら `identity` を返す。
///
/// 乗算と単位元の前提は [`BinaryPower::new`] と同じ。
/// 正の指数のビット長を `L` とすると、乗算回数と一時的な表の要素数は `O(L)`。
/// 計算に使った表は関数が戻るときに破棄する。
pub fn binary_pow<T: Clone + Mul<Output = T>>(base: T, exponent: u64, identity: T) -> T {
    BinaryPower::new(base, identity).pow(exponent)
}
