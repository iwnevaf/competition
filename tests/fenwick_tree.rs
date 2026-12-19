#[path = "support/fold.rs"]
mod fold;

use competition::{
    AddAtExt, Additive, Bounded, ChmaxAtExt, ChminAtExt, Commutative, EntriesExt, FenwickTree,
    FenwickTreeExt, FoldExt, Fp, Group, HasKeyExt, IsEmptyExt, LenExt, LookupExt, Max, Min, Monoid,
    SegmentTree, SetExt, SwapExt, collection, fenwick_tree,
};
use fold::check_fold_contract;
use std::cell::Cell;
use std::fmt::Debug;
use std::panic::{AssertUnwindSafe, catch_unwind};

type Mint = Fp<998_244_353>;

/// 逆元を持たない可換モノイド。
#[derive(Clone, Copy)]
struct Gcd;

impl Monoid for Gcd {
    type Value = u64;

    fn identity(&self) -> u64 {
        0
    }

    fn op(&self, &a: &u64, &b: &u64) -> u64 {
        let (mut a, mut b) = (a, b);
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a
    }
}

impl Commutative for Gcd {}

const LENGTHS: [usize; 9] = [0, 1, 2, 3, 4, 5, 7, 8, 9];

struct Rng(u64);

impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

/// 読み取りと全接頭辞を `Vec` と比べる。
fn check<M>(a: &FenwickTree<M>, m: &M, values: &[M::Value])
where
    M: Commutative,
    M::Value: PartialEq + Debug,
{
    assert_eq!(a.as_slice(), values);
    assert_eq!((a.len(), LenExt::len(a)), (values.len(), values.len()));
    assert_eq!(a.is_empty(), values.is_empty());
    assert_eq!(IsEmptyExt::is_empty(a), values.is_empty());
    assert!(a.entries().eq(values.iter().enumerate()));
    let mut prefix = m.identity();
    assert_eq!(a.prefix_fold(0), prefix);
    for (i, v) in values.iter().enumerate() {
        assert_eq!(&a[i], v);
        assert_eq!(a.lookup(&i), Some(v));
        assert!(a.has_key(&i));
        prefix = m.op(&prefix, v);
        assert_eq!(a.prefix_fold(i + 1), prefix);
    }
    assert_eq!(a.lookup(&values.len()), None);
    assert!(!a.has_key(&values.len()));
}

fn check_group<M>(a: &FenwickTree<M>, m: &M, values: &[M::Value])
where
    M: Commutative + Group,
    M::Value: PartialEq + Debug,
{
    check(a, m, values);
    check_fold_contract(a, m, values);
}

/// `op_at` と型ごとの更新 `extra` を混ぜて `Vec` と比べる。
fn run_random<M>(
    m: M,
    value: impl Fn(&mut Rng) -> M::Value,
    extra: impl Fn(&mut FenwickTree<M>, &mut [M::Value], [usize; 2], M::Value, u64),
    verify: impl Fn(&FenwickTree<M>, &M, &[M::Value]),
) where
    M: Commutative + Copy,
    M::Value: Copy + PartialEq + Debug,
{
    const SEED: u64 = 0x0fe7_1a2b_9c3d_4e5f;
    let mut rng = Rng(SEED);
    for n in LENGTHS.into_iter().chain(0..=20) {
        let mut values: Vec<_> = (0..n).map(|_| value(&mut rng)).collect();
        let mut a = FenwickTree::new(values.iter().copied(), m);
        verify(&a, &m, &values);
        for step in 0..if n == 0 { 0 } else { 40 } {
            let at = [rng.below(n as u64) as usize, rng.below(n as u64) as usize];
            let (x, kind) = (value(&mut rng), rng.below(4));
            eprintln!("seed={SEED} n={n} step={step} {:?}", (kind, at, x));
            if kind == 0 {
                a.op_at(at[0], x);
                values[at[0]] = m.op(&values[at[0]], &x);
            } else {
                extra(&mut a, &mut values, at, x, kind);
            }
            verify(&a, &m, &values);
        }
    }
}

#[test]
fn random_group_updates_match_vec() {
    run_random(
        Additive::<i64>::new(),
        |rng| rng.below(21) as i64 - 10,
        |a, v, [i, j], x, kind| match kind {
            1 => {
                a.add_at(i, x);
                v[i] += x;
            }
            2 => {
                a.set(i, x);
                v[i] = x;
            }
            _ => {
                a.swap(i, j);
                v.swap(i, j);
            }
        },
        check_group,
    );
    run_random(
        Additive::<Mint>::new(),
        |rng| Mint::new(rng.below(998_244_353)),
        |a, v, [i, j], x, kind| {
            if kind == 1 {
                a.set(i, x);
                v[i] = x;
            } else {
                a.swap(i, j);
                v.swap(i, j);
            }
        },
        check_group,
    );
}

