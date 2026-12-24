use std::ops::Mul;

/// 素因数分解の結果から、正の約数を昇順に作る。
pub(crate) fn divisors_from_factors<T>(one: T, factors: &[(T, u32)]) -> Vec<T>
where
    T: Copy + Ord + Mul<Output = T>,
{
    let mut divisors = vec![one];
    for &(prime, exponent) in factors {
        let mut start = 0;
        for _ in 0..exponent {
            let end = divisors.len();
            for i in start..end {
                divisors.push(divisors[i] * prime);
            }
            start = end;
        }
    }
    divisors.sort_unstable();
    divisors
}

fn check_range(limit: usize, n: usize) {
    assert!(
        n <= limit.saturating_mul(limit),
        "n = {n} は limit = {limit} の 2 乗を超える"
    );
}

/// `n` を割り切る最小の素数。`primes` で見つからなければ `n`。
fn trial_factor(primes: &[usize], n: usize) -> usize {
    primes
        .iter()
        .take_while(|&&p| p <= n / p)
        .find(|&&p| n.is_multiple_of(p))
        .map_or(n, |&p| p)
}

/// `n` を `p` で割り切れるだけ割り、1 回以上割れたら `factors` に加える。
fn divide_out(factors: &mut Vec<(usize, u32)>, n: &mut usize, p: usize) -> bool {
    let mut exponent = 0;
    while n.is_multiple_of(p) {
        *n /= p;
        exponent += 1;
    }
    if exponent > 0 {
        factors.push((p, exponent));
    }
    exponent > 0
}

/// `limit` 以下の素数を昇順に並べた列を返す。`limit < 2` なら空。O(limit log log limit)。
///
/// ```
/// use competition::primes_up_to;
/// assert_eq!(primes_up_to(10), [2, 3, 5, 7]);
/// ```
pub fn primes_up_to(limit: usize) -> Vec<usize> {
    BitSieve::new(limit).primes
}

/// `limit` 以下の素数を前もって求め、`limit²` 以下の値の素数判定・素因数分解・約数の列挙に使う篩。
///
/// メモリは約 `limit / 16` バイトと素数の列で、[`SpfSieve`] より小さい。操作と結果は `SpfSieve` と同じ。
/// `limit` 以下の値を大量に分解するなら `SpfSieve` が速い。少数の値なら、篩を作らずに
/// [`is_prime`](crate::is_prime)・[`factorize`](crate::factorize)・[`divisors`](crate::divisors) を使う。
///
/// - `s.is_prime(n)`: `n` が素数か
/// - `s.factorize(n)`: `(素数, 指数)` の列
/// - `s.divisors(n)`: 約数の列
/// - `s.smallest_prime_factor(n)`: 最小の素因数
/// - `s.primes()`: `limit` 以下の素数の列
///
/// 計算量の `π(x)` は `x` 以下の素数の個数を表す。
///
/// ```
/// use competition::BitSieve;
/// let s = BitSieve::new(100);
/// assert!(s.is_prime(97));
/// assert_eq!(s.factorize(360), [(2, 3), (3, 2), (5, 1)]);
/// assert_eq!(s.factorize(9991), [(97, 1), (103, 1)]); // 100² 以下なら使える
/// ```
#[derive(Clone, Debug)]
pub struct BitSieve {
    limit: usize,
    /// ビット `i` は、奇数 `2i + 1` が合成数なら 1。
    composite: Vec<u64>,
    primes: Vec<usize>,
}

impl BitSieve {
    /// 上限 `limit` の篩を作る。`limit²` 以下の値を調べられる。O(limit log log limit)。
    pub fn new(limit: usize) -> Self {
        let odd_count = limit.div_ceil(2);
        let mut composite = vec![0_u64; odd_count.div_ceil(64)];
        let mut p = 3;
        while p <= limit / p {
            if composite[p / 128] >> (p / 2 % 64) & 1 == 0 {
                for i in (p * p / 2..odd_count).step_by(p) {
                    composite[i / 64] |= 1 << (i % 64);
                }
            }
            p += 2;
        }

        let is_odd_prime = |i: &usize| composite[i / 64] >> (i % 64) & 1 == 0;
        let count = (1..odd_count).filter(is_odd_prime).count() + usize::from(limit >= 2);
        let mut primes = Vec::with_capacity(count);
        if limit >= 2 {
            primes.push(2);
        }
        primes.extend((1..odd_count).filter(is_odd_prime).map(|i| 2 * i + 1));
        Self {
            limit,
            composite,
            primes,
        }
    }

