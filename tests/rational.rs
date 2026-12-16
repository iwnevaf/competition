use competition::{
    Additive, Group, Monoid, Multiplicative, One, Rational, Zero, ceil_div, floor_div, gcd,
};
use std::cell::Cell;
use std::cmp::Ordering;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::ops::{Add, Div, Mul, Neg, Rem, Sub};
use std::panic::catch_unwind;
use std::time::{Duration, Instant};

type Q = Rational<i64>;
const M: i64 = i64::MAX;

/// 愚直解: i128 で持つ既約・分母正の分数。
fn brute(num: i128, den: i128) -> (i128, i128) {
    assert_ne!(den, 0);
    let (mut a, mut b) = (num.abs(), den.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    let (num, den) = (num / a, den / a);
    if den < 0 { (-num, -den) } else { (num, den) }
}

fn parts(x: Q) -> (i128, i128) {
    (x.numer().into(), x.denom().into())
}

/// 既約で分母が正であること。
fn assert_normalized(x: Q, context: &str) {
    assert!(x.denom() > 0, "{context}: {x}");
    assert_eq!(gcd(x.numer(), x.denom()), 1, "{context}: {x}");
}

fn brute_cmp((a, b): (i128, i128), (c, d): (i128, i128)) -> Ordering {
    (a * d).cmp(&(c * b))
}

/// 結果が i64 に収まれば（最小値を除く）Some。
fn fits((num, den): (i128, i128)) -> Option<(i128, i128)> {
    let range = -i128::from(M)..=i128::from(M);
    (range.contains(&num) && range.contains(&den)).then_some((num, den))
}

fn hash_of(x: Q) -> u64 {
    let mut hasher = DefaultHasher::new();
    x.hash(&mut hasher);
    hasher.finish()
}

struct XorShift(u64);

impl XorShift {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    /// 絶対値が 2^bits 未満で、ビット長もばらつく符号付きの値。
    fn signed(&mut self, bits: u32) -> i64 {
        let len = self.next() % u64::from(bits) + 1;
        let magnitude = (self.next() >> (64 - len)) as i64;
        if self.next().is_multiple_of(2) {
            magnitude
        } else {
            -magnitude
        }
    }

    /// 0 でない値。
    fn nonzero(&mut self, bits: u32) -> i64 {
        loop {
            let x = self.signed(bits);
            if x != 0 {
                return x;
            }
        }
    }
}

#[test]
fn normalizes_sign_and_zero() {
    assert_eq!(Q::new(1, -2), Q::new(-1, 2));
    assert_eq!(Q::new(1, -2).denom(), 2);
    assert_eq!(Q::new(1, -2).numer(), -1);
    for zero in [Q::new(0, 5), Q::new(0, -3), Q::new(0, 1)] {
        assert_eq!(zero, Q::zero());
        assert_eq!((zero.numer(), zero.denom()), (0, 1));
    }
    assert_eq!(Q::default(), Q::zero());
    assert_eq!(Q::from(7), Q::new(7, 1));
    assert_eq!(Q::from_integer(-3), Q::new(6, -2));
}

#[test]
fn reduction_gives_equal_values_and_hashes() {
    for (x, y) in [
        (Q::new(2, 4), Q::new(1, 2)),
        (Q::new(-6, -4), Q::new(3, 2)),
        (Q::new(10, -15), Q::new(-2, 3)),
    ] {
        assert_eq!(x, y);
        assert_eq!((x.numer(), x.denom()), (y.numer(), y.denom()));
        assert_eq!(hash_of(x), hash_of(y));
    }
}

#[test]
fn zero_denominator_panics() {
    assert_eq!(Q::checked_new(1, 0), None);
    assert_eq!(Q::checked_new(0, 0), None);
    assert_eq!(Q::checked_new(2, -4), Some(Q::new(-1, 2)));
    assert!(catch_unwind(|| Q::new(1, 0)).is_err());
    assert!(catch_unwind(|| Q::new(0, 0)).is_err());
    assert!(catch_unwind(|| Q::new(1, 2) / Q::zero()).is_err());
    assert!(catch_unwind(|| Q::new(1, 2) / 0).is_err());
    assert!(catch_unwind(|| Q::zero().recip()).is_err());
    assert!(
        catch_unwind(|| {
            let mut x = Q::one();
            x /= 0;
            x
        })
        .is_err()
    );
}

#[test]
fn display_and_debug() {
    assert_eq!(Q::new(-6, 4).to_string(), "-3/2");
    assert_eq!(Q::from(3).to_string(), "3/1");
    assert_eq!(format!("{:?}", Q::new(0, -7)), "0/1");
}

/// 小さい値の全組み合わせを愚直解と比べる。
#[test]
fn small_values_match_brute_force() {
    let mut values = Vec::new();
    for num in -30..=30_i64 {
        for den in (-30..=30_i64).filter(|&d| d != 0) {
            let x = Q::new(num, den);
            let expected = brute(num.into(), den.into());
            assert_eq!(parts(x), expected, "new({num}, {den})");
            assert_eq!(x.floor(), floor_div(num, den), "floor {num}/{den}");
            assert_eq!(x.ceil(), ceil_div(num, den), "ceil {num}/{den}");
            assert_eq!(parts(-x), (-expected.0, expected.1));
            assert_eq!(parts(x.abs()), (expected.0.abs(), expected.1));
            if num != 0 {
                assert_eq!(parts(x.recip()), brute(den.into(), num.into()));
            }
            values.push(x);
        }
    }
    values.sort_by_key(|&x| parts(x));
    values.dedup();

    for &x in &values {
        let bx = parts(x);
        for &y in &values {
            let by = parts(y);
            let context = format!("{x}, {y}");
            let sum = x + y;
            assert_eq!(
                parts(sum),
                brute(bx.0 * by.1 + by.0 * bx.1, bx.1 * by.1),
                "+ {context}"
            );
            assert_normalized(sum, &context);
            let diff = x - y;
            assert_eq!(
                parts(diff),
                brute(bx.0 * by.1 - by.0 * bx.1, bx.1 * by.1),
                "- {context}"
            );
            assert_normalized(diff, &context);
            let product = x * y;
            assert_eq!(
                parts(product),
                brute(bx.0 * by.0, bx.1 * by.1),
                "* {context}"
            );
            assert_normalized(product, &context);
            if by.0 != 0 {
                let quotient = x / y;
                assert_eq!(
                    parts(quotient),
                    brute(bx.0 * by.1, bx.1 * by.0),
                    "/ {context}"
                );
                assert_normalized(quotient, &context);
            }
            let order = x.cmp(&y);
            assert_eq!(order, brute_cmp(bx, by), "cmp {context}");
            assert_eq!(x.partial_cmp(&y), Some(order));
            assert_eq!(order == Ordering::Equal, x == y, "{context}");
        }
    }
}

#[test]
fn integer_right_hand_side_matches_from_integer() {
    for num in -12..=12_i64 {
        for den in 1..=12_i64 {
            let x = Q::new(num, den);
            for n in -12..=12_i64 {
                let q = Q::from_integer(n);
                assert_eq!(x + n, x + q, "{x} + {n}");
                assert_eq!(x - n, x - q, "{x} - {n}");
                assert_eq!(x * n, x * q, "{x} * {n}");
                assert_normalized(x + n, "+ n");
                assert_normalized(x - n, "- n");
                if n != 0 {
                    assert_eq!(x / n, x / q, "{x} / {n}");
                }
                // 複合代入 8 通りを、演算子の形と同じ結果になることで確かめる。
                let mut y = x;
                y += n;
                assert_eq!(y, x + n);
                y -= n;
                assert_eq!(y, x);
                y += q;
                assert_eq!(y, x + q);
                y -= q;
                assert_eq!(y, x);
                y *= n;
                assert_eq!(y, x * n);
                y = x;
                y *= q;
                assert_eq!(y, x * q);
                if n != 0 {
                    y = x;
                    y /= n;
                    assert_eq!(y, x / n);
                    y = x;
                    y /= q;
                    assert_eq!(y, x / q);
                }
            }
        }
    }
}

/// 広い範囲の乱択。比較は i64 全域（最小値を除く）、四則は途中の値が収まる範囲で比べる。
#[test]
fn random_wide_values_match_brute_force() {
    for seed in 1..=20u64 {
        let mut rng = XorShift(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
        for _ in 0..2_000 {
            let context = format!("seed = {seed}");
            // 比較: 桁あふれしないこと。共通因数を持たせて約分も試す。
            let common = rng.nonzero(20);
            let (a, b) = (rng.signed(63), rng.nonzero(63));
            let (c, d) = (rng.signed(63), rng.nonzero(63));
            let (x, y) = (Q::new(a, b), Q::new(c, d));
            assert_eq!(parts(x), brute(a.into(), b.into()), "{context}");
            assert_eq!(
                x.cmp(&y),
                brute_cmp(parts(x), parts(y)),
                "{context}: {x}, {y}"
            );
            assert_eq!(x.cmp(&x), Ordering::Equal);
            if let (Some(a2), Some(b2)) = (a.checked_mul(common), b.checked_mul(common)) {
                assert_eq!(Q::new(a2, b2), x, "{context}");
            }

            // 加減算: 分子・分母が 2^31 未満なら途中の値は i64 に収まる。
            let (x, y) = (
                Q::new(rng.signed(31), rng.nonzero(31)),
                Q::new(rng.signed(31), rng.nonzero(31)),
            );
            let (bx, by) = (parts(x), parts(y));
            assert_eq!(
                parts(x + y),
                brute(bx.0 * by.1 + by.0 * bx.1, bx.1 * by.1),
                "{context}: {x} + {y}"
            );
            assert_eq!(
                parts(x - y),
                brute(bx.0 * by.1 - by.0 * bx.1, bx.1 * by.1),
                "{context}: {x} - {y}"
            );

            // 乗除算: 結果が収まれば途中でも桁あふれしない。
            let (x, y) = (
                Q::new(rng.signed(63), rng.nonzero(63)),
                Q::new(rng.signed(63), rng.nonzero(63)),
            );
            let (bx, by) = (parts(x), parts(y));
            if let Some(expected) = fits(brute(bx.0 * by.0, bx.1 * by.1)) {
                assert_eq!(parts(x * y), expected, "{context}: {x} * {y}");
            }
            if by.0 != 0
                && let Some(expected) = fits(brute(bx.0 * by.1, bx.1 * by.0))
            {
                assert_eq!(parts(x / y), expected, "{context}: {x} / {y}");
            }
        }
    }
}

#[test]
fn near_type_limits() {
    let min = i64::MIN + 1;
    let x = Q::new(min, M);
    assert_eq!(x, Q::from(-1));
    assert_eq!(Q::new(M, min), Q::from(-1));
    assert_eq!(Q::new(min, 2).numer(), min);
    assert_eq!(Q::new(min, 2).floor(), floor_div(min, 2));
    assert_eq!(Q::new(min, 2).ceil(), ceil_div(min, 2));
    assert_eq!(Q::new(min, 2).abs(), Q::new(M, 2));
    assert_eq!(-Q::new(M, 3), Q::new(min, 3));
    assert_eq!(Q::from(min).cmp(&Q::from(M)), Ordering::Less);
    assert_eq!(Q::new(min, M - 1).cmp(&Q::new(min + 1, M)), Ordering::Less);
    assert_eq!(Q::new(1, M).floor(), 0);
    assert_eq!(Q::new(1, M).ceil(), 1);
    assert_eq!(Q::new(-1, M).floor(), -1);
    assert_eq!(Q::new(M, 1).recip(), Q::new(1, M));
    assert_eq!(Q::new(min, 1).recip(), Q::new(-1, M));
}

/// 交差積では i64 からあふれる組み合わせ。
#[test]
fn comparison_does_not_overflow() {
    let cases = [
        (Q::new(M - 1, M), Q::new(M - 2, M - 1)),
        (Q::new(M, M - 1), Q::new(M - 1, M - 2)),
        (Q::new(M - 1, M), Q::new(M - 1, M - 2)),
        (Q::new(M, 3), Q::new(M - 1, 3)),
        (Q::new(M / 2 + 1, M / 2), Q::new(M / 2, M / 2 - 1)),
        (Q::new(-(M - 1), M), Q::new(-(M - 2), M - 1)),
        (Q::new(-M, M - 1), Q::new(-(M - 1), M - 2)),
        (Q::new(1, M), Q::new(1, M - 1)),
        (Q::new(-1, M), Q::new(1, M)),
    ];
    for (x, y) in cases {
        let expected = brute_cmp(parts(x), parts(y));
        assert_eq!(x.cmp(&y), expected, "{x}, {y}");
        assert_eq!(y.cmp(&x), expected.reverse(), "{y}, {x}");
    }
}

#[test]
fn multiplication_cross_reduces() {
    assert_eq!(Q::new(M, 2) * Q::new(2, M), Q::one());
    assert_eq!(Q::new(M, 2) / Q::new(M, 2), Q::one());
    assert_eq!(Q::new(M - 1, 3) * Q::new(3, (M - 1) / 2), Q::from(2));
    assert_eq!(Q::new(M, 6) * 6, Q::from(M));
    assert_eq!(Q::new(6, M) / 6, Q::new(1, M));
}

#[cfg(debug_assertions)]
#[test]
fn overflowing_results_panic_in_debug() {
    assert!(catch_unwind(|| Q::from(M) * Q::from(2)).is_err());
    assert!(catch_unwind(|| Q::new(1, M) * Q::new(1, 2)).is_err());
    // a·(d/g)・c·(b/g) は収まり、和 t = M + M だけがあふれる（結果 M/1 は収まる）。
    assert!(catch_unwind(|| Q::new(M, 2) + Q::new(M, 2)).is_err());
    assert!(catch_unwind(|| Q::new(M, 2) - Q::new(-M, 2)).is_err());
    // 積 a·(d/g) = M·3 があふれる。
    assert!(catch_unwind(|| Q::new(M, 2) + Q::new(M, 3)).is_err());
    assert!(catch_unwind(|| Q::new(1, 2) + M).is_err());
}

#[test]
fn addition_keeps_intermediate_values_small() {
    let x = Q::new(1, M - 1);
    assert_eq!(x + x, Q::new(1, (M - 1) / 2));
    assert_eq!(x - x, Q::zero());
    assert_eq!(Q::new(1, M - 1) + Q::new(1, (M - 1) / 2), Q::new(3, M - 1));
    assert_eq!(Q::new(M - 2, M - 1) + Q::new(1, M - 1), Q::one());
    // n·b が収まる上限ちょうど。
    let n = (M - 1) / 2;
    assert_eq!(Q::new(1, 2) + n, Q::new(M, 2));
    assert_eq!(Q::new(-1, 2) - n, Q::new(-M, 2));
}

#[test]
fn algebraic_structures() {
    let x = Q::new(-3, 4);
    let additive = Additive::<Q>::new();
    assert_eq!(additive.identity(), Q::zero());
    assert_eq!(additive.op(&x, &additive.inv(&x)), Q::zero());
    assert_eq!(additive.op(&x, &additive.identity()), x);
    let multiplicative = Multiplicative::<Q>::new();
    assert_eq!(multiplicative.identity(), Q::one());
    assert_eq!(multiplicative.op(&x, &x.recip()), Q::one());

    assert_eq!(std::iter::empty::<Q>().sum::<Q>(), Q::zero());
    assert_eq!(std::iter::empty::<Q>().product::<Q>(), Q::one());
    let values = [Q::new(1, 2), Q::new(1, 3), Q::new(1, 6)];
    assert_eq!(values.iter().sum::<Q>(), Q::one());
    assert_eq!(values.into_iter().sum::<Q>(), Q::one());
    assert_eq!(values.iter().product::<Q>(), Q::new(1, 36));
    assert_eq!(values.into_iter().product::<Q>(), Q::new(1, 36));
}

#[test]
fn other_integer_types() {
    let x = Rational::<i8>::new(-128 + 1, 127);
    assert_eq!(x, Rational::from(-1));
    assert_eq!(
        Rational::<i8>::new(100, 3).cmp(&Rational::new(99, 3)),
        Ordering::Greater
    );
    assert_eq!(
        Rational::<i16>::new(i16::MAX, -(i16::MAX - 1)).numer(),
        -i16::MAX
    );
    assert_eq!(
        Rational::<i16>::new(i16::MAX, i16::MAX - 1)
            .cmp(&Rational::new(i16::MAX - 1, i16::MAX - 2)),
        Ordering::Less
    );
    assert_eq!(Rational::<i32>::new(6, -4), Rational::new(-3, 2));
    assert_eq!(
        Rational::<i32>::new(i32::MAX - 1, i32::MAX)
            .cmp(&Rational::new(i32::MAX - 2, i32::MAX - 1)),
        Ordering::Greater
    );
    let y = Rational::<i128>::new(i128::MAX, 2) * Rational::new(2, 3);
    assert_eq!((y.numer(), y.denom()), (i128::MAX, 3));
    assert_eq!(Rational::<isize>::new(3, -6).to_string(), "-1/2");
}

/// 比較の反復を数える。各反復で余りを 2 回求めるので、`%` の回数の半分を反復回数とする。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
struct Counted(i64);

impl Zero for Counted {
    fn zero() -> Self {
        Self(0)
    }
}

impl One for Counted {
    fn one() -> Self {
        Self(1)
    }
}

macro_rules! forward {
    ($trait:ident, $method:ident) => {
        impl $trait for Counted {
            type Output = Self;
            fn $method(self, rhs: Self) -> Self {
                Self(self.0.$method(rhs.0))
            }
        }
    };
}
forward!(Add, add);
forward!(Sub, sub);
forward!(Mul, mul);
forward!(Div, div);

impl Neg for Counted {
    type Output = Self;
    fn neg(self) -> Self {
        Self(-self.0)
    }
}

thread_local! { static REMS: Cell<u32> = const { Cell::new(0) }; }

impl Rem for Counted {
    type Output = Self;
    fn rem(self, rhs: Self) -> Self {
        REMS.set(REMS.get() + 1);
        Self(self.0 % rhs.0)
    }
}

#[test]
fn comparison_step_bound_on_fibonacci_ratios() {
    let mut fib = vec![1_i64, 1];
    while let Some(next) = fib[fib.len() - 1].checked_add(fib[fib.len() - 2]) {
        fib.push(next);
    }
    for k in 1..fib.len() - 2 {
        let x = Rational::new(Counted(fib[k + 1]), Counted(fib[k]));
        let y = Rational::new(Counted(fib[k + 2]), Counted(fib[k + 1]));
        REMS.set(0);
        let order = x.cmp(&y);
        let steps = REMS.get() / 2;
        assert_eq!(
            order,
            if k % 2 == 1 {
                Ordering::Greater
            } else {
                Ordering::Less
            },
            "k = {k}"
        );
        let bound = 1.45 * (fib[k] as f64).log2() + 2.0;
        assert!(f64::from(steps) <= bound, "k = {k}: {steps} > {bound}");
    }
}

/// n = 2·10^5 個の `Rational<i64>`（分子・分母の絶対値 ≤ 10^18）のソート。
/// 上限は release ビルドで 1 秒（`cargo test --release`）。dev プロファイルでは 10 秒とする。
/// 記録: Linux x86_64 のクラウド環境、rustc 1.97.0 で、release 約 0.1 秒。
#[test]
fn sorting_many_values_finishes_within_the_time_limit() {
    const N: usize = 200_000;
    const BOUND: u64 = 1_000_000_000_000_000_000;
    let limit = Duration::from_secs(if cfg!(debug_assertions) { 10 } else { 1 });
    let mut rng = XorShift(0x1234_5678_9abc_def1);
    let mut values: Vec<Q> = (0..N)
        .map(|_| {
            let num = (rng.next() % (2 * BOUND + 1)) as i64 - BOUND as i64;
            let den = (rng.next() % BOUND) as i64 + 1;
            Q::new(num, den)
        })
        .collect();
    let start = Instant::now();
    values.sort();
    let elapsed = start.elapsed();
    assert!(elapsed < limit, "ソートに {elapsed:?} かかった");
    assert!(
        values
            .windows(2)
            .all(|w| brute_cmp(parts(w[0]), parts(w[1])) != Ordering::Greater)
    );
}