#[test]
fn random_monoid_updates_match_vec() {
    let small = |rng: &mut Rng| rng.below(21) as usize;
    run_random(
        Additive::<usize>::new(),
        small,
        |a, v, [i, _], x, _| {
            a.add_at(i, x);
            v[i] += x;
        },
        check,
    );
    let number = |rng: &mut Rng| rng.below(21) as i64 - 10;
    run_random(
        Min::<i64>::new(),
        number,
        |a, v, [i, _], x, _| {
            assert_eq!(a.chmin_at(i, x), x < v[i]);
            v[i] = v[i].min(x);
        },
        check,
    );
    run_random(
        Max::<i64>::new(),
        number,
        |a, v, [i, _], x, _| {
            assert_eq!(a.chmax_at(i, x), x > v[i]);
            v[i] = v[i].max(x);
        },
        check,
    );
    run_random(
        Gcd,
        |rng| rng.below(100) * 6,
        |a, v, [i, _], x, _| {
            a.op_at(i, x);
            v[i] = Gcd.op(&v[i], &x);
        },
        check,
    );
}

#[test]
fn empty_and_out_of_range() {
    let m = Additive::<i64>::new();
    for n in [0_usize, 1, 3, 4] {
        let values: Vec<i64> = (1..=n as i64).collect();
        let mut a = FenwickTree::new(values.clone(), m);
        check_group(&a, &m, &values);
        for i in [n, usize::MAX] {
            assert!(catch_unwind(AssertUnwindSafe(|| a[i])).is_err());
            assert!(catch_unwind(AssertUnwindSafe(|| a.set(i, 9))).is_err());
            assert!(catch_unwind(AssertUnwindSafe(|| a.op_at(i, 9))).is_err());
            assert!(catch_unwind(AssertUnwindSafe(|| a.add_at(i, 9))).is_err());
            assert!(catch_unwind(AssertUnwindSafe(|| a.swap(0, i))).is_err());
            assert!(catch_unwind(AssertUnwindSafe(|| a.swap(i, i))).is_err());
            check_group(&a, &m, &values);
        }
        for r in [n + 1, usize::MAX] {
            assert!(catch_unwind(AssertUnwindSafe(|| a.prefix_fold(r))).is_err());
        }
    }
}

#[test]
fn typed_updates_out_of_range() {
    let mut min = FenwickTree::new([3, 1, 4], Min::<i64>::new());
    let mut max = FenwickTree::new([3, 1, 4], Max::<i64>::new());
    for i in [3, usize::MAX] {
        assert!(catch_unwind(AssertUnwindSafe(|| min.chmin_at(i, -9))).is_err());
        assert!(catch_unwind(AssertUnwindSafe(|| max.chmax_at(i, 9))).is_err());
    }
    check(&min, &Min::new(), &[3, 1, 4]);
    check(&max, &Max::new(), &[3, 1, 4]);
}

#[test]
fn constructors_agree() {
    let m = Additive::<i64>::new();
    for a in [
        FenwickTree::new([3, 1, 4], m),
        fenwick_tree([3, 1, 4], m),
        [3, 1, 4].into_iter().fenwick_tree(m),
    ] {
        check_group(&a, &m, &[3, 1, 4]);
        check_group(&a.clone(), &m, &[3, 1, 4]);
    }
    for n in LENGTHS {
        check_group(&FenwickTree::with_len(n, m), &m, &vec![0; n]);
    }
}

/// `SegmentTree` と `FenwickTree` の両方に使える。
fn use_traits<C>(a: &mut C) -> (i64, Vec<i64>)
where
    C: SetExt<Key = usize, Value = i64> + AddAtExt + SwapExt + FoldExt + LookupExt,
{
    a.set(0, 10);
    a.add_at(1, 5);
    collection::swap(a, 0, 2);
    let values = (0..3).map(|i| *a.lookup(&i).unwrap()).collect();
    (a.fold(1..), values)
}

#[test]
fn swaps_in_for_segment_tree() {
    let m = Additive::<i64>::new();
    assert_eq!(
        use_traits(&mut FenwickTree::new([1, 2, 3], m)),
        use_traits(&mut SegmentTree::new([1, 2, 3], m)),
    );
}

#[derive(Debug, PartialEq)]
struct Value(i64);

