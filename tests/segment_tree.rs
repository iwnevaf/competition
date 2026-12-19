#[path = "support/fold.rs"]
mod fold;

use competition::{
    AddAtExt, Additive, Bounded, ChmaxAtExt, ChminAtExt, EntriesExt, FoldExt, Fp, HasKeyExt,
    IsEmptyExt, LenExt, LookupExt, Max, Min, Monoid, SegmentTree, SegmentTreeExt, SetExt, SwapExt,
    Zero, collection, segment_tree,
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
        (f.0 * g.0, g.0 * f.1 + g.1)
    }
}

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

fn check<M>(a: &SegmentTree<M>, m: &M, values: &[M::Value])
where
    M: Monoid,
    M::Value: PartialEq + Debug,
{
    assert_eq!(a.as_slice(), values);
    assert_eq!((a.len(), LenExt::len(a)), (values.len(), values.len()));
    assert_eq!(a.is_empty(), values.is_empty());
    assert_eq!(IsEmptyExt::is_empty(a), values.is_empty());
    assert!(a.entries().eq(values.iter().enumerate()));
    for (i, v) in values.iter().enumerate() {
        assert_eq!(&a[i], v);
        assert_eq!(a.lookup(&i), Some(v));
        assert!(a.has_key(&i));
    }
    assert_eq!(a.lookup(&values.len()), None);
    assert!(!a.has_key(&values.len()));
    assert_eq!(*a.fold_all(), a.fold(..));
    check_fold_contract(a, m, values);
}

/// `set`・`op_at`・`swap` と、型ごとの更新 `extra` を混ぜて `Vec` と比べる。
fn run_random<M>(
    m: M,
    value: impl Fn(&mut Rng) -> M::Value,
    extra: impl Fn(&mut SegmentTree<M>, &mut [M::Value], usize, M::Value),
) where
    M: Monoid + Copy,
    M::Value: Copy + PartialEq + Debug,
{
    const SEED: u64 = 0x5e67_1a2b_9c3d_4e5f;
    let mut rng = Rng(SEED);
    for n in LENGTHS.into_iter().chain(0..=20) {
        let mut values: Vec<_> = (0..n).map(|_| value(&mut rng)).collect();
        let mut a = SegmentTree::new(values.iter().copied(), m);
        check(&a, &m, &values);
        for step in 0..if n == 0 { 0 } else { 40 } {
            let (i, j) = (rng.below(n as u64), rng.below(n as u64));
            let (i, j, x, kind) = (i as usize, j as usize, value(&mut rng), rng.below(4));
            eprintln!("seed={SEED} n={n} step={step} {:?}", (kind, i, j, x));
            match kind {
                0 => {
                    a.set(i, x);
                    values[i] = x;
                }
                1 => {
                    a.op_at(i, x);
                    values[i] = m.op(&values[i], &x);
                }
                2 => {
                    a.swap(i, j);
                    values.swap(i, j);
                }
                _ => extra(&mut a, &mut values, i, x),
            }
            check(&a, &m, &values);
        }
    }
}

#[test]
fn random_updates_match_vec() {
    let number = |rng: &mut Rng| rng.below(21) as i64 - 10;
    run_random(Additive::<i64>::new(), number, |a, v, i, x| {
        a.add_at(i, x);
        v[i] += x;
    });
    run_random(Min::<i64>::new(), number, |a, v, i, x| {
        assert_eq!(a.chmin_at(i, x), x < v[i]);
        v[i] = v[i].min(x);
    });
    run_random(Max::<i64>::new(), number, |a, v, i, x| {
        assert_eq!(a.chmax_at(i, x), x > v[i]);
        v[i] = v[i].max(x);
    });
    run_random(
        Affine,
        |rng| (Mint::new(1 + rng.below(10)), Mint::new(rng.below(10))),
        |a, v, i, x| {
            a.set(i, x);
            v[i] = x;
        },
    );
}

