use competition::{BinaryPower, Fp, One, binary_pow_mul};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

struct XorShift(u64);

impl XorShift {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

const SEED: u64 = 0x2545_f491_4f6c_dd1d;
const RANDOM_CASES: usize = 100_000;

/// `value mod p` を `[0, p)` で返す愚直な計算。
fn naive_mod(value: i128, p: u32) -> u32 {
    value.rem_euclid(i128::from(p)) as u32
}

fn hash_of<T: Hash>(value: &T) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

/// 有効な `x`・`y` について、`Fp` の各演算を `i128` の愚直な剰余と比べる。
fn check_pair<const P: u32>(x: u32, y: u32, case: &str) {
    let (a, b) = (Fp::<P>::new(x), Fp::<P>::new(y));
    let (xi, yi) = (i128::from(x), i128::from(y));
    let context = format!("P = {P}, {case}x = {x}, y = {y}");
    assert_eq!((a + b).value(), naive_mod(xi + yi, P), "{context}");
    assert_eq!((a - b).value(), naive_mod(xi - yi, P), "{context}");
    assert_eq!((a * b).value(), naive_mod(xi * yi, P), "{context}");
    assert_eq!((-a).value(), naive_mod(-xi, P), "{context}");
    assert_eq!(a.cmp(&b), x.cmp(&y), "{context}");
    assert_eq!(a == b, x == y, "{context}");

    let mut assigned = a;
    assigned += b;
    assert_eq!(assigned, a + b, "{context}");
    assigned = a;
    assigned -= b;
    assert_eq!(assigned, a - b, "{context}");
    assigned = a;
    assigned *= b;
    assert_eq!(assigned, a * b, "{context}");

    if y != 0 {
        assert_eq!((a / b) * b, a, "{context}");
        assigned = a;
        assigned /= b;
        assert_eq!(assigned, a / b, "{context}");
    }
}

/// 有効な `x` について、3 種の逆元が一致し、逆元であることを確かめる。
fn check_inverse<const P: u32>(x: u32, case: &str) {
    let a = Fp::<P>::new(x);
    let context = format!("P = {P}, {case}x = {x}");
    if x == 0 {
        assert_eq!(a.checked_inv(), None, "{context}");
        return;
    }
    let inverse = a.inv();
    assert_eq!(a * inverse, Fp::ONE, "{context}");
    assert!(inverse.value() < P, "{context}");
    assert_eq!(a.inv_fermat(), inverse, "{context}");
    assert_eq!(a.checked_inv(), Some(inverse), "{context}");
}

/// `usize`・`isize` との演算が、`Fp::new` で写してからの演算と一致することを確かめる。
fn check_integer_ops<const P: u32>(x: u32, u: usize, i: isize, case: &str) {
    let a = Fp::<P>::new(x);
    let (fu, fi) = (Fp::<P>::new(u), Fp::<P>::new(i));
    let context = format!("P = {P}, {case}x = {x}, u = {u}, i = {i}");

    assert_eq!(a + u, a + fu, "{context}");
    assert_eq!(u + a, fu + a, "{context}");
    assert_eq!(a - u, a - fu, "{context}");
    assert_eq!(u - a, fu - a, "{context}");
    assert_eq!(a * u, a * fu, "{context}");
    assert_eq!(u * a, fu * a, "{context}");
    assert_eq!(a + i, a + fi, "{context}");
    assert_eq!(i + a, fi + a, "{context}");
    assert_eq!(a - i, a - fi, "{context}");
    assert_eq!(i - a, fi - a, "{context}");
    assert_eq!(a * i, a * fi, "{context}");
    assert_eq!(i * a, fi * a, "{context}");

    let mut assigned = a;
    assigned += u;
    assigned -= i;
    assigned *= u;
    assert_eq!(assigned, (a + fu - fi) * fu, "{context}");

    if fu != Fp::ZERO {
        assert_eq!(a / u, a / fu, "{context}");
        assigned = a;
        assigned /= u;
        assert_eq!(assigned, a / fu, "{context}");
    }
    if fi != Fp::ZERO {
        assert_eq!(a / i, a / fi, "{context}");
        assigned = a;
        assigned /= i;
        assert_eq!(assigned, a / fi, "{context}");
    }
    if a != Fp::ZERO {
        assert_eq!(u / a, fu / a, "{context}");
        assert_eq!(i / a, fi / a, "{context}");
    }
}

fn exhaustive<const P: u32>() {
    let integers: Vec<i64> = (-2 * i64::from(P)..=2 * i64::from(P)).collect();
    for x in 0..P {
        check_inverse::<P>(x, "");
        for y in 0..P {
            check_pair::<P>(x, y, "");
        }
        for &v in &integers {
            let u = v.unsigned_abs() as usize;
            check_integer_ops::<P>(x, u, v as isize, "");
        }
        for (u, i) in [
            (usize::MAX, isize::MIN),
            (usize::MAX - 1, isize::MAX),
            (P as usize, -(P as isize)),
        ] {
            check_integer_ops::<P>(x, u, i, "");
        }
    }
}

#[test]
fn exhaustive_small_primes() {
    exhaustive::<2>();
    exhaustive::<3>();
    exhaustive::<5>();
    exhaustive::<7>();
    exhaustive::<13>();
}

/// 上限付近の固定値。
fn boundary_values(p: u32) -> [u32; 6] {
    [0, 1, 2, p / 2, p - 2, p - 1]
}

fn fixed_large<const P: u32>() {
    assert_eq!(Fp::<P>::MODULUS, P);
    assert_eq!(Fp::<P>::ZERO.value(), 0);
    assert_eq!(Fp::<P>::ONE.value(), 1);
    assert_eq!(Fp::<P>::default(), Fp::ZERO);
    assert_eq!(<Fp<P> as One>::one(), Fp::ONE);
    assert_eq!((Fp::<P>::ZERO - Fp::ONE).value(), P - 1);
    assert_eq!(-Fp::<P>::ZERO, Fp::ZERO);

    let last = Fp::<P>::new(P - 1);
    assert_eq!((last + last).value(), P - 2);
    assert_eq!(last * last, Fp::ONE);
    assert_eq!(last.inv(), last);

    for x in boundary_values(P) {
        check_inverse::<P>(x, "");
        for y in boundary_values(P) {
            check_pair::<P>(x, y, "");
        }
        for (u, i) in [
            (0, 0),
            (P as usize, -(P as isize)),
            (P as usize - 1, -1),
            (usize::MAX, isize::MIN),
            (usize::MAX - 1, isize::MAX),
        ] {
            check_integer_ops::<P>(x, u, i, "");
        }
    }

    // From の境界値
    let signed: [i128; 9] = [
        i128::MIN,
        i64::MIN.into(),
        -i128::from(P),
        -1,
        0,
        i128::from(P) - 1,
        i128::from(P),
        i64::MAX.into(),
        i128::MAX,
    ];
    for v in signed {
        let expected = naive_mod(v, P);
        assert_eq!(Fp::<P>::new(v).value(), expected, "P = {P}, i128 {v}");
        if let Ok(v) = i64::try_from(v) {
            assert_eq!(Fp::<P>::new(v).value(), expected, "P = {P}, i64 {v}");
            assert_eq!(Fp::<P>::new(v as isize).value(), expected);
        }
        if let Ok(v) = i32::try_from(v) {
            assert_eq!(Fp::<P>::new(v).value(), expected, "P = {P}, i32 {v}");
        }
        if let Ok(v) = i8::try_from(v) {
            assert_eq!(Fp::<P>::new(v).value(), expected);
        }
        if let Ok(v) = i16::try_from(v) {
            assert_eq!(Fp::<P>::new(v).value(), expected);
        }
    }
    let unsigned: [u128; 7] = [
        0,
        u128::from(P) - 1,
        u128::from(P),
        u32::MAX.into(),
        u64::MAX.into(),
        usize::MAX as u128,
        u128::MAX,
    ];
    for v in unsigned {
        let expected = (v % u128::from(P)) as u32;
        assert_eq!(Fp::<P>::new(v).value(), expected, "P = {P}, u128 {v}");
        if let Ok(v) = u64::try_from(v) {
            assert_eq!(Fp::<P>::new(v).value(), expected, "P = {P}, u64 {v}");
            assert_eq!(Fp::<P>::new(v as usize).value(), expected);
        }
        if let Ok(v) = u32::try_from(v) {
            assert_eq!(Fp::<P>::new(v).value(), expected, "P = {P}, u32 {v}");
        }
    }
    assert_eq!(Fp::<P>::new(u8::MAX).value(), naive_mod(255, P));
    assert_eq!(Fp::<P>::new(u16::MAX).value(), naive_mod(65535, P));

    // 表示・ハッシュ
    assert_eq!(last.to_string(), (P - 1).to_string());
    assert_eq!(format!("{last:?}"), (P - 1).to_string());
    assert_eq!(hash_of(&Fp::<P>::new(-1)), hash_of(&last));
}

/// 各整数型の最小値・最大値などからの変換を `i128`・`u128` の愚直な剰余と比べる。
macro_rules! check_from_extremes {
    ($p:expr; signed: $($s:ty),*; unsigned: $($u:ty),*) => {
        $(
            for v in [<$s>::MIN, <$s>::MIN + 1, -1, 0, 1, <$s>::MAX - 1, <$s>::MAX] {
                let expected = naive_mod(v as i128, $p);
                assert_eq!(Fp::<$p>::from(v).value(), expected, "P = {}, {} {v}", $p, stringify!($s));
            }
        )*
        $(
            for v in [0, 1, <$u>::MAX - 1, <$u>::MAX] {
                let expected = (v as u128 % u128::from($p as u32)) as u32;
                assert_eq!(Fp::<$p>::from(v).value(), expected, "P = {}, {} {v}", $p, stringify!($u));
            }
        )*
    };
}

#[test]
fn from_extremes_of_every_integer_type() {
    check_from_extremes!(2147483647; signed: i8, i16, i32, i64, i128, isize; unsigned: u8, u16, u32, u64, u128, usize);
    check_from_extremes!(1000000007; signed: i8, i16, i32, i64, i128, isize; unsigned: u8, u16, u32, u64, u128, usize);
    check_from_extremes!(998244353; signed: i8, i16, i32, i64, i128, isize; unsigned: u8, u16, u32, u64, u128, usize);
    check_from_extremes!(2; signed: i8, i16, i32, i64, i128, isize; unsigned: u8, u16, u32, u64, u128, usize);
}

#[test]
fn fixed_large_primes() {
    fixed_large::<2147483647>();
    fixed_large::<1000000007>();
    fixed_large::<998244353>();
}

fn random<const P: u32>(seed: u64) {
    let mut rng = XorShift(seed);
    for case in 0..RANDOM_CASES {
        let x = (rng.next() % u64::from(P)) as u32;
        let y = (rng.next() % u64::from(P)) as u32;
        let u = rng.next() as usize;
        let i = rng.next() as isize;
        let raw = rng.next() as i64;
        let case_label = format!("seed = {seed:#x}, case = {case}, ");
        let context = format!("P = {P}, {case_label}");

        check_pair::<P>(x, y, &case_label);
        check_inverse::<P>(x, &case_label);
        check_integer_ops::<P>(x, u, i, &case_label);
        assert_eq!(
            Fp::<P>::new(raw).value(),
            naive_mod(raw.into(), P),
            "{context}raw = {raw}"
        );
    }
}

#[test]
fn random_large_primes() {
    random::<2147483647>(SEED);
    random::<1000000007>(SEED);
    random::<998244353>(SEED);
}

fn sum_and_product<const P: u32>() {
    let empty: [Fp<P>; 0] = [];
    assert_eq!(empty.iter().sum::<Fp<P>>(), Fp::ZERO);
    assert_eq!(empty.into_iter().sum::<Fp<P>>(), Fp::ZERO);
    assert_eq!(empty.iter().product::<Fp<P>>(), Fp::ONE);
    assert_eq!(empty.into_iter().product::<Fp<P>>(), Fp::ONE);

    let values: Vec<Fp<P>> = (1..=20).map(|v| Fp::new(i64::from(P) - v)).collect();
    let sum = values.iter().fold(0_i128, |acc, x| {
        (acc + i128::from(x.value())) % i128::from(P)
    });
    let product = values
        .iter()
        .fold(1_i128, |acc, x| acc * i128::from(x.value()) % i128::from(P));
    assert_eq!(values.iter().sum::<Fp<P>>().value(), sum as u32);
    assert_eq!(values.iter().copied().sum::<Fp<P>>().value(), sum as u32);
    assert_eq!(values.iter().product::<Fp<P>>().value(), product as u32);
    assert_eq!(
        values.iter().copied().product::<Fp<P>>().value(),
        product as u32
    );
}

#[test]
fn sum_and_product_of_iterators() {
    sum_and_product::<2147483647>();
    sum_and_product::<998244353>();
    sum_and_product::<2>();
}

fn powers<const P: u32>(seed: u64) {
    let mut rng = XorShift(seed);
    assert_eq!(binary_pow_mul(Fp::<P>::ZERO, 0), Fp::ONE);
    for case in 0..1000 {
        let base = Fp::<P>::new(rng.next());
        let context = format!("P = {P}, seed = {seed:#x}, case = {case}, base = {base}");
        assert_eq!(binary_pow_mul(base, 0), Fp::ONE, "{context}");

        // 愚直な繰り返し乗算と比べる
        let mut naive = Fp::ONE;
        let mut table = BinaryPower::new_mul(base);
        for exponent in 0..40 {
            assert_eq!(
                binary_pow_mul(base, exponent),
                naive,
                "{context}, exponent = {exponent}"
            );
            assert_eq!(
                table.pow(exponent),
                naive,
                "{context}, exponent = {exponent}"
            );
            naive *= base;
        }

        // 大きな指数で単発と固定底が一致する
        let exponent = rng.next();
        assert_eq!(
            table.pow(exponent),
            binary_pow_mul(base, exponent),
            "{context}, exponent = {exponent}"
        );

        // フェルマーの小定理
        if base != Fp::ZERO {
            assert_eq!(binary_pow_mul(base, u64::from(P - 1)), Fp::ONE, "{context}");
        }
    }
}

#[test]
fn powers_with_binary_power() {
    powers::<2147483647>(SEED);
    powers::<1000000007>(SEED);
    powers::<998244353>(SEED);
    powers::<2>(SEED);
    powers::<13>(SEED);
}

#[test]
#[should_panic(expected = "inverse of zero")]
fn inv_of_zero_panics() {
    Fp::<998244353>::ZERO.inv();
}

#[test]
#[should_panic(expected = "inverse of zero")]
fn inv_fermat_of_zero_panics() {
    Fp::<998244353>::ZERO.inv_fermat();
}

#[test]
#[should_panic(expected = "inverse of zero")]
fn division_by_zero_panics() {
    let _ = Fp::<998244353>::ONE / Fp::ZERO;
}

#[test]
#[should_panic(expected = "inverse of zero")]
fn division_by_zero_usize_panics() {
    let _ = Fp::<998244353>::ONE / 0usize;
}

#[test]
#[should_panic(expected = "inverse of zero")]
fn division_by_modulus_usize_panics() {
    let _ = Fp::<998244353>::ONE / 998244353usize;
}

#[test]
#[should_panic(expected = "inverse of zero")]
fn division_by_multiple_of_modulus_isize_panics() {
    let _ = Fp::<998244353>::ONE / -998244353isize;
}

#[test]
#[should_panic(expected = "inverse of zero")]
fn division_assign_by_zero_panics() {
    let mut value = Fp::<998244353>::ONE;
    value /= Fp::ZERO;
}
