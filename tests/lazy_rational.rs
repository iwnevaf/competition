use competition::{
    Additive, Group, LazyRational, Monoid, Multiplicative, One, Rational, Zero, ceil_div,
    floor_div, gcd,
};
use std::cmp::Ordering;
use std::panic::catch_unwind;
use std::time::{Duration, Instant};

type L = LazyRational<i64>;
type Q = Rational<i64>;
const M: i64 = i64::MAX;

fn parts(x: L) -> (i128, i128) {
    (x.numer().into(), x.denom().into())
}

/// 値として等しいか（i128 の交差積で判定する）。
fn same_value((a, b): (i128, i128), (c, d): (i128, i128)) -> bool {
    a * d == c * b
}

fn brute_cmp((a, b): (i128, i128), (c, d): (i128, i128)) -> Ordering {
    debug_assert!(b > 0 && d > 0);
    (a * d).cmp(&(c * b))
}

struct XorShift(u64);

impl XorShift {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    /// `-bound..=bound` の一様な値。
    fn signed(&mut self, bound: u64) -> i64 {
        (self.next() % (2 * bound + 1)) as i64 - bound as i64
    }

    /// `1..=bound` の一様な値。
    fn positive(&mut self, bound: u64) -> i64 {
        (self.next() % bound) as i64 + 1
    }
}

#[test]
fn normalizes_only_the_sign() {
    assert_eq!(L::new(1, -2), L::new(-1, 2));
    assert_eq!((L::new(1, -2).numer(), L::new(1, -2).denom()), (-1, 2));
    assert_eq!((L::new(-6, -4).numer(), L::new(-6, -4).denom()), (6, 4));
    for zero in [L::new(0, 5), L::new(0, -3), L::new(0, 1)] {
        assert_eq!(zero, L::zero());
        assert!(zero.denom() > 0);
    }
    assert_eq!(L::new(0, -3).denom(), 3);
    assert_eq!(L::default(), L::zero());
    assert_eq!(L::from(7), L::new(7, 1));
    assert_eq!(L::from_integer(-3), L::new(6, -2));
    assert_eq!(L::checked_new(2, -4).map(parts), Some((-2, 4)));
}

#[test]
fn unreduced_values_are_equal() {
    let (x, y) = (L::new(2, 4), L::new(1, 2));
    assert_eq!(x, y);
    assert_eq!(x.cmp(&y), Ordering::Equal);
    assert_eq!(x.partial_cmp(&y), Some(Ordering::Equal));
    assert_eq!((x.numer(), x.denom()), (2, 4));
    assert_eq!(L::new(-6, -4), L::new(3, 2));
    assert_ne!(L::new(2, 4), L::new(2, 3));
}

#[test]
fn zero_denominator_panics() {
    assert!(L::checked_new(1, 0).is_none());
    assert!(L::checked_new(0, 0).is_none());
    assert!(catch_unwind(|| L::new(1, 0)).is_err());
    assert!(catch_unwind(|| L::new(1, 2) / L::zero()).is_err());
    // 約分していない 0（0/5）も 0 として扱う。
    assert!(catch_unwind(|| L::new(1, 2) / L::new(0, 5)).is_err());
    assert!(catch_unwind(|| L::new(0, 5).recip()).is_err());
    assert!(catch_unwind(|| L::new(1, 2) / 0).is_err());
    assert!(catch_unwind(|| L::zero().recip()).is_err());
    assert!(
        catch_unwind(|| {
            let mut x = L::one();
            x /= 0;
            x
        })
        .is_err()
    );
    assert!(
        catch_unwind(|| {
            let mut x = L::one();
            x /= L::zero();
            x
        })
        .is_err()
    );
}

#[test]
fn display_keeps_the_stored_form() {
    assert_eq!(L::new(2, -4).to_string(), "-2/4");
    assert_eq!(L::from(3).to_string(), "3/1");
    assert_eq!(format!("{:?}", L::new(0, -7)), "0/7");
}

#[test]
fn denominator_stays_positive() {
    let x = L::new(3, 4);
    for y in [
        x / L::new(-1, 2),
        x / L::new(1, -2),
        x / -2,
        L::new(-3, 4).recip(),
        L::new(3, -4).recip(),
        (x / -3) / L::new(-5, 7),
    ] {
        assert!(y.denom() > 0, "{y}");
    }
    assert_eq!(parts(x / L::new(-1, 2)), (-6, 4));
    assert_eq!(parts(x / -2), (-3, 8));
    assert_eq!(parts(L::new(-3, 4).recip()), (-4, 3));
}

