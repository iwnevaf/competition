use competition::{BinaryPower, Monoid, Multiplicative, One, binary_pow, binary_pow_mul};
use std::cell::Cell;
use std::ops::Mul;
use std::rc::Rc;

struct XorShift(u64);

impl XorShift {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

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
        assert_eq!(binary_pow_mul(base, exponent), expected);
        assert_eq!(BinaryPower::new_mul(base).pow(exponent), expected);
        assert_eq!(binary_pow(base, exponent, Multiplicative::new()), expected);
        assert_eq!(
            BinaryPower::new(base, Multiplicative::new()).pow(exponent),
            expected
        );
    }
}

#[test]
fn shorthands_match_the_multiplicative_monoid() {
    let mut rng = XorShift(0x9e37_79b9_7f4a_7c15);
    for _ in 0..200 {
        let base = rng.next() % 7;
        let mut shorthand = BinaryPower::new_mul(base);
        let mut explicit = BinaryPower::new(base, Multiplicative::new());
        for _ in 0..8 {
            // 7^22 < 2^64 なので乗算はオーバーフローしない。
            let exponent = rng.next() % 23;
            let expected = (0..exponent).fold(1, |power, _| power * base);
            assert_eq!(shorthand.pow(exponent), expected, "{base}, {exponent}");
            assert_eq!(explicit.pow(exponent), expected, "{base}, {exponent}");
            assert_eq!(binary_pow_mul(base, exponent), expected);
            assert_eq!(binary_pow(base, exponent, Multiplicative::new()), expected);
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Affine {
    scale: u64,
    shift: u64,
}

impl Affine {
    const MODULUS: u64 = 97;

    fn apply(self, value: u64) -> u64 {
        (self.scale * value + self.shift) % Self::MODULUS
    }
}

impl One for Affine {
    fn one() -> Self {
        Self { scale: 1, shift: 0 }
    }
}

/// `self * rhs` は `rhs` を適用してから `self` を適用する合成。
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
    assert_eq!(binary_pow_mul(base, 3), expected);
    assert_eq!(BinaryPower::new_mul(base).pow(3), expected);
}

#[test]
fn matches_left_folds_of_affine_maps_on_random_inputs() {
    let mut rng = XorShift(0x70bd_874c_fedf_2fa1);
    for _ in 0..200 {
        let base = Affine {
            scale: rng.next() % Affine::MODULUS,
            shift: rng.next() % Affine::MODULUS,
        };
        let mut powers = BinaryPower::new_mul(base);
        for _ in 0..8 {
            let exponent = rng.next() % 65;
            let expected = (0..exponent).fold(Affine::one(), |power, _| power * base);
            assert_eq!(powers.pow(exponent), expected, "{base:?}, {exponent}");
            assert_eq!(
                binary_pow_mul(base, exponent),
                expected,
                "{base:?}, {exponent}"
            );
            let input = rng.next() % Affine::MODULUS;
            let applied = (0..exponent).fold(input, |value, _| base.apply(value));
            assert_eq!(expected.apply(input), applied);
        }
    }
}

/// 一辺を実行時に持つ正方行列の積。法は 97。
struct MatMul {
    size: usize,
}

impl Monoid for MatMul {
    type Value = Vec<u64>;

    fn identity(&self) -> Vec<u64> {
        (0..self.size * self.size)
            .map(|index| u64::from(index / self.size == index % self.size))
            .collect()
    }

    fn op(&self, a: &Vec<u64>, b: &Vec<u64>) -> Vec<u64> {
        let size = self.size;
        (0..size * size)
            .map(|index| {
                let (row, column) = (index / size, index % size);
                (0..size)
                    .map(|k| a[row * size + k] * b[k * size + column])
                    .sum::<u64>()
                    % 97
            })
            .collect()
    }
}

#[test]
fn powers_matrices_whose_size_is_given_at_runtime() {
    let monoid = MatMul { size: 2 };
    let fibonacci = vec![1, 1, 1, 0];
    assert_eq!(
        binary_pow(fibonacci.clone(), 10, MatMul { size: 2 }),
        vec![89, 55, 55, 34]
    );
    let shear = vec![1, 1, 0, 1];
    let swap = vec![0, 1, 1, 0];
    assert_ne!(monoid.op(&shear, &swap), monoid.op(&swap, &shear));
    assert_eq!(
        binary_pow(fibonacci, 0, MatMul { size: 2 }),
        vec![1, 0, 0, 1]
    );

    let mut rng = XorShift(0x5851_f42d_4c95_7f2d);
    for _ in 0..100 {
        let size = (rng.next() % 4 + 1) as usize;
        let monoid = MatMul { size };
        let base: Vec<u64> = (0..size * size).map(|_| rng.next() % 97).collect();
        let mut powers = BinaryPower::new(base.clone(), MatMul { size });
        for _ in 0..4 {
            let exponent = rng.next() % 40;
            let expected =
                (0..exponent).fold(monoid.identity(), |power, _| monoid.op(&power, &base));
            assert_eq!(powers.pow(exponent), expected, "{base:?}, {exponent}");
            assert_eq!(
                binary_pow(base.clone(), exponent, MatMul { size }),
                expected
            );
        }
    }
}

#[derive(Default)]
struct Operations {
    identities: Cell<usize>,
    operations: Cell<usize>,
    squarings: Cell<usize>,
}

/// 指数の和を値とし、演算の回数を数えるモノイド。値は `Clone` を実装しない。
struct CountedAddition {
    counts: Rc<Operations>,
    token: Rc<()>,
}

struct CountedPower {
    exponent: u64,
    _token: Rc<()>,
}

impl Monoid for CountedAddition {
    type Value = CountedPower;

    fn identity(&self) -> CountedPower {
        self.counts.identities.set(self.counts.identities.get() + 1);
        CountedPower {
            exponent: 0,
            _token: Rc::clone(&self.token),
        }
    }

    fn op(&self, a: &CountedPower, b: &CountedPower) -> CountedPower {
        self.counts.operations.set(self.counts.operations.get() + 1);
        if std::ptr::eq(a, b) {
            self.counts.squarings.set(self.counts.squarings.get() + 1);
        }
        CountedPower {
            exponent: a.exponent + b.exponent,
            _token: Rc::clone(&self.token),
        }
    }
}

#[test]
fn zero_exponent_returns_the_identity_without_operations() {
    let counts = Rc::new(Operations::default());
    let token = Rc::new(());
    let monoid = || CountedAddition {
        counts: Rc::clone(&counts),
        token: Rc::clone(&token),
    };
    let base = || CountedPower {
        exponent: 1,
        _token: Rc::clone(&token),
    };

    let mut powers = BinaryPower::new(base(), monoid());
    assert_eq!(powers.pow(0).exponent, 0);
    assert_eq!(binary_pow(base(), 0, monoid()).exponent, 0);
    assert_eq!(counts.identities.get(), 2);
    assert_eq!(counts.operations.get(), 0);
}

#[test]
fn caches_only_needed_squares_and_reuses_them() {
    let counts = Rc::new(Operations::default());
    let token = Rc::new(());
    let base = CountedPower {
        exponent: 1,
        _token: Rc::clone(&token),
    };
    let monoid = CountedAddition {
        counts: Rc::clone(&counts),
        token: Rc::clone(&token),
    };
    let mut powers = BinaryPower::new(base, monoid);

    // 13 = 0b1101: 表を 4 要素に伸ばす 3 回の二乗と、立っている 3 ビットの演算。
    assert_eq!(powers.pow(13).exponent, 13);
    assert_eq!(counts.squarings.get(), 3);
    assert_eq!(counts.operations.get(), 3 + 3);
    // 6 = 0b110: 既存の表で足りるので二乗しない。
    assert_eq!(powers.pow(6).exponent, 6);
    assert_eq!(counts.squarings.get(), 3);
    assert_eq!(counts.operations.get(), 6 + 2);
    assert_eq!(powers.pow(u64::MAX).exponent, u64::MAX);
    assert_eq!(counts.squarings.get(), 63);
    assert_eq!(counts.operations.get(), 8 + 60 + 64);
    assert_eq!(powers.pow(1 << 63).exponent, 1 << 63);
    assert_eq!(counts.squarings.get(), 63);
    assert_eq!(counts.operations.get(), 132 + 1);
}

#[test]
fn single_calls_release_their_temporary_tables() {
    let counts = Rc::new(Operations::default());
    let token = Rc::new(());
    for (exponent, total_squarings) in [(0, 0), (13, 3), (6, 5)] {
        let base = CountedPower {
            exponent: 1,
            _token: Rc::clone(&token),
        };
        let monoid = CountedAddition {
            counts: Rc::clone(&counts),
            token: Rc::clone(&token),
        };
        let result = binary_pow(base, exponent, monoid);
        assert_eq!(result.exponent, exponent);
        assert_eq!(counts.squarings.get(), total_squarings);
        // 手元の `token` と `result` だけが残り、表とモノイドは破棄されている。
        assert_eq!(Rc::strong_count(&token), 2);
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
    let mut powers = BinaryPower::new_mul(base);

    let start = Instant::now();
    let first = black_box(powers.pow(first_exponent));
    let first_elapsed = start.elapsed();
    assert_eq!(first, binary_pow_mul(base, first_exponent));

    let start = Instant::now();
    let cached: Vec<_> = exponents
        .clone()
        .map(|exponent| black_box(powers.pow(black_box(exponent))))
        .collect();
    let cached_elapsed = start.elapsed();

    let start = Instant::now();
    let single: Vec<_> = exponents
        .map(|exponent| black_box(binary_pow_mul(base, black_box(exponent))))
        .collect();
    let single_elapsed = start.elapsed();
    assert_eq!(cached, single);
    println!("first={first_elapsed:?}, cached={cached_elapsed:?}, single={single_elapsed:?}");
}