struct Counting<'a> {
    op: &'a Cell<usize>,
    inv: &'a Cell<usize>,
}

impl Monoid for Counting<'_> {
    type Value = Value;

    fn identity(&self) -> Value {
        Value(0)
    }

    fn op(&self, x: &Value, y: &Value) -> Value {
        self.op.set(self.op.get() + 1);
        Value(x.0 + y.0)
    }
}

impl Commutative for Counting<'_> {}

impl Group for Counting<'_> {
    fn inv(&self, x: &Value) -> Value {
        self.inv.set(self.inv.get() + 1);
        Value(-x.0)
    }
}

#[test]
fn operation_counts_without_clone() {
    for n in 0..=33_usize {
        let (op, inv) = (Cell::new(0), Cell::new(0));
        let m = || Counting { op: &op, inv: &inv };
        let h = (usize::BITS - n.leading_zeros()) as usize;
        let within = |ops: usize, invs: usize| {
            let used = (op.replace(0), inv.replace(0));
            assert!(used.0 <= ops && used.1 <= invs, "n={n} used={used:?}");
        };
        let mut a = FenwickTree::new((0..n).map(|_| Value(1)), m());
        within(2 * n, 0);
        drop(FenwickTree::with_len(n, m()));
        within(2 * n, 0);
        for i in 0..n {
            a.set(i, Value(2));
            within(h + 1, 1);
            a.op_at(i, Value(1));
            within(h + 1, 0);
            assert_eq!(a[i], Value(3));
        }
        for i in 0..n {
            for j in 0..n {
                a.swap(i, j);
                within(2 * h + 2, 2);
            }
        }
        for l in 0..=n {
            a.prefix_fold(l);
            within(h, 0);
            for r in l..=n {
                assert_eq!(a.fold(l..r), Value(3 * (r - l) as i64));
                within(2 * h + 1, 1);
            }
        }
    }
}

thread_local! {
    static CALLS: Cell<usize> = const { Cell::new(0) };
}

/// `std::cmp::min`・`max` が呼ぶメソッドを数える。`<`・`>` の比較は数えない。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct C(i64);

impl PartialOrd for C {
    fn partial_cmp(&self, other: &C) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for C {
    fn cmp(&self, other: &C) -> std::cmp::Ordering {
        self.0.cmp(&other.0)
    }

    fn min(self, other: C) -> C {
        CALLS.with(|c| c.set(c.get() + 1));
        C(self.0.min(other.0))
    }

    fn max(self, other: C) -> C {
        CALLS.with(|c| c.set(c.get() + 1));
        C(self.0.max(other.0))
    }
}

impl Bounded for C {
    const MIN: C = C(i64::MIN);
    const MAX: C = C(i64::MAX);
}

#[test]
fn typed_update_operation_counts() {
    let within = |limit: usize| {
        let used = CALLS.with(|c| c.replace(0));
        assert!(used <= limit, "used={used} limit={limit}");
    };
    for n in 1..=33_usize {
        let h = (usize::BITS - n.leading_zeros()) as usize;
        let mut min = FenwickTree::new((0..n).map(|_| C(0)), Min::new());
        let mut max = FenwickTree::new((0..n).map(|_| C(0)), Max::new());
        CALLS.with(|c| c.set(0));
        for i in 0..n {
            assert!(!min.chmin_at(i, C(0)));
            assert!(!max.chmax_at(i, C(0)));
            within(0);
            assert!(min.chmin_at(i, C(-1)));
            within(h);
            assert!(max.chmax_at(i, C(1)));
            within(h);
        }
    }
}

/// 節点と接頭辞の値は表現できるが、連続しない区間の和はあふれる入力。
#[test]
fn construction_and_swap_near_integer_limits() {
    let values = [i64::MAX, 0, 0, 0, -1, 0, 0, 1];
    let a = FenwickTree::new(values, Additive::new());
    assert_eq!(a.prefix_fold(8), i64::MAX);
    check(&a, &Additive::new(), &values);

    let mut a = FenwickTree::new([1_i64, 1 << 62], Additive::new());
    a.swap(0, 1);
    assert_eq!(a.as_slice(), [1 << 62, 1]);
    a.swap(1, 0);
    assert_eq!((a.prefix_fold(1), a.prefix_fold(2)), (1, (1 << 62) + 1));
}

#[test]
fn prefix_sums_at_integer_limits() {
    let a = FenwickTree::new([i64::MAX, -1, 1], Additive::new());
    assert_eq!(a.prefix_fold(3), i64::MAX);
    assert_eq!(a.fold(1..3), 0);
}