#[test]
fn empty_and_out_of_range() {
    let mut empty = SegmentTree::new([], Additive::<i64>::new());
    check(&empty, &Additive::new(), &[]);
    assert_eq!(*empty.fold_all(), 0);
    assert!(catch_unwind(AssertUnwindSafe(|| empty[0])).is_err());
    assert!(catch_unwind(AssertUnwindSafe(|| empty.set(0, 1))).is_err());
    assert!(catch_unwind(AssertUnwindSafe(|| empty.op_at(0, 1))).is_err());
    assert!(catch_unwind(AssertUnwindSafe(|| empty.swap(0, 0))).is_err());

    let mut min = SegmentTree::new([3, 1, 4], Min::<i64>::new());
    let mut max = SegmentTree::new([3, 1, 4], Max::<i64>::new());
    for i in [3, usize::MAX] {
        assert!(catch_unwind(AssertUnwindSafe(|| min.chmin_at(i, -9))).is_err());
        assert!(catch_unwind(AssertUnwindSafe(|| max.chmax_at(i, 9))).is_err());
    }
    check(&min, &Min::new(), &[3, 1, 4]);
    check(&max, &Max::new(), &[3, 1, 4]);

    for n in [1_usize, 3, 5] {
        let values: Vec<i64> = (1..=n as i64).collect();
        let mut a = SegmentTree::new(values.clone(), Additive::new());
        // `n..n.next_power_of_two()` は内部の余分な葉。
        for i in [
            n,
            n.next_power_of_two() - 1,
            n.next_power_of_two(),
            usize::MAX,
        ] {
            if i < n {
                continue;
            }
            assert!(catch_unwind(AssertUnwindSafe(|| a[i])).is_err());
            assert!(catch_unwind(AssertUnwindSafe(|| a.set(i, 9))).is_err());
            assert!(catch_unwind(AssertUnwindSafe(|| a.op_at(i, 9))).is_err());
            assert!(catch_unwind(AssertUnwindSafe(|| a.add_at(i, 9))).is_err());
            assert!(catch_unwind(AssertUnwindSafe(|| a.swap(0, i))).is_err());
            assert!(catch_unwind(AssertUnwindSafe(|| a.swap(i, 0))).is_err());
            assert!(catch_unwind(AssertUnwindSafe(|| a.swap(i, i))).is_err());
            check(&a, &Additive::new(), &values);
        }
    }
}

#[test]
fn constructors_agree() {
    let m = Additive::<i64>::new();
    for a in [
        SegmentTree::new([3, 1, 4], m),
        segment_tree([3, 1, 4], m),
        [3, 1, 4].into_iter().segment_tree(m),
    ] {
        check(&a, &m, &[3, 1, 4]);
        check(&a.clone(), &m, &[3, 1, 4]);
    }
    for n in LENGTHS {
        check(&SegmentTree::with_len(n, m), &m, &vec![0; n]);
    }
}

/// 同じトレイト境界の関数を `Vec` にも使える。
fn use_traits<C>(a: &mut C) -> i64
where
    C: SetExt<Key = usize, Value = i64> + AddAtExt + SwapExt + LookupExt,
{
    a.set(0, 10);
    a.add_at(1, 5);
    collection::swap(a, 0, 2);
    collection::set(a, 1, *a.lookup(&1).unwrap() * 2);
    (0..3).fold(0, |acc, i| acc * 100 + a.lookup(&i).unwrap())
}

#[test]
fn swaps_in_for_vec_through_traits() {
    let mut vec = vec![1_i64, 2, 3];
    let mut tree = SegmentTree::new(vec.clone(), Additive::new());
    assert_eq!(use_traits(&mut vec), use_traits(&mut tree));
    assert_eq!(tree.as_slice(), vec);
    assert_eq!(FoldExt::fold(&tree, ..), vec.iter().sum::<i64>());
}

struct Value(i64);

struct Counting<'a>(&'a Cell<usize>);

impl Monoid for Counting<'_> {
    type Value = Value;

    fn identity(&self) -> Value {
        Value(0)
    }

    fn op(&self, x: &Value, y: &Value) -> Value {
        self.0.set(self.0.get() + 1);
        Value(x.0 + y.0)
    }
}

