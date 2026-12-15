use competition::{Additive, Bounded, Commutative, Fp, Group, Max, Min, Monoid, Zero, binary_pow};
use std::fmt::Debug;

struct XorShift(u64);

impl XorShift {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn next_u128(&mut self) -> u128 {
        (u128::from(self.next()) << 64) | u128::from(self.next())
    }
}

/// 結合則と左右単位元を、`values` の全ての組・三つ組で確かめる。
fn check_monoid<M: Monoid>(monoid: &M, values: &[M::Value], context: &str)
where
    M::Value: PartialEq + Debug,
{
    let e = monoid.identity();
    for a in values {
        assert_eq!(&monoid.op(&e, a), a, "{context}: 左単位元 a = {a:?}");
        assert_eq!(&monoid.op(a, &e), a, "{context}: 右単位元 a = {a:?}");
        for b in values {
            for c in values {
                assert_eq!(
                    monoid.op(&monoid.op(a, b), c),
                    monoid.op(a, &monoid.op(b, c)),
                    "{context}: 結合則 a = {a:?}, b = {b:?}, c = {c:?}"
                );
            }
        }
    }
}

/// 上に加えて可換性を確かめる。
fn check_commutative<M: Commutative>(monoid: &M, values: &[M::Value], context: &str)
where
    M::Value: PartialEq + Debug,
{
    check_monoid(monoid, values, context);
    for a in values {
        for b in values {
            assert_eq!(
                monoid.op(a, b),
                monoid.op(b, a),
                "{context}: 可換性 a = {a:?}, b = {b:?}"
            );
        }
    }
}

/// 上に加えて逆元を確かめる。
fn check_group<M: Group + Commutative>(monoid: &M, values: &[M::Value], context: &str)
where
    M::Value: PartialEq + Debug,
{
    check_commutative(monoid, values, context);
    let e = monoid.identity();
    for a in values {
        let inverse = monoid.inv(a);
        assert_eq!(monoid.op(a, &inverse), e, "{context}: a・inv(a), a = {a:?}");
        assert_eq!(monoid.op(&inverse, a), e, "{context}: inv(a)・a, a = {a:?}");
    }
}

/// 結合則の検査で足し算がオーバーフローしない、絶対値が `MAX / 4` 以下の乱択値（最小値は含まない）。
fn small_values<T: TryFrom<i128> + Debug>(
    rng: &mut XorShift,
    count: usize,
    bound: u128,
    signed: bool,
) -> Vec<T> {
    (0..count)
        .map(|_| {
            let magnitude = (rng.next_u128() % (bound + 1)) as i128;
            let value = if signed && rng.next() % 2 == 1 {
                -magnitude
            } else {
                magnitude
            };
            T::try_from(value).ok().expect("範囲内")
        })
        .collect()
}

/// 符号付き整数の加法は群になる。最小値は含めない。
fn check_signed<T>(values: &[T], context: &str)
where
    T: Zero + Clone + std::ops::Add<Output = T> + std::ops::Neg<Output = T> + PartialEq + Debug,
{
    check_group(&Additive::<T>::new(), values, context);
}

/// 符号なし整数の加法は群にならないので、可換モノイドだけを確かめる。
fn check_unsigned<T>(values: &[T], context: &str)
where
    T: Zero + Clone + std::ops::Add<Output = T> + PartialEq + Debug,
{
    check_commutative(&Additive::<T>::new(), values, context);
}

