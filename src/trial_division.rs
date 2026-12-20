use crate::Integer;

fn to_u64<T: TryInto<u64>>(n: T) -> u64 {
    n.try_into().ok().expect("n は 0 以上 u64::MAX 以下にする")
}

fn from_u64<T: TryFrom<u64>>(n: u64) -> T {
    // 渡すのは入力の約数か素因数なので、入力の型に収まる。
    T::try_from(n).ok().expect("約数は入力の型に収まる")
}

fn trial_factorize(mut n: u64) -> Vec<(u64, u32)> {
    assert!(n > 0, "0 は素因数分解できない");
    let mut factors = Vec::new();
    for p in std::iter::once(2).chain((3..).step_by(2)) {
        if p > n / p {
            break;
        }
        let mut exponent = 0;
        while n.is_multiple_of(p) {
            n /= p;
            exponent += 1;
        }
        if exponent > 0 {
            factors.push((p, exponent));
        }
    }
    if n > 1 {
        factors.push((n, 1));
    }
    factors
}

/// `n` が素数か。0 と 1 は `false`。`O(√n)` 時間。
///
/// # Panics
/// `n` が負、または `u64::MAX` を超えるとき。
pub fn is_prime<T>(n: T) -> bool
where
    T: Integer + TryInto<u64> + TryFrom<u64>,
{
    let n = to_u64(n);
    n == 2
        || n > 2
            && !n.is_multiple_of(2)
            && (3..)
                .step_by(2)
                .take_while(|&p| p <= n / p)
                .all(|p| !n.is_multiple_of(p))
}

/// `(素数, 指数)` を素数の昇順で返す。1 は空。`O(√n)` 時間。
///
/// # Panics
/// `n` が 0 以下、または `u64::MAX` を超えるとき。
pub fn factorize<T>(n: T) -> Vec<(T, u32)>
where
    T: Integer + TryInto<u64> + TryFrom<u64>,
{
    trial_factorize(to_u64(n))
        .into_iter()
        .map(|(p, e)| (from_u64(p), e))
        .collect()
}

/// 正の約数を昇順で返す。`O(√n + τ log τ)` 時間（`τ` は約数の個数）。
///
/// # Panics
/// `n` が 0 以下、または `u64::MAX` を超えるとき。
pub fn divisors<T>(n: T) -> Vec<T>
where
    T: Integer + TryInto<u64> + TryFrom<u64>,
{
    crate::prime_sieve::divisors_from_factors(T::one(), &factorize(n))
}

/// [`is_prime`]・[`factorize`]・[`divisors`] のメソッド形。
pub trait FactorizeExt: Integer + TryInto<u64> + TryFrom<u64> {
    /// [`is_prime`] と同じ。
    fn is_prime(self) -> bool {
        is_prime(self)
    }
    /// [`factorize`] と同じ。
    fn factorize(self) -> Vec<(Self, u32)> {
        factorize(self)
    }
    /// [`divisors`] と同じ。
    fn divisors(self) -> Vec<Self> {
        divisors(self)
    }
}
impl<T: Integer + TryInto<u64> + TryFrom<u64>> FactorizeExt for T {}
