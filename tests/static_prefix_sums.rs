#[path = "support/fold.rs"]
mod fold;

use competition::{
    Additive, EntriesExt, Fp, Group, HasKeyExt, IsEmptyExt, LenExt, LookupExt, Monoid, PrefixSums,
    collection,
};
use fold::check_fold_contract;
use std::cell::Cell;
use std::fmt::Debug;
use std::panic::{AssertUnwindSafe, catch_unwind};

type Mint = Fp<998_244_353>;

#[derive(Clone, Copy)]
struct Affine;

impl Monoid for Affine {
    type Value = (Mint, Mint);

    fn identity(&self) -> Self::Value {
        (Mint::ONE, Mint::ZERO)
    }

    fn op(&self, f: &Self::Value, g: &Self::Value) -> Self::Value {
        (g.0 * f.0, g.0 * f.1 + g.1)
    }
}

impl Group for Affine {
    fn inv(&self, f: &Self::Value) -> Self::Value {
        let a = f.0.inv();
        (a, -a * f.1)
    }
}

fn check_reads<M: Group>(a: &PrefixSums<M>, values: &[M::Value])
where
    M::Value: PartialEq + Debug,
{
    fn fold_all<C: competition::FoldExt + ?Sized>(a: &C) -> C::Value {
        collection::fold(a, ..)
    }

    fn check_singletons<C>(a: &C, n: usize)
    where
        C: competition::FoldExt + LookupExt + ?Sized,
        C::Value: PartialEq + Debug,
    {
        for i in 0..n {
            assert_eq!(&a.fold(i..i + 1), a.lookup(&i).unwrap());
        }
    }

    assert_eq!(fold_all(a), a.fold(..));
    assert_eq!(a.as_slice(), values);
    assert_eq!(a.len(), values.len());
    assert_eq!(LenExt::len(a), values.len());
    assert_eq!(collection::len(a), values.len());
    assert_eq!(a.is_empty(), values.is_empty());
    assert_eq!(IsEmptyExt::is_empty(a), values.is_empty());
    assert_eq!(collection::is_empty(a), values.is_empty());
    assert!(a.entries().eq(values.iter().enumerate()));
    assert!(collection::entries(a).eq(values.iter().enumerate()));
    check_singletons(a, values.len());
    for (i, v) in values.iter().enumerate() {
        assert_eq!(&a[i], v);
        assert!(a.has_key(&i));
        assert!(std::ptr::eq(a.lookup(&i).unwrap(), &a.as_slice()[i]));
        assert_eq!(a.fold(i..i + 1), a[i]);
    }
    for i in [values.len(), usize::MAX] {
        assert!(!a.has_key(&i));
        assert_eq!(a.lookup(&i), None);
        assert!(catch_unwind(AssertUnwindSafe(|| &a[i])).is_err());
    }
}

fn check<M: Group + Copy>(m: M, values: &[M::Value])
where
    M::Value: Copy + PartialEq + Debug,
{
    let a = PrefixSums::new(values.iter().copied(), m);
    check_fold_contract(&a, &m, values);
    check_reads(&a, values);
}

#[test]
fn fixed_ranges_and_order() {
    let numbers = [3_i64, -6, 0, 1, 9];
    let functions =
        [(2, 0), (1, 1), (3, 4), (1, 0), (5, 7)].map(|(a, b)| (Mint::new(a), Mint::new(b)));
    for n in [0, 1, 2, 3, 5] {
        check(Additive::new(), &numbers[..n]);
        check(Additive::new(), &numbers.map(Mint::new)[..n]);
        check(Affine, &functions[..n]);
    }
    let a = PrefixSums::new(functions, Affine);
    assert_eq!(a.fold(..2), (Mint::new(2), Mint::ONE));
    assert_eq!(a.fold(1..3), (Mint::new(3), Mint::new(7)));
}

#[test]
fn random_ranges_match_left_folds() {
    const SEED: u64 = 0xa331_9d24_07ff_f118;
    let mut state = SEED;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    for n in (0..=20).cycle().take(210) {
        let numbers: Vec<_> = (0..n)
            .map(|_| (next() % 4_000_000_001) as i64 - 2_000_000_000)
            .collect();
        let functions: Vec<_> = (0..n)
            .map(|_| (Mint::new(1 + next() % 998_244_352), Mint::new(next())))
            .collect();
        eprintln!("seed={SEED} numbers={numbers:?} functions={functions:?}");
        check(Additive::new(), &numbers);
        check(
            Additive::new(),
            &numbers.iter().copied().map(Mint::new).collect::<Vec<_>>(),
        );
        check(Affine, &functions);
    }
}