    /// 作成時に指定した上限 `limit` を返す。O(1)。
    pub fn limit(&self) -> usize {
        self.limit
    }

    /// `limit` 以下の素数を昇順に並べた列を返す。O(1)。
    pub fn primes(&self) -> &[usize] {
        &self.primes
    }

    fn is_small_prime(&self, n: usize) -> bool {
        if n.is_multiple_of(2) {
            n == 2
        } else {
            n > 1 && self.composite[n / 128] >> (n / 2 % 64) & 1 == 0
        }
    }

    /// `n` が素数なら `true` を返す。0 と 1 は `false`。`n <= limit` なら O(1)、それより大きければ O(π(√n))。
    ///
    /// `n > limit * limit` ならパニックする。
    pub fn is_prime(&self, n: usize) -> bool {
        check_range(self.limit, n);
        if n <= self.limit {
            self.is_small_prime(n)
        } else {
            n > 1 && trial_factor(&self.primes, n) == n
        }
    }

    /// `n` の最小の素因数を `Some` で返す。`n` が 0 か 1 なら `None`。O(π(√n))。
    ///
    /// `n > limit * limit` ならパニックする。
    pub fn smallest_prime_factor(&self, n: usize) -> Option<usize> {
        check_range(self.limit, n);
        (n > 1).then(|| {
            if n <= self.limit && self.is_small_prime(n) {
                n
            } else {
                trial_factor(&self.primes, n)
            }
        })
    }

    /// `n` の素因数分解を、`(素数, 指数)` を素数の昇順に並べた列で返す。`n == 1` なら空。O(π(√n) + log n)。
    ///
    /// `360 = 2^3 · 3^2 · 5` なら `[(2, 3), (3, 2), (5, 1)]`。
    /// `n` が 0 か `n > limit * limit` ならパニックする。
    pub fn factorize(&self, mut n: usize) -> Vec<(usize, u32)> {
        check_range(self.limit, n);
        assert!(n > 0, "0 は素因数分解できない");
        let mut factors = Vec::new();
        if !(n <= self.limit && self.is_small_prime(n)) {
            for &p in &self.primes {
                if p > n / p {
                    break;
                }
                if divide_out(&mut factors, &mut n, p) && n <= self.limit && self.is_small_prime(n)
                {
                    break;
                }
            }
        }
        if n > 1 {
            factors.push((n, 1));
        }
        factors
    }

    /// `n` の正の約数を、昇順に重複なく並べた列で返す。`factorize` の時間と O(τ log τ)（`τ` は約数の個数）。
    ///
    /// `n` が 0 か `n > limit * limit` ならパニックする。
    pub fn divisors(&self, n: usize) -> Vec<usize> {
        divisors_from_factors(1, &self.factorize(n))
    }
}

/// `limit` 以下の値の最小の素因数を前もって求め、素因数分解・約数の列挙・素数判定に使う篩。
///
/// `limit` 以下の値を 1 個 O(log n) で分解できる。`limit²` 以下の値にも使えるが、遅くなる。
/// メモリは約 `limit` バイトと素数の列。操作と結果は [`BitSieve`] と同じ。
///
/// - `s.is_prime(n)`: `n` が素数か
/// - `s.factorize(n)`: `(素数, 指数)` の列
/// - `s.divisors(n)`: 約数の列
/// - `s.smallest_prime_factor(n)`: 最小の素因数
/// - `s.primes()`: `limit` 以下の素数の列
///
/// 計算量の `π(x)` は `x` 以下の素数の個数を表す。
///
/// ```
/// use competition::SpfSieve;
/// let s = SpfSieve::new(1000);
/// assert_eq!(s.factorize(360), [(2, 3), (3, 2), (5, 1)]); // 2^3 · 3^2 · 5
/// assert_eq!(s.divisors(12), [1, 2, 3, 4, 6, 12]);
/// ```
#[derive(Clone, Debug)]
pub struct SpfSieve {
    limit: usize,
    /// 添字 `i` は、奇数 `2i + 1` が合成数ならその最小素因数、そうでなければ 0。
    table: Vec<u16>,
    primes: Vec<usize>,
}