macro_rules! integer_tests {
    ($($module:ident: $t:ty, $signed:expr, $check:ident;)*) => {
        $(
            mod $module {
                use super::*;

                const BOUND: u128 = (<$t>::MAX as u128) / 4;

                #[test]
                fn zero_and_bounded() {
                    assert_eq!(<$t as Zero>::zero(), 0);
                    assert_eq!(<$t as Bounded>::MIN, <$t>::MIN);
                    assert_eq!(<$t as Bounded>::MAX, <$t>::MAX);
                }

                #[test]
                fn additive_fixed() {
                    let bound = BOUND as i128;
                    let mut values: Vec<$t> = [0, 1, 2, bound]
                        .into_iter()
                        .map(|v| <$t>::try_from(v).unwrap())
                        .collect();
                    if $signed {
                        values.extend([-1, -2, -bound].map(|v| <$t>::try_from(v).unwrap()));
                    }
                    let monoid = Additive::<$t>::new();
                    check_commutative(&monoid, &values, stringify!($module));
                    $check(&values, stringify!($module));
                    assert_eq!(monoid.identity(), 0);
                }

                #[test]
                fn additive_random() {
                    for seed in 1..=20u64 {
                        let mut rng = XorShift(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
                        let values: Vec<$t> = small_values(&mut rng, 12, BOUND, $signed);
                        let context = format!("{} seed = {seed}", stringify!($module));
                        check_commutative(&Additive::<$t>::new(), &values, &context);
                        $check(&values, &context);
                    }
                }

                #[test]
                fn min_max_fixed() {
                    let values = [<$t>::MIN, <$t>::MIN + 1, 0, 1, <$t>::MAX - 1, <$t>::MAX];
                    check_commutative(&Min::<$t>::new(), &values, stringify!($module));
                    check_commutative(&Max::<$t>::new(), &values, stringify!($module));
                    assert_eq!(Min::<$t>::new().identity(), <$t>::MAX);
                    assert_eq!(Max::<$t>::new().identity(), <$t>::MIN);
                    // 同じ値どうし、空の畳み込み
                    for v in values {
                        assert_eq!(Min::<$t>::new().op(&v, &v), v);
                        assert_eq!(Max::<$t>::new().op(&v, &v), v);
                    }
                    let empty = std::iter::empty::<$t>();
                    assert_eq!(empty.fold(Min::<$t>::new().identity(), |x, y| x.min(y)), <$t>::MAX);
                }

                #[test]
                fn min_max_random() {
                    for seed in 1..=20u64 {
                        let mut rng = XorShift(seed.wrapping_mul(0x2545_f491_4f6c_dd1d) | 1);
                        let mut values: Vec<$t> =
                            (0..12).map(|_| rng.next_u128() as $t).collect();
                        values.extend([<$t>::MIN, <$t>::MAX]);
                        let context = format!("{} seed = {seed}", stringify!($module));
                        check_commutative(&Min::<$t>::new(), &values, &context);
                        check_commutative(&Max::<$t>::new(), &values, &context);
                        let min = values.iter().fold(Min::<$t>::new().identity(), |x, y| Min::<$t>::new().op(&x, y));
                        let max = values.iter().fold(Max::<$t>::new().identity(), |x, y| Max::<$t>::new().op(&x, y));
                        assert_eq!(min, *values.iter().min().unwrap(), "{context}");
                        assert_eq!(max, *values.iter().max().unwrap(), "{context}");
                    }
                }
            }
        )*
    };
}

integer_tests! {
    int_i8: i8, true, check_signed;
    int_i16: i16, true, check_signed;
    int_i32: i32, true, check_signed;
    int_i64: i64, true, check_signed;
    int_i128: i128, true, check_signed;
    int_isize: isize, true, check_signed;
    int_u8: u8, false, check_unsigned;
    int_u16: u16, false, check_unsigned;
    int_u32: u32, false, check_unsigned;
    int_u64: u64, false, check_unsigned;
    int_u128: u128, false, check_unsigned;
    int_usize: usize, false, check_unsigned;
}

type Mint = Fp<998_244_353>;

#[test]
fn fp_zero_and_additive_group() {
    assert_eq!(<Mint as Zero>::zero(), Mint::ZERO);
    assert_eq!(Additive::<Mint>::new().identity(), Mint::ZERO);
    let fixed: Vec<Mint> = [0u32, 1, 2, 998_244_352, 499_122_177]
        .into_iter()
        .map(Mint::new)
        .collect();
    check_group(&Additive::<Mint>::new(), &fixed, "Fp fixed");
    for seed in 1..=20u64 {
        let mut rng = XorShift(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
        let values: Vec<Mint> = (0..12).map(|_| Mint::new(rng.next())).collect();
        check_group(
            &Additive::<Mint>::new(),
            &values,
            &format!("Fp seed = {seed}"),
        );
    }
}

#[test]
fn zero_sized_and_traits() {
    assert_eq!(size_of::<Additive<i64>>(), 0);
    assert_eq!(size_of::<Min<u8>>(), 0);
    assert_eq!(size_of::<Max<Mint>>(), 0);
    let a = Additive::<i64>::default();
    let b = a;
    assert_eq!(format!("{a:?} {b:?}"), "Additive Additive");
    assert_eq!(
        format!("{:?} {:?}", Min::<i32>::new(), Max::<i32>::new()),
        "Min Max"
    );
}

/// 比較に使うキーだけで順序を決め、区別できる値を持つ型。
#[derive(Clone, Debug, PartialEq, Eq)]
struct Tagged(u8, char);

impl PartialOrd for Tagged {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Tagged {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.cmp(&other.0)
    }
}

impl Bounded for Tagged {
    const MIN: Self = Tagged(0, '-');
    const MAX: Self = Tagged(u8::MAX, '+');
}

#[test]
fn min_max_tie_breaking() {
    let (a, b) = (Tagged(5, 'l'), Tagged(5, 'r'));
    assert_eq!(Min::new().op(&a, &b), a);
    assert_eq!(Max::new().op(&a, &b), b);
}

/// x ↦ a·x + b を左から先に適用する合成。非可換なモノイド。
struct Compose;

impl Monoid for Compose {
    type Value = (Mint, Mint);

    fn identity(&self) -> (Mint, Mint) {
        (Mint::ONE, Mint::ZERO)
    }

    fn op(&self, f: &(Mint, Mint), g: &(Mint, Mint)) -> (Mint, Mint) {
        (f.0 * g.0, g.0 * f.1 + g.1)
    }
}

#[test]
fn non_commutative_monoid_keeps_order() {
    let apply = |f: (Mint, Mint), x: Mint| f.0 * x + f.1;
    let mut rng = XorShift(0x1234_5678_9abc_def1);
    let values: Vec<(Mint, Mint)> = (0..10)
        .map(|_| (Mint::new(rng.next()), Mint::new(rng.next())))
        .collect();
    check_monoid(&Compose, &values, "Compose");
    let mut differs = false;
    for &f in &values {
        for &g in &values {
            let x = Mint::new(rng.next());
            assert_eq!(apply(Compose.op(&f, &g), x), apply(g, apply(f, x)));
            differs |= Compose.op(&f, &g) != Compose.op(&g, &f);
        }
    }
    assert!(differs, "非可換な例が見つからない");
}

#[test]
fn works_with_binary_pow() {
    assert_eq!(binary_pow(7i64, 5, Additive::new()), 35);
    assert_eq!(binary_pow(7i64, 0, Additive::new()), 0);
    assert_eq!(binary_pow(7i64, 9, Min::new()), 7);
    assert_eq!(binary_pow(7i64, 0, Min::new()), i64::MAX);
    assert_eq!(binary_pow(-7i64, 3, Max::new()), -7);
    assert_eq!(binary_pow(-7i64, 0, Max::new()), i64::MIN);
}
