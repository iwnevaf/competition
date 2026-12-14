use competition::{BinaryPower, binary_pow};
use std::cell::Cell;
use std::ops::Mul;
use std::rc::Rc;

#[test]
fn handles_zero_one_and_the_largest_exponent() {
    for (base, exponent, expected) in [
        (0_i64, 0, 1),
        (0, 1, 0),
        (-3, 1, -3),
        (-3, 4, 81),
        (-3, 5, -243),
        (-1, u64::MAX - 1, 1),
        (-1, u64::MAX, -1),
    ] {
        assert_eq!(binary_pow(base, exponent, 1), expected);
        assert_eq!(BinaryPower::new(base, 1).pow(exponent), expected);
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Affine {
    scale: u64,
    shift: u64,
}

impl Affine {
    const MODULUS: u64 = 97;
    const IDENTITY: Self = Self { scale: 1, shift: 0 };

    fn apply(self, value: u64) -> u64 {
        (self.scale * value + self.shift) % Self::MODULUS
    }
}

impl Mul for Affine {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        Self {
            scale: self.scale * rhs.scale % Self::MODULUS,
            shift: self.apply(rhs.shift),
        }
    }
}

#[test]
fn composes_a_non_commutative_operation() {
    let base = Affine { scale: 2, shift: 3 };
    let translation = Affine { scale: 1, shift: 1 };
    assert_ne!(base * translation, translation * base);

    let expected = Affine {
        scale: 8,
        shift: 21,
    };
    assert_eq!(binary_pow(base, 3, Affine::IDENTITY), expected);
    assert_eq!(BinaryPower::new(base, Affine::IDENTITY).pow(3), expected);
}

#[test]
fn matches_repeated_application_on_random_small_inputs() {
    let mut seed = 0x70bd_874c_fedf_2fa1_u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };

    for _ in 0..200 {
        let base = Affine {
            scale: next() % Affine::MODULUS,
            shift: next() % Affine::MODULUS,
        };
        let mut powers = BinaryPower::new(base, Affine::IDENTITY);
        for _ in 0..8 {
            let exponent = next() % 65;
            let cached = powers.pow(exponent);
            let single = binary_pow(base, exponent, Affine::IDENTITY);
            for input in [0, 1, next() % Affine::MODULUS] {
                let expected = (0..exponent).fold(input, |value, _| base.apply(value));
                assert_eq!(
                    cached.apply(input),
                    expected,
                    "{base:?}, {exponent}, {input}"
                );
                assert_eq!(
                    single.apply(input),
                    expected,
                    "{base:?}, {exponent}, {input}"
                );
            }
        }
    }
}

#[derive(Default)]
struct Operations {
    multiplications: Cell<usize>,
    squarings: Cell<usize>,
}

#[derive(Clone)]
struct CountedPower {
    exponent: u64,
    operations: Rc<Operations>,
}

impl Mul for CountedPower {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        self.operations
            .multiplications
            .set(self.operations.multiplications.get() + 1);
        if self.exponent == rhs.exponent {
            self.operations
                .squarings
                .set(self.operations.squarings.get() + 1);
        }
        Self {
            exponent: self.exponent + rhs.exponent,
            operations: self.operations,
        }
    }
}

#[test]
fn caches_only_needed_squares_and_reuses_them() {
    let operations = Rc::new(Operations::default());
    let make = |exponent| CountedPower {
        exponent,
        operations: Rc::clone(&operations),
    };
    let mut powers = BinaryPower::new(make(1), make(0));

    assert_eq!(powers.pow(0).exponent, 0);
    assert_eq!(operations.multiplications.get(), 0);
    assert_eq!(powers.pow(13).exponent, 13);
    assert_eq!(operations.squarings.get(), 3);
    assert_eq!(powers.pow(6).exponent, 6);
    assert_eq!(operations.squarings.get(), 3);
    assert_eq!(powers.pow(u64::MAX).exponent, u64::MAX);
    assert_eq!(operations.squarings.get(), 63);
    assert!(operations.multiplications.get() <= 63 + 3 + 2 + 64);
}

#[test]
fn single_calls_release_their_temporary_tables() {
    let operations = Rc::new(Operations::default());
    let make = |exponent| CountedPower {
        exponent,
        operations: Rc::clone(&operations),
    };
    for (exponent, total_squarings) in [(0, 0), (13, 3), (6, 5)] {
        let result = binary_pow(make(1), exponent, make(0));
        assert_eq!(result.exponent, exponent);
        assert_eq!(operations.squarings.get(), total_squarings);
        assert_eq!(Rc::strong_count(&operations), 2);
    }
}

#[test]
#[ignore = "固定底のキャッシュを cargo test --release で計測する"]
fn measure_fixed_base_reuse() {
    use std::hint::black_box;
    use std::time::Instant;

    let base = black_box(Affine {
        scale: 37,
        shift: 19,
    });
    let first_exponent = black_box(1_000_000_000_000_000_000_u64);
    let exponents = (1..=20_000).map(|offset| first_exponent - offset);
    let mut powers = BinaryPower::new(base, Affine::IDENTITY);

    let start = Instant::now();
    let first = black_box(powers.pow(first_exponent));
    let first_elapsed = start.elapsed();
    assert_eq!(first, binary_pow(base, first_exponent, Affine::IDENTITY));

    let start = Instant::now();
    let cached: Vec<_> = exponents
        .clone()
        .map(|exponent| black_box(powers.pow(black_box(exponent))))
        .collect();
    let cached_elapsed = start.elapsed();

    let start = Instant::now();
    let single: Vec<_> = exponents
        .map(|exponent| black_box(binary_pow(base, black_box(exponent), Affine::IDENTITY)))
        .collect();
    let single_elapsed = start.elapsed();
    assert_eq!(cached, single);
    println!("first={first_elapsed:?}, cached={cached_elapsed:?}, single={single_elapsed:?}");
}
