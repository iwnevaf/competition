#![cfg(target_pointer_width = "64")]

use competition::{BitSieve, FactorizeExt, SpfSieve, divisors, factorize, is_prime, primes_up_to};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::{Duration, Instant};

/// 2 つの篩は型が違うので、同じ契約テストをマクロで適用する。
macro_rules! contract_tests {
    ($module:ident, $Sieve:ident) => {
        mod $module {
            use super::*;

            #[test]
            fn small_limits_match_naive() {
                let naive: Vec<Vec<usize>> = (0..=40_000_usize)
                    .map(|n| (1..=n.min(200)).filter(|&d| n.is_multiple_of(d)).collect())
                    .collect();
                for limit in 0..=200 {
                    let sieve = $Sieve::new(limit);
                    let primes: Vec<usize> = (2..=limit)
                        .filter(|&n| (2..n).all(|d| !n.is_multiple_of(d)))
                        .collect();
                    assert_eq!(sieve.limit(), limit);
                    assert_eq!(sieve.primes(), primes);
                    assert_eq!(primes_up_to(limit), primes);
                    for n in 0..=limit * limit {
                        // limit 以下の約数のうち 1 でない最小の値。無ければ n は素数。
                        let factor = naive[n].iter().copied().find(|&d| d > 1).unwrap_or(n);
                        let factor = (n > 1).then_some(factor);
                        assert_eq!(sieve.smallest_prime_factor(n), factor, "{limit} {n}");
                        assert_eq!(sieve.is_prime(n), factor == Some(n), "{limit} {n}");
                    }
                }
            }

            #[test]
            fn factorization_and_divisors_match_free_functions() {
                for sieve in [$Sieve::new(317), $Sieve::new(100_000)] {
                    for n in 1..=100_000_usize {
                        let factors = sieve.factorize(n);
                        assert_eq!(factors, factorize(n), "{n}");
                        assert_eq!(factors.iter().map(|&(p, e)| p.pow(e)).product::<usize>(), n);
                        assert_eq!(sieve.is_prime(n), is_prime(n), "{n}");
                        assert_eq!(sieve.divisors(n), divisors(n), "{n}");
                    }
                }
            }

            #[test]
            fn random_values_around_limit() {
                let sieve = $Sieve::new(100_000);
                let mut state = 47_u64;
                for i in 0..2_000 {
                    state = state
                        .wrapping_mul(6_364_136_223_846_793_005)
                        .wrapping_add(1);
                    let random = (state >> 16) as usize;
                    let n = if i % 2 == 0 {
                        99_000 + random % 2_000
                    } else {
                        1 + random % 10_000_000_000
                    };
                    assert_eq!(sieve.factorize(n), factorize(n), "{n}");
                    assert_eq!(sieve.divisors(n), divisors(n), "{n}");
                    assert_eq!(sieve.is_prime(n), is_prime(n), "{n}");
                    let factor = factorize(n).first().map(|&(p, _)| p);
                    assert_eq!(sieve.smallest_prime_factor(n), factor, "{n}");
                }
            }

            #[test]
            fn factorize_and_divisors_small_limits_match_naive() {
                let mut naive = vec![Vec::new(); 40_001];
                for d in 1..=40_000_usize {
                    for n in (d..=40_000).step_by(d) {
                        naive[n].push(d);
                    }
                }
                for limit in 0..=200_usize {
                    let sieve = $Sieve::new(limit);
                    for n in 1..=limit * limit {
                        let factors = sieve.factorize(n);
                        assert!(factors.windows(2).all(|w| w[0].0 < w[1].0), "{limit} {n}");
                        assert!(
                            factors.iter().all(|&(p, e)| e > 0 && naive[p].len() == 2),
                            "{limit} {n}"
                        );
                        let product: usize = factors.iter().map(|&(p, e)| p.pow(e)).product();
                        assert_eq!(product, n, "{limit}");
                        assert_eq!(sieve.divisors(n), naive[n], "{limit} {n}");
                    }
                }
            }

            #[test]
            fn boundaries_of_large_limits() {
                // 317 は素数、316・318 はその前後。100_000 は大きい上限。
                for limit in [316, 317, 318, 100_000_usize] {
                    let sieve = $Sieve::new(limit);
                    let largest = *sieve.primes().last().unwrap();
                    for n in [
                        limit - 1,
                        limit,
                        limit + 1,
                        largest * largest,
                        limit * limit - 1,
                        limit * limit,
                    ] {
                        assert_eq!(sieve.factorize(n), factorize(n), "{limit} {n}");
                        assert_eq!(sieve.divisors(n), divisors(n), "{limit} {n}");
                        assert_eq!(sieve.is_prime(n), is_prime(n), "{limit} {n}");
                        let spf = factorize(n).first().map(|&(p, _)| p);
                        assert_eq!(sieve.smallest_prime_factor(n), spf, "{limit} {n}");
                    }
                }
            }

            #[test]
            fn panics_far_out_of_range() {
                for limit in [0, 3, 10, 100_000] {
                    let sieve = $Sieve::new(limit);
                    for n in [limit * limit + 1, usize::MAX] {
                        assert!(panics(|| sieve.is_prime(n)), "{limit} {n}");
                        assert!(panics(|| sieve.smallest_prime_factor(n)), "{limit} {n}");
                        assert!(panics(|| sieve.factorize(n)), "{limit} {n}");
                        assert!(panics(|| sieve.divisors(n)), "{limit} {n}");
                    }
                }
            }

            #[test]
            fn square_of_limit_around_u16() {
                for limit in [65_535, 65_536, 65_537] {
                    let sieve = $Sieve::new(limit);
                    let n = limit * limit;
                    assert_eq!(sieve.factorize(n), factorize(n), "{limit}");
                    assert_eq!(sieve.divisors(n), divisors(n), "{limit}");
                    assert!(!sieve.is_prime(n));
                }
            }

            #[test]
            fn many_divisors() {
                let sieve = $Sieve::new(30_000);
                let n = 735_134_400;
                let divisors = sieve.divisors(n);
                assert_eq!(divisors.len(), 1344);
                assert!(divisors.windows(2).all(|w| w[0] < w[1]));
                assert!(divisors.iter().all(|&d| n.is_multiple_of(d)));
            }

            #[test]
            fn out_of_range_and_zero_panic() {
                for limit in [0, 1, 2, 10] {
                    let sieve = $Sieve::new(limit);
                    let n = limit * limit + 1;
                    assert!(panics(|| sieve.is_prime(n)), "{limit}");
                    assert!(panics(|| sieve.smallest_prime_factor(n)), "{limit}");
                    assert!(panics(|| sieve.factorize(n)), "{limit}");
                    assert!(panics(|| sieve.divisors(n)), "{limit}");
                    assert!(panics(|| sieve.factorize(0)), "{limit}");
                    assert!(panics(|| sieve.divisors(0)), "{limit}");
                }
            }

            #[test]
            fn large_inputs() {
                let seconds = if cfg!(debug_assertions) { 30 } else { 5 };
                let time_limit = Duration::from_secs(seconds);

                let start = Instant::now();
                let sieve = $Sieve::new(10_000_000);
                assert_eq!(sieve.primes().len(), 664_579);
                let values = 9_800_001..=10_000_000_usize;
                let results: Vec<_> = values.clone().map(|n| sieve.factorize(n)).collect();
                assert!(start.elapsed() < time_limit, "{:?}", start.elapsed());
                for (n, factors) in values.zip(results) {
                    assert!(factors.windows(2).all(|w| w[0].0 < w[1].0), "{n}");
                    assert!(factors.iter().all(|&(p, _)| sieve.is_prime(p)), "{n}");
                    let product: usize = factors.iter().map(|&(p, e)| p.pow(e)).product();
                    assert_eq!(product, n);
                }

                let start = Instant::now();
                let sieve = $Sieve::new(1_000_000);
                let values: Vec<usize> = std::iter::once(1_000_000_000_000)
                    .chain((0..100).map(|i| 999_999_999_989 - i))
                    .collect();
                let results: Vec<_> = values.iter().map(|&n| sieve.factorize(n)).collect();
                assert!(start.elapsed() < time_limit, "{:?}", start.elapsed());
                for (&n, factors) in values.iter().zip(&results) {
                    assert_eq!(factors, &factorize(n), "{n}");
                }
            }
        }
    };
}