/// 小さい値の全組み合わせ。結果の分子・分母が公式どおりで、値が愚直解と等しいこと。
#[test]
fn small_values_match_brute_force() {
    let mut values = Vec::new();
    for num in -30..=30_i64 {
        for den in (-30..=30_i64).filter(|&d| d != 0) {
            let x = L::new(num, den);
            let (n, d) = if den < 0 { (-num, -den) } else { (num, den) };
            assert_eq!((x.numer(), x.denom()), (n, d), "new({num}, {den})");
            assert_eq!(x.floor(), floor_div(num, den), "floor {num}/{den}");
            assert_eq!(x.ceil(), ceil_div(num, den), "ceil {num}/{den}");
            assert_eq!(parts(-x), (-i128::from(n), i128::from(d)));
            assert_eq!(parts(x.abs()), (i128::from(n.abs()), i128::from(d)));
            if num != 0 {
                // 公式どおり d/n（n < 0 なら符号を分子へ移す）で、値も逆数であること。
                let r = x.recip();
                let expected = if n > 0 { (d, n) } else { (-d, -n) };
                assert_eq!(
                    parts(r),
                    (expected.0.into(), expected.1.into()),
                    "recip {x}"
                );
                assert!(same_value(parts(r * x), (1, 1)));
            }
            let reduced = x.reduce();
            assert!(reduced.denom() > 0);
            assert_eq!(gcd(reduced.numer(), reduced.denom()), 1);
            assert!(same_value(parts(reduced), parts(x)));
            assert_eq!(parts(reduced), parts(L::from(Q::from(x))));
            if den > 0 {
                values.push(x);
            }
        }
    }

    for &x in &values {
        let (a, b) = parts(x);
        for &y in &values {
            let (c, d) = parts(y);
            let context = format!("{x}, {y}");
            assert_eq!(parts(x + y), (a * d + c * b, b * d), "+ {context}");
            assert_eq!(parts(x - y), (a * d - c * b, b * d), "- {context}");
            assert_eq!(parts(x * y), (a * c, b * d), "* {context}");
            if c != 0 {
                // 公式どおり (a·d)/(b·c)（c < 0 なら符号を分子へ移す）で、値も愚直解と等しいこと。
                let quotient = x / y;
                let expected = if c > 0 {
                    (a * d, b * c)
                } else {
                    (-(a * d), -(b * c))
                };
                assert_eq!(parts(quotient), expected, "/ {context}");
                assert!(same_value(parts(quotient * y), (a, b)), "/ {context}");
            }
            let order = x.cmp(&y);
            assert_eq!(order, brute_cmp((a, b), (c, d)), "cmp {context}");
            assert_eq!(x.partial_cmp(&y), Some(order));
            assert_eq!(order == Ordering::Equal, x == y, "{context}");
        }
    }
}

#[test]
fn integer_right_hand_side_matches_from_integer() {
    for num in -12..=12_i64 {
        for den in 1..=12_i64 {
            let x = L::new(num, den);
            for n in -12..=12_i64 {
                let q = L::from_integer(n);
                assert_eq!(parts(x + n), (i128::from(num + n * den), den.into()));
                assert_eq!(parts(x - n), (i128::from(num - n * den), den.into()));
                assert_eq!(parts(x * n), (i128::from(num * n), den.into()));
                assert_eq!(x + n, x + q, "{x} + {n}");
                assert_eq!(x - n, x - q, "{x} - {n}");
                assert_eq!(x * n, x * q, "{x} * {n}");
                if n != 0 {
                    assert_eq!(x / n, x / q, "{x} / {n}");
                    // 公式どおり a/(b·n)（n < 0 なら符号を分子へ移す）。
                    let expected = if n > 0 {
                        (num, den * n)
                    } else {
                        (-num, -(den * n))
                    };
                    assert_eq!(
                        parts(x / n),
                        (expected.0.into(), expected.1.into()),
                        "{x} / {n}"
                    );
                }

                // 複合代入 8 通りを、演算子の形と同じ結果になることで確かめる。
                let mut y = x;
                y += n;
                assert_eq!(parts(y), parts(x + n));
                y = x;
                y -= n;
                assert_eq!(parts(y), parts(x - n));
                y = x;
                y += q;
                assert_eq!(parts(y), parts(x + q));
                y = x;
                y -= q;
                assert_eq!(parts(y), parts(x - q));
                y = x;
                y *= n;
                assert_eq!(parts(y), parts(x * n));
                y = x;
                y *= q;
                assert_eq!(parts(y), parts(x * q));
                if n != 0 {
                    y = x;
                    y /= n;
                    assert_eq!(parts(y), parts(x / n));
                    y = x;
                    y /= q;
                    assert_eq!(parts(y), parts(x / q));
                }
            }
        }
    }
}

