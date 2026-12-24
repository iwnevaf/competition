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

/// `n` が素数なら `true` を返す。0 と 1 は `false`。前処理はいらない。O(√n)。
///
/// `n` が負か `u64::MAX` を超えるならパニックする。
///
/// ```
/// use competition::is_prime;
/// assert!(is_prime(998_244_353_u64));
/// ```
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

/// `n` の素因数分解を、`(素数, 指数)` を素数の昇順に並べた列で返す。`n == 1` なら空。前処理はいらない。O(√n)。
///
/// `n <= 0` か `n` が `u64::MAX` を超えるならパニックする。
/// 多数の値を分解するなら [`SpfSieve`](crate::SpfSieve) を使う。
///
/// ```
/// use competition::factorize;
/// assert_eq!(factorize(360_u64), [(2, 3), (3, 2), (5, 1)]); // 2^3 · 3^2 · 5
/// ```
pub fn factorize<T>(n: T) -> Vec<(T, u32)>
where
    T: Integer + TryInto<u64> + TryFrom<u64>,
{
    trial_factorize(to_u64(n))
        .into_iter()
        .map(|(p, e)| (from_u64(p), e))
        .collect()
}

/// `n` の正の約数を、昇順に重複なく並べた列で返す。前処理はいらない。O(√n + τ log τ)（`τ` は約数の個数）。
///
/// `n <= 0` か `n` が `u64::MAX` を超えるならパニックする。
///
/// ```
/// use competition::divisors;
/// assert_eq!(divisors(12_u64), [1, 2, 3, 4, 6, 12]);
/// ```
pub fn divisors<T>(n: T) -> Vec<T>
where
    T: Integer + TryInto<u64> + TryFrom<u64>,
{
    crate::prime_sieve::divisors_from_factors(T::one(), &factorize(n))
}

/// 整数から `n.is_prime()`・`n.factorize()`・`n.divisors()` を呼べるようにするトレイト。
pub trait FactorizeExt: Integer + TryInto<u64> + TryFrom<u64> {
    /// `self` が素数なら `true` を返す。0 と 1 は `false`。O(√n)。負か `u64::MAX` を超えるならパニックする。
    fn is_prime(self) -> bool {
        is_prime(self)
    }
    /// 素因数分解を、`(素数, 指数)` を素数の昇順に並べた列で返す。1 なら空。O(√n)。
    ///
    /// 0 以下か `u64::MAX` を超えるならパニックする。
    fn factorize(self) -> Vec<(Self, u32)> {
        factorize(self)
    }
    /// 正の約数を、昇順に重複なく並べた列で返す。O(√n + τ log τ)（`τ` は約数の個数）。
    ///
    /// 0 以下か `u64::MAX` を超えるならパニックする。
    fn divisors(self) -> Vec<Self> {
        divisors(self)
    }
}
impl<T: Integer + TryInto<u64> + TryFrom<u64>> FactorizeExt for T {}