fn panics<T>(f: impl FnOnce() -> T) -> bool {
    catch_unwind(AssertUnwindSafe(f)).is_err()
}

contract_tests!(bit_sieve, BitSieve);
contract_tests!(spf_sieve, SpfSieve);

#[test]
fn spf_sieve_rejects_limit_over_u32() {
    assert!(panics(|| SpfSieve::new(u32::MAX as usize + 1)));
}

#[test]
fn free_functions_match_naive() {
    for n in 0..=2_000_u32 {
        let expected: Vec<u32> = (1..=n).filter(|d| n.is_multiple_of(*d)).collect();
        assert_eq!(is_prime(n), expected.len() == 2, "{n}");
        assert_eq!(n.is_prime(), is_prime(n));
        if n == 0 {
            continue;
        }
        assert_eq!(divisors(n), expected, "{n}");
        assert_eq!(n.divisors(), expected);
        assert_eq!(n.factorize(), factorize(n));
        assert!(factorize(n).windows(2).all(|w| w[0].0 < w[1].0));
        assert!(factorize(n).iter().all(|&(p, e)| is_prime(p) && e > 0));
        assert_eq!(
            factorize(n).iter().map(|&(p, e)| p.pow(e)).product::<u32>(),
            n
        );
    }
}

#[test]
fn free_functions_type_limits() {
    assert_eq!(factorize(u8::MAX), [(3, 1), (5, 1), (17, 1)]);
    assert_eq!(divisors(u8::MAX), [1, 3, 5, 15, 17, 51, 85, 255]);
    assert!(is_prime(i8::MAX));
    assert_eq!(divisors(i8::MAX), [1, 127]);
    let factors = [3, 5, 17, 257, 641, 65537, 6_700_417].map(|p| (p, 1));
    assert_eq!(factorize(u64::MAX), factors);
    assert!(!is_prime(u64::MAX));
    assert_eq!(divisors(u64::MAX).len(), 128);
    assert_eq!(factorize(u128::from(u64::MAX)).len(), 7);
}