#[test]
fn operation_counts_without_clone() {
    for n in 0..=33_usize {
        let count = Cell::new(0);
        let s = n.max(1).next_power_of_two();
        let h = s.trailing_zeros() as usize;
        let within = |limit: usize| {
            let used = count.replace(0);
            assert!(used <= limit, "n={n} used={used} limit={limit}");
        };
        let mut a = SegmentTree::new((0..n).map(|_| Value(1)), Counting(&count));
        within(s - 1);
        drop(SegmentTree::with_len(n, Counting(&count)));
        within(s - 1);
        for i in 0..n {
            a.set(i, Value(2));
            within(h);
            a.op_at(i, Value(1));
            within(h + 1);
            a.swap(i, n - 1 - i);
            within(2 * h);
        }
        for l in 0..=n {
            for r in l..=n {
                a.fold(l..r);
                within(2 * h + 2);
            }
        }
        assert_eq!(a.fold_all().0, a.as_slice().iter().map(|v| v.0).sum());
        within(0);
    }
}

thread_local! {
    static CALLS: Cell<usize> = const { Cell::new(0) };
}

fn count() {
    CALLS.with(|c| c.set(c.get() + 1));
}

/// `Additive`・`Min`・`Max` が呼ぶ演算を数える値。
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct N(i64);

impl std::ops::Add for N {
    type Output = N;

    fn add(self, other: N) -> N {
        count();
        N(self.0 + other.0)
    }
}

impl Zero for N {
    fn zero() -> N {
        N(0)
    }
}

impl Bounded for N {
    const MIN: N = N(i64::MIN);
    const MAX: N = N(i64::MAX);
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
        count();
        C(self.0.min(other.0))
    }

    fn max(self, other: C) -> C {
        count();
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
        let h = n.next_power_of_two().trailing_zeros() as usize;
        let mut sum = SegmentTree::new((0..n).map(|_| N(1)), Additive::new());
        let mut min = SegmentTree::new((0..n).map(|_| C(0)), Min::new());
        let mut max = SegmentTree::new((0..n).map(|_| C(0)), Max::new());
        CALLS.with(|c| c.set(0));
        for i in 0..n {
            sum.add_at(i, N(2));
            within(h + 1);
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

/// 長さ、空判定、各キーの有無と値、全走査の値。
type Observation = (usize, bool, Vec<(bool, Option<i64>)>, Vec<i64>);

/// 読み取り系と `set`・`swap` を、トレイトと自由関数の両方で呼ぶ。
fn observe<A>(a: &mut A) -> Observation
where
    A: LenExt + IsEmptyExt + HasKeyExt + LookupExt + EntriesExt + SetExt + SwapExt,
    A: competition::CollectionTypes<Key = usize, Value = i64>,
{
    collection::set(a, 0, 7);
    collection::swap(a, 0, 2);
    let reads = (0..4)
        .map(|i| {
            assert_eq!(collection::has_key(a, &i), a.has_key(&i));
            (a.has_key(&i), collection::lookup(a, &i).copied())
        })
        .collect();
    let entries = collection::entries(a).map(|(_, &v)| v).collect();
    (collection::len(a), collection::is_empty(a), reads, entries)
}

#[test]
fn every_trait_agrees_with_vec() {
    let values = vec![3_i64, 1, 4];
    let expected = observe(&mut values.clone());
    assert_eq!(
        observe(&mut SegmentTree::new(values.clone(), Additive::new())),
        expected
    );
    assert_eq!(
        observe(&mut SegmentTree::new(values.clone(), Min::new())),
        expected
    );

    let (mut vec, mut sum) = (
        values.clone(),
        SegmentTree::new(values.clone(), Additive::new()),
    );
    let mut min = SegmentTree::new(values.clone(), Min::new());
    let mut max = SegmentTree::new(values.clone(), Max::new());
    let (mut low, mut high) = (values.clone(), values);
    // 両端と同じ添字を繰り返す。
    for (i, x) in [(0, -5), (2, 9), (2, 9), (2, -1), (0, 6)] {
        collection::add_at(&mut vec, i, x);
        collection::add_at(&mut sum, i, x);
        assert_eq!(
            collection::chmin_at(&mut min, i, x),
            collection::chmin_at(&mut low, i, x)
        );
        assert_eq!(
            collection::chmax_at(&mut max, i, x),
            collection::chmax_at(&mut high, i, x)
        );
        assert_eq!(sum.as_slice(), vec);
        assert_eq!(min.as_slice(), low);
        assert_eq!(max.as_slice(), high);
    }
}
