use competition::{Monoid, Multiplicative, One};

struct XorShift(u64);

impl XorShift {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

/// 3 乗が `max` 以下になる最大の非負整数。
fn cube_root_floor(max: u128) -> u128 {
    let mut root = (max as f64).cbrt() as u128 + 1;
    while root
        .checked_mul(root)
        .and_then(|square| square.checked_mul(root))
        .is_none_or(|cube| cube > max)
    {
        root -= 1;
    }
    root
}

/// 3 つの積がオーバーフローしない範囲で乱択し、結合則と左右単位元を確かめる。
macro_rules! check_multiplicative_laws {
    ($name:ident, $t:ty, $signed:expr) => {
        #[test]
        fn $name() {
            let monoid = Multiplicative::<$t>::new();
            assert_eq!(<$t as One>::one(), 1);
            assert_eq!(monoid.identity(), 1);
            for value in [<$t>::MIN, 0, 1, <$t>::MAX] {
                assert_eq!(monoid.op(&monoid.identity(), &value), value);
                assert_eq!(monoid.op(&value, &monoid.identity()), value);
            }

            let bound = cube_root_floor(<$t>::MAX as u128) as u64;
            let mut rng = XorShift(0x2545_f491_4f6c_dd1d ^ bound);
            let mut sample = || -> $t {
                let magnitude = rng.next() % (bound + 1);
                if $signed && rng.next() % 2 == 1 {
                    (magnitude as i128).wrapping_neg() as $t
                } else {
                    magnitude as $t
                }
            };
            for _ in 0..1000 {
                let (a, b, c) = (sample(), sample(), sample());
                assert_eq!(
                    monoid.op(&monoid.op(&a, &b), &c),
                    monoid.op(&a, &monoid.op(&b, &c)),
                    "{a}, {b}, {c}"
                );
                assert_eq!(monoid.op(&monoid.identity(), &a), a);
                assert_eq!(monoid.op(&a, &monoid.identity()), a);
            }
        }
    };
}

check_multiplicative_laws!(multiplicative_i8, i8, true);
check_multiplicative_laws!(multiplicative_i16, i16, true);
check_multiplicative_laws!(multiplicative_i32, i32, true);
check_multiplicative_laws!(multiplicative_i64, i64, true);
check_multiplicative_laws!(multiplicative_i128, i128, true);
check_multiplicative_laws!(multiplicative_isize, isize, true);
check_multiplicative_laws!(multiplicative_u8, u8, false);
check_multiplicative_laws!(multiplicative_u16, u16, false);
check_multiplicative_laws!(multiplicative_u32, u32, false);
check_multiplicative_laws!(multiplicative_u64, u64, false);
check_multiplicative_laws!(multiplicative_u128, u128, false);
check_multiplicative_laws!(multiplicative_usize, usize, false);

#[test]
fn multiplicative_is_zero_sized() {
    assert_eq!(size_of::<Multiplicative<u64>>(), 0);
    assert_eq!(size_of::<Multiplicative<i128>>(), 0);
}

#[test]
fn bounds_keep_triple_products_in_range() {
    assert_eq!(cube_root_floor(i8::MAX as u128), 5);
    assert_eq!(cube_root_floor(u8::MAX as u128), 6);
    assert_eq!(cube_root_floor(u64::MAX as u128), 2_642_245);
    let root = cube_root_floor(u128::MAX);
    assert!(root.checked_pow(3).is_some());
    assert!((root + 1).checked_pow(3).is_none());
}
