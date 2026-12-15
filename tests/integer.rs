use competition::{
    IntegerExt, IntegerIteratorExt, One, Zero, ceil_div, floor_div, gcd, gcd_all, lcm, lcm_all,
};
use std::cell::Cell;
use std::ops::{Add, Div, Mul, Rem, Sub};

fn brute_gcd(a: i32, b: i32) -> i32 {
    (1..=a.abs().max(b.abs()))
        .rev()
        .find(|d| a % d == 0 && b % d == 0)
        .unwrap_or(0)
}

fn brute_lcm(a: i32, b: i32) -> i32 {
    if a == 0 || b == 0 {
        return 0;
    }
    (1..=b.abs())
        .map(|k| k * a.abs())
        .find(|m| m % b == 0)
        .unwrap()
}

#[test]
fn signed_bytes() {
    for a in i8::MIN..=i8::MAX {
        for b in i8::MIN..=i8::MAX {
            if a != i8::MIN && b != i8::MIN {
                assert_eq!(
                    i32::from(gcd(a, b)),
                    brute_gcd(a.into(), b.into()),
                    "{a}, {b}"
                );
                if let Ok(expected) = i8::try_from(brute_lcm(a.into(), b.into())) {
                    assert_eq!(lcm(a, b), expected, "{a}, {b}");
                }
            }
            if b != 0 && (a, b) != (i8::MIN, -1) {
                let (mut x, mut y) = (i16::from(a), i16::from(b));
                if y < 0 {
                    (x, y) = (-x, -y);
                }
                assert_eq!(i16::from(floor_div(a, b)), x.div_euclid(y), "{a}, {b}");
                assert_eq!(i16::from(ceil_div(a, b)), -(-x).div_euclid(y), "{a}, {b}");
            }
        }
    }
}

#[test]
fn unsigned_bytes() {
    for a in 0..=u8::MAX {
        for b in 0..=u8::MAX {
            assert_eq!(
                i32::from(gcd(a, b)),
                brute_gcd(a.into(), b.into()),
                "{a}, {b}"
            );
            if let Ok(expected) = u8::try_from(brute_lcm(a.into(), b.into())) {
                assert_eq!(lcm(a, b), expected, "{a}, {b}");
            }
            if b != 0 {
                assert_eq!(floor_div(a, b), a / b);
                assert_eq!(ceil_div(a, b), a.div_ceil(b));
            }
        }
    }
}

#[test]
fn near_maximum() {
    macro_rules! check {
        ($($t:ty),*) => { $({
            let m=<$t>::MAX;
            assert_eq!(gcd(m,m-1),1);
            assert_eq!(gcd(m,m),m);
            assert_eq!(lcm(m,m),m);
            assert_eq!(ceil_div(m,2),m/2+1);
        })* };
    }
    check!(
        i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize
    );
}

#[test]
fn sequences() {
    for (values, g, l) in [
        (&[][..], 0, 1),
        (&[-7], 7, 7),
        (&[0, 0], 0, 0),
        (&[6, 0, -9], 3, 0),
        (&[-4, 6, 10], 2, 60),
    ] {
        assert_eq!(gcd_all(values.iter().copied()), g);
        assert_eq!(lcm_all(values.iter().copied()), l);
        assert_eq!(values.iter().rev().copied().gcd_all(), g);
        assert_eq!(values.iter().rev().copied().lcm_all(), l);
    }
}

#[test]
fn random_sequences() {
    let mut seed = 0xbadc0ffee_u64;
    for _ in 0..2000 {
        let values: [i32; 4] = std::array::from_fn(|_| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed % 25) as i32 - 12
        });
        assert_eq!(
            gcd_all(values),
            values.into_iter().fold(0, brute_gcd),
            "{values:?}"
        );
        assert_eq!(
            lcm_all(values),
            values.into_iter().fold(1, brute_lcm),
            "{values:?}"
        );
    }
}

#[test]
fn methods() {
    let (a, b) = (-12_i32, 5);
    assert_eq!(a.gcd(b), gcd(a, b));
    assert_eq!(a.lcm(b), lcm(a, b));
    assert_eq!(a.floor_div(b), floor_div(a, b));
    assert_eq!(a.ceil_div(b), ceil_div(a, b));
}

#[test]
#[cfg(debug_assertions)]
#[should_panic]
fn lcm_overflow() {
    lcm(-64_i8, 3);
}

#[test]
fn invalid_division() {
    for div in [floor_div::<i32>, ceil_div] {
        assert!(std::panic::catch_unwind(|| div(1, 0)).is_err());
        assert!(std::panic::catch_unwind(|| div(i32::MIN, -1)).is_err());
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
struct Counted(u64);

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
    ($trait:ident,$method:ident) => {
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

thread_local! { static STEPS: Cell<u32> = const { Cell::new(0) }; }
impl Rem for Counted {
    type Output = Self;
    fn rem(self, rhs: Self) -> Self {
        STEPS.set(STEPS.get() + 1);
        Self(self.0 % rhs.0)
    }
}

#[test]
fn fibonacci_step_bound() {
    let (mut a, mut b) = (1_u64, 1_u64);
    while let Some(c) = a.checked_add(b) {
        (a, b) = (b, c);
    }
    STEPS.set(0);
    assert_eq!(gcd(Counted(a), Counted(b)), Counted(1));
    assert!(f64::from(STEPS.get()) <= 1.45 * (a as f64).log2() + 2.0);
}