impl SpfSieve {
    /// 上限 `limit` の篩を作る。`limit` 以下の値を速く分解でき、`limit²` 以下の値も調べられる。O(limit log log limit)。
    ///
    /// `limit > u32::MAX` ならパニックする。
    pub fn new(limit: usize) -> Self {
        assert!(
            u32::try_from(limit).is_ok(),
            "SpfSieve の limit は u32::MAX 以下"
        );
        let odd_count = limit.div_ceil(2);
        let mut table = vec![0_u16; odd_count];
        let mut p = 3;
        // limit <= u32::MAX なので、ここで扱う p は 65535 以下。
        while p <= limit / p {
            if table[p / 2] == 0 {
                for i in (p * p / 2..odd_count).step_by(p) {
                    if table[i] == 0 {
                        table[i] = p as u16;
                    }
                }
            }
            p += 2;
        }

        let count = table.iter().skip(1).filter(|&&f| f == 0).count() + usize::from(limit >= 2);
        let mut primes = Vec::with_capacity(count);
        if limit >= 2 {
            primes.push(2);
        }
        primes.extend((1..odd_count).filter(|&i| table[i] == 0).map(|i| 2 * i + 1));
        Self {
            limit,
            table,
            primes,
        }
    }

    /// 作成時に指定した上限 `limit` を返す。O(1)。
    pub fn limit(&self) -> usize {
        self.limit
    }

    /// `limit` 以下の素数を昇順に並べた列を返す。O(1)。
    pub fn primes(&self) -> &[usize] {
        &self.primes
    }

    /// `2 <= n <= limit` の最小素因数。
    fn small_factor(&self, n: usize) -> usize {
        if n.is_multiple_of(2) {
            2
        } else {
            match self.table[n / 2] {
                0 => n,
                p => usize::from(p),
            }
        }
    }

    fn factor(&self, n: usize) -> usize {
        if n <= self.limit {
            self.small_factor(n)
        } else {
            trial_factor(&self.primes, n)
        }
    }

    /// `n` が素数なら `true` を返す。0 と 1 は `false`。`n <= limit` なら O(1)、それより大きければ O(π(√n))。
    ///
    /// `n > limit * limit` ならパニックする。
    pub fn is_prime(&self, n: usize) -> bool {
        check_range(self.limit, n);
        n > 1 && self.factor(n) == n
    }

    /// `n` の最小の素因数を `Some` で返す。`n` が 0 か 1 なら `None`。`n <= limit` なら O(1)、それより大きければ O(π(√n))。
    ///
    /// `n > limit * limit` ならパニックする。
    pub fn smallest_prime_factor(&self, n: usize) -> Option<usize> {
        check_range(self.limit, n);
        (n > 1).then(|| self.factor(n))
    }

    /// `n` の素因数分解を、`(素数, 指数)` を素数の昇順に並べた列で返す。`n == 1` なら空。
    ///
    /// `360 = 2^3 · 3^2 · 5` なら `[(2, 3), (3, 2), (5, 1)]`。`n <= limit` なら O(log n)、それより大きければ O(π(√n) + log n)。
    /// `n` が 0 か `n > limit * limit` ならパニックする。
    pub fn factorize(&self, mut n: usize) -> Vec<(usize, u32)> {
        check_range(self.limit, n);
        assert!(n > 0, "0 は素因数分解できない");
        let mut factors = Vec::new();
        for &p in &self.primes {
            if n <= self.limit || p > n / p {
                break;
            }
            divide_out(&mut factors, &mut n, p);
        }
        if n <= self.limit {
            while n > 1 {
                let p = self.small_factor(n);
                divide_out(&mut factors, &mut n, p);
            }
        } else {
            factors.push((n, 1));
        }
        factors
    }

    /// `n` の正の約数を、昇順に重複なく並べた列で返す。`factorize` の時間と O(τ log τ)（`τ` は約数の個数）。
    ///
    /// `n` が 0 か `n > limit * limit` ならパニックする。
    pub fn divisors(&self, n: usize) -> Vec<usize> {
        divisors_from_factors(1, &self.factorize(n))
    }
}