#[test]
fn near_type_limits() {
    let min = i64::MIN + 1;
    assert_eq!(parts(L::new(min, M)), (min.into(), M.into()));
    assert_eq!(parts(L::new(M, min)), (min.into(), M.into()));
    assert_eq!(L::new(min, M), L::from(-1));
    assert_eq!(L::new(min, 2).floor(), floor_div(min, 2));
    assert_eq!(L::new(min, 2).ceil(), ceil_div(min, 2));
    assert_eq!(parts(L::new(min, 2).abs()), (M.into(), 2));
    assert_eq!(parts(-L::new(M, 3)), (min.into(), 3));
    assert_eq!(L::from(min).cmp(&L::from(M)), Ordering::Less);
    assert_eq!(L::new(1, M).floor(), 0);
    assert_eq!(L::new(1, M).ceil(), 1);
    assert_eq!(L::new(-1, M).floor(), -1);
    assert_eq!(parts(L::new(min, 1).recip()), (-1, M.into()));
    assert_eq!(parts(L::new(M - 1, M).reduce()), ((M - 1).into(), M.into()));
    assert_eq!(parts(L::new(M - 1, 2).reduce()), (((M - 1) / 2).into(), 1));
}

/// 交差積がちょうど i64::MAX になる比較（M = 7·1317624576693539401）。
#[test]
fn comparison_at_the_cross_product_limit() {
    let seventh = M / 7;
    assert_eq!(seventh * 7, M);
    let cases = [
        // a·d = M、c·b = M − 1
        (L::new(seventh, 1), L::new(M - 1, 7), Ordering::Greater),
        // a·d = M、c·b = 1
        (L::new(7, 1), L::new(1, seventh), Ordering::Greater),
        // a·d = c·b = M
        (L::new(7, 7), L::new(seventh, seventh), Ordering::Equal),
        // 負の側: a·d = −M、c·b = −(M − 1)
        (L::new(-seventh, 1), L::new(-(M - 1), 7), Ordering::Less),
    ];
    for (x, y, expected) in cases {
        assert_eq!(x.cmp(&y), expected, "{x}, {y}");
        assert_eq!(y.cmp(&x), expected.reverse(), "{y}, {x}");
        assert_eq!(x == y, expected == Ordering::Equal);
    }
}