#[test]
fn free_functions_panic() {
    assert!(panics(|| factorize(0_u64)));
    assert!(panics(|| divisors(0_u64)));
    assert!(panics(|| is_prime(-1)));
    assert!(panics(|| factorize(-6)));
    assert!(panics(|| divisors(-6_i64)));
    assert!(panics(|| (-7).is_prime()));
    let over = u128::from(u64::MAX) + 1;
    assert!(panics(|| is_prime(over)));
    assert!(panics(|| factorize(over)));
    assert!(panics(|| divisors(over)));
}

#[test]
fn free_functions_large_input() {
    let time_limit = Duration::from_secs(if cfg!(debug_assertions) { 30 } else { 5 });
    let start = Instant::now();
    let n = std::hint::black_box(999_999_999_989_u64);
    assert!(is_prime(n));
    assert_eq!(factorize(n), [(n, 1)]);
    assert_eq!(divisors(n), [1, n]);
    assert!(start.elapsed() < time_limit, "{:?}", start.elapsed());
}

#[test]
fn free_functions_type_boundaries() {
    assert_eq!(factorize(i16::MAX), [(7, 1), (31, 1), (151, 1)]);
    assert_eq!(factorize(u16::MAX), [(3, 1), (5, 1), (17, 1), (257, 1)]);
    assert!(is_prime(i32::MAX));
    let factors = [3, 5, 17, 257, 65_537].map(|p| (p, 1));
    assert_eq!(factorize(u32::MAX), factors);
    let factors = [
        (7, 2),
        (73, 1),
        (127, 1),
        (337, 1),
        (92_737, 1),
        (649_657, 1),
    ];
    assert_eq!(factorize(i64::MAX), factors);
    assert!(!is_prime(0_u128));
    assert!(!is_prime(1_i128));
    let square = 999_983_u64 * 999_983;
    assert!(!is_prime(square));
    assert_eq!(factorize(square), [(999_983, 2)]);
    assert_eq!(divisors(square), [1, 999_983, square]);
}

#[test]
fn free_functions_and_methods_panic_out_of_domain() {
    assert!(panics(|| factorize(0_i32)));
    assert!(panics(|| divisors(0_i32)));
    assert!(panics(|| is_prime(i8::MIN)));
    assert!(panics(|| factorize(i64::MIN)));
    assert!(panics(|| divisors(i64::MIN)));
    assert!(panics(|| is_prime(u128::MAX)));
    assert!(panics(|| factorize(i128::from(u64::MAX) + 1)));
    assert!(panics(|| (-6).factorize()));
    assert!(panics(|| (-6).divisors()));
    assert!(panics(|| 0.factorize()));
    assert!(panics(|| 0.divisors()));
    assert!(panics(|| (u128::from(u64::MAX) + 1).is_prime()));
    assert!(panics(|| (u128::from(u64::MAX) + 1).factorize()));
    assert!(panics(|| (u128::from(u64::MAX) + 1).divisors()));
}