#[test]
fn signed_boundaries_and_clone_debug() {
    let a = PrefixSums::new([1, i64::MAX - 1], Additive::new());
    assert_eq!(a.fold(..), i64::MAX);
    let b = PrefixSums::new([1, i64::MIN, i64::MAX], Additive::new());
    assert_eq!(b.fold(1..2), i64::MIN);
    assert_eq!(b.fold(2..), i64::MAX);
    let copy = b.clone();
    assert_eq!(copy.as_slice(), b.as_slice());
    assert_eq!(copy.fold(..), 0);
    assert_eq!(format!("{copy:?}"), format!("{b:?}"));
}

#[derive(Debug, PartialEq)]
struct Value(i32);

struct Counting<'a> {
    identity: &'a Cell<usize>,
    op: &'a Cell<usize>,
    inv: &'a Cell<usize>,
}

impl Monoid for Counting<'_> {
    type Value = Value;

    fn identity(&self) -> Value {
        self.identity.set(self.identity.get() + 1);
        Value(0)
    }

    fn op(&self, x: &Value, y: &Value) -> Value {
        self.op.set(self.op.get() + 1);
        Value(x.0 + y.0)
    }
}

impl Group for Counting<'_> {
    fn inv(&self, x: &Value) -> Value {
        self.inv.set(self.inv.get() + 1);
        Value(-x.0)
    }
}

#[test]
fn operation_counts_without_cloning() {
    for n in [0, 1, 17] {
        let [id, op, inv, reads] = [const { Cell::new(0) }; 4];
        let m = Counting {
            identity: &id,
            op: &op,
            inv: &inv,
        };
        let input = (0..n).filter(|_| true).map(|_| {
            reads.set(reads.get() + 1);
            Value(1)
        });
        let a = PrefixSums::new(input, m);
        assert_eq!(reads.get(), n);
        assert_eq!((id.get(), op.get(), inv.get()), (1, n, 0));
        assert_eq!(a.len(), n);
        assert_eq!(a.is_empty(), n == 0);
        assert_eq!(a.entries().count(), n);
        for i in 0..n {
            assert_eq!(a[i], Value(1));
            assert_eq!(a.lookup(&i), Some(&Value(1)));
            assert!(a.has_key(&i));
        }
        assert_eq!((id.get(), op.get(), inv.get()), (1, n, 0));
        for (i, range) in [0..0, 0..n, n / 2..n, n..n].into_iter().enumerate() {
            let expected = Value(range.len() as i32);
            assert_eq!(a.fold(range), expected);
            assert_eq!((id.get(), op.get(), inv.get()), (1, n + i + 1, i + 1));
        }
        let values: Vec<_> = (0..n).map(|_| Value(1)).collect();
        check_reads(&a, &values);
    }
}

#[test]
fn unsigned_conversions() {
    macro_rules! check_unsigned {
        ($u:ty, $s:ty) => {{
            let empty = PrefixSums::from_unsigned(std::iter::empty::<$u>());
            assert_eq!(empty.fold(..), 0 as $s);
            let max = <$s>::MAX as $u;
            for input in [[0, 1, 2], [max - 1, 0, 1], [0, max, 0]] {
                let a = PrefixSums::from_unsigned(input);
                let b = PrefixSums::new(input.map(|v| <$s>::try_from(v).unwrap()), Additive::new());
                assert_eq!(a.as_slice(), b.as_slice());
                for l in 0..=input.len() {
                    for r in l..=input.len() {
                        assert_eq!(a.fold(l..r), b.fold(l..r));
                    }
                }
            }
            let mut input = [0, max + 1, 7].into_iter();
            assert!(
                catch_unwind(AssertUnwindSafe(|| PrefixSums::from_unsigned(&mut input))).is_err()
            );
            assert_eq!(input.next(), Some(7));
            #[cfg(debug_assertions)]
            assert!(catch_unwind(|| PrefixSums::from_unsigned([max, 1])).is_err());
        }};
    }
    check_unsigned!(u8, i8);
    check_unsigned!(u16, i16);
    check_unsigned!(u32, i32);
    check_unsigned!(u64, i64);
    check_unsigned!(u128, i128);
    check_unsigned!(usize, isize);
}