/// |num|, den ≤ 10^9 の乱択で、比較と四則の値が Rational と一致すること。
#[test]
fn random_values_match_rational() {
    const BOUND: u64 = 1_000_000_000;
    for seed in 1..=20u64 {
        let mut rng = XorShift(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
        for _ in 0..2_000 {
            let (a, b) = (rng.signed(BOUND), rng.positive(BOUND));
            let (c, d) = (rng.signed(BOUND), rng.positive(BOUND));
            let (x, y) = (L::new(a, b), L::new(c, d));
            let (qx, qy) = (Q::new(a, b), Q::new(c, d));
            let context = format!("seed = {seed}: {x}, {y}");
            assert_eq!(x.cmp(&y), qx.cmp(&qy), "{context}");
            assert_eq!(x == y, qx == qy, "{context}");
            // 分子・分母が 10^9 以下なので、四則の途中の値は 2·10^18 未満で i64 に収まる。
            assert_eq!(Q::from(x + y), qx + qy, "{context}");
            assert_eq!(Q::from(x - y), qx - qy, "{context}");
            assert_eq!(Q::from(x * y), qx * qy, "{context}");
            if c != 0 {
                assert_eq!(Q::from(x / y), qx / qy, "{context}");
            }
        }
    }
}

#[cfg(debug_assertions)]
#[test]
fn overflowing_results_panic_in_debug() {
    // 分子の和 1·M + 1·M があふれる（約分した結果 2/M は収まる）。
    assert!(catch_unwind(|| L::new(1, M) + L::new(1, M)).is_err());
    // 分子は 0 で収まり、分母の積 M·M だけがあふれる（結果 0 は収まる）。
    assert!(catch_unwind(|| L::new(1, M) - L::new(1, M)).is_err());
    assert!(catch_unwind(|| L::new(0, M) + L::new(0, M)).is_err());
    // 分子の積 M·2 があふれる（約分した結果 1 は収まる）。
    assert!(catch_unwind(|| L::new(M, 2) * L::new(2, M)).is_err());
    // n·b = M·2 があふれる。
    assert!(catch_unwind(|| L::new(1, 2) + M).is_err());
    // 比較の交差積があふれる。
    assert!(catch_unwind(|| L::new(M, 2).cmp(&L::new(M - 1, 3))).is_err());
}

#[test]
fn conversions_between_types() {
    for num in -20..=20_i64 {
        for den in (-20..=20_i64).filter(|&d| d != 0) {
            let l = L::new(num, den);
            let q = Q::from(l);
            assert_eq!(
                (q.numer(), q.denom()),
                (l.reduce().numer(), l.reduce().denom())
            );
            assert_eq!(q, Q::new(num, den));
            let back = L::from(q);
            assert_eq!((back.numer(), back.denom()), (q.numer(), q.denom()));
            assert_eq!(Q::from(back), q);
            let into: Q = l.into();
            assert_eq!(into, q);
        }
    }
}

/// LazyRational で計算して Rational に変換した値と、Rational で計算した値が一致すること。
/// 約分せずに演算を重ねる場合と、毎回 `reduce` する場合の両方を試す。
/// 分子・分母が 30 以下で 4 回なので、約分しなくても分子の絶対値は 4·30^4、分母は 30^4 以下で、i64 に収まる。
#[test]
fn lazy_computation_matches_rational_computation() {
    let mut rng = XorShift(0x0bad_c0de_1234_5678);
    for _ in 0..2_000 {
        let mut lazy = L::zero();
        let mut reduced = L::zero();
        let mut exact = Q::zero();
        for _ in 0..4 {
            let (a, b) = (rng.signed(30), rng.positive(30));
            match rng.next() % 4 {
                0 => {
                    lazy += L::new(a, b);
                    reduced += L::new(a, b);
                    exact += Q::new(a, b);
                }
                1 => {
                    lazy -= L::new(a, b);
                    reduced -= L::new(a, b);
                    exact -= Q::new(a, b);
                }
                2 => {
                    lazy *= L::new(a, b);
                    reduced *= L::new(a, b);
                    exact *= Q::new(a, b);
                }
                _ if a != 0 => {
                    lazy /= L::new(a, b);
                    reduced /= L::new(a, b);
                    exact /= Q::new(a, b);
                }
                _ => {}
            }
            reduced = reduced.reduce();
        }
        assert_eq!(Q::from(lazy), exact, "{lazy}");
        assert_eq!(Q::from(reduced), exact, "{reduced}");
    }
    let values = [L::new(1, 2), L::new(1, 3), L::new(1, 6)];
    assert_eq!(Q::from(values.iter().sum::<L>()), Q::one());
    assert_eq!(Q::from(values.into_iter().product::<L>()), Q::new(1, 36));
}

#[test]
fn algebraic_structures() {
    let x = L::new(-6, 8);
    let additive = Additive::<L>::new();
    assert_eq!(additive.identity(), L::zero());
    assert_eq!(additive.op(&x, &additive.inv(&x)), L::zero());
    assert_eq!(additive.op(&x, &additive.identity()), x);
    let multiplicative = Multiplicative::<L>::new();
    assert_eq!(multiplicative.identity(), L::one());
    assert_eq!(multiplicative.op(&x, &x.recip()), L::one());

    assert_eq!(std::iter::empty::<L>().sum::<L>(), L::zero());
    assert_eq!(std::iter::empty::<L>().product::<L>(), L::one());
    let values = [L::new(1, 2), L::new(1, 3), L::new(1, 6)];
    assert_eq!(values.iter().sum::<L>(), L::one());
    assert_eq!(values.into_iter().sum::<L>(), L::one());
    assert_eq!(parts(values.iter().product::<L>()), (1, 36));
    assert_eq!(parts(values.into_iter().product::<L>()), (1, 36));
}

#[test]
fn other_integer_types() {
    assert_eq!(LazyRational::<i8>::new(-127, 127), LazyRational::from(-1));
    assert_eq!(LazyRational::<i8>::new(10, -12).denom(), 12);
    assert_eq!(
        LazyRational::<i16>::new(181, 1).cmp(&LazyRational::new(1, 181)),
        Ordering::Greater
    );
    assert_eq!(LazyRational::<i32>::new(6, -4), LazyRational::new(-3, 2));
    let x = LazyRational::<i128>::new(10_i128.pow(18), 3);
    assert_eq!(
        x.cmp(&LazyRational::new(10_i128.pow(18) - 1, 3)),
        Ordering::Greater
    );
    assert_eq!(LazyRational::<isize>::new(3, -6).to_string(), "-3/6");
    assert_eq!(
        Rational::from(LazyRational::<isize>::new(3, -6)).to_string(),
        "-1/2"
    );
}

/// n = 2·10^5 個の `LazyRational<i64>`（分子・分母の絶対値 ≤ 10^9）のソート。
/// 上限は release ビルドで 1 秒（`cargo test --release`）。dev プロファイルでは 10 秒とする。
/// 記録: Linux x86_64 のクラウド環境（4 コア）、rustc 1.97.0 で、release 約 0.008 秒。
#[test]
fn sorting_many_values_finishes_within_the_time_limit() {
    const N: usize = 200_000;
    const BOUND: u64 = 1_000_000_000;
    let limit = Duration::from_secs(if cfg!(debug_assertions) { 10 } else { 1 });
    let mut rng = XorShift(0x1234_5678_9abc_def1);
    let mut values: Vec<L> = (0..N)
        .map(|_| L::new(rng.signed(BOUND), rng.positive(BOUND)))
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
