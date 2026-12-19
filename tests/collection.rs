use competition::*;
use std::borrow::Borrow;
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::Debug;
use std::hash::{BuildHasherDefault, DefaultHasher, Hash, Hasher};
use std::mem::swap;
use std::ops::AddAssign;
use std::panic::{AssertUnwindSafe, catch_unwind};

const SEED: u64 = 0x777a_a131_0066_d903;

fn operations() -> impl Iterator<Item = (usize, usize, i64)> {
    let mut state = SEED;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state as usize
    };
    eprintln!("seed={SEED}");
    (0..500).map(move |_| {
        let op = (next() % 13, next() % 8, (next() % 11) as i64 - 5);
        eprintln!("{op:?}");
        op
    })
}

#[test]
fn free_functions_require_only_the_corresponding_trait() {
    macro_rules! check_bound {
        ($op:ident, $bound:ident, $ty:ty) => {{
            fn require<C: $bound + ?Sized>() {
                let _ = collection::$op::<C>;
            }
            require::<$ty>();
        }};
    }

    check_bound!(len, LenExt, [i32]);
    check_bound!(is_empty, IsEmptyExt, [i32]);
    check_bound!(has_key, HasKeyExt, [i32]);
    check_bound!(lookup, LookupExt, [i32]);
    check_bound!(entries, EntriesExt, [i32]);
    check_bound!(set, SetExt, [i32]);
    check_bound!(add_at, AddAtExt, [i32]);
    check_bound!(chmin_at, ChminAtExt, [i32]);
    check_bound!(chmax_at, ChmaxAtExt, [i32]);
    check_bound!(swap, SwapExt, [i32]);
    check_bound!(insert_if_absent, InsertIfAbsentExt, HashMap<usize, i32>);
    check_bound!(erase, EraseExt, HashMap<usize, i32>);
    check_bound!(clear, ClearExt, Vec<i32>);
    check_bound!(push, PushExt, Vec<i32>);
    check_bound!(pop, PopExt, Vec<i32>);
    check_bound!(insert_at, InsertAtExt, Vec<i32>);
    check_bound!(remove_at, RemoveAtExt, Vec<i32>);
}

fn check<C, T>(a: &C, expected: &[Option<T>], ordered: bool)
where
    C: LenExt + IsEmptyExt + HasKeyExt<Key = usize, Value = T> + LookupExt + EntriesExt + ?Sized,
    T: Copy + Debug + PartialEq,
{
    let pairs: Vec<_> = expected
        .iter()
        .enumerate()
        .filter_map(|(k, v)| v.map(|x| (k, x)))
        .collect();
    assert_eq!(LenExt::len(a), pairs.len());
    assert_eq!(collection::len(a), pairs.len());
    assert_eq!(IsEmptyExt::is_empty(a), pairs.is_empty());
    assert_eq!(collection::is_empty(a), pairs.is_empty());
    for k in (0..=expected.len()).chain([usize::MAX]) {
        let v = expected.get(k).copied().flatten();
        assert_eq!(LookupExt::lookup(a, &k).copied(), v);
        assert_eq!(collection::lookup(a, &k).copied(), v);
        assert_eq!(HasKeyExt::has_key(a, &k), v.is_some());
        assert_eq!(collection::has_key(a, &k), v.is_some());
    }
    for mut entries in [
        EntriesExt::entries(a)
            .map(|(k, v)| (*k.borrow(), *v))
            .collect::<Vec<_>>(),
        collection::entries(a)
            .map(|(k, v)| (*k.borrow(), *v))
            .collect(),
    ] {
        if !ordered {
            entries.sort_unstable_by_key(|&(k, _)| k);
        }
        assert_eq!(entries, pairs);
    }
}

fn assign<C: SetExt + ?Sized>(a: &mut C, k: C::Key, v: C::Value) {
    a.set(k, v);
}

fn update<C>(a: &mut C, old: &mut Option<i64>, op: usize, k: usize, v: i64, free: bool)
where
    C: SetExt<Key = usize, Value = i64> + AddAtExt + ChminAtExt + ChmaxAtExt + ?Sized,
{
    match op {
        0 => {
            if free {
                collection::set(a, k, v);
            } else {
                assign(a, k, v);
            }
            *old = Some(v);
        }
        1 => {
            if free {
                collection::add_at(a, k, v);
            } else {
                AddAtExt::add_at(a, k, v);
            }
            *old = Some(old.unwrap_or(0) + v);
        }
        2 | 3 => {
            let changed = match (op, free) {
                (2, true) => collection::chmin_at(a, k, v),
                (2, false) => ChminAtExt::chmin_at(a, k, v),
                (_, true) => collection::chmax_at(a, k, v),
                (_, false) => ChmaxAtExt::chmax_at(a, k, v),
            };
            assert_eq!(
                changed,
                old.is_none_or(|x| if op == 2 { v < x } else { v > x })
            );
            if changed {
                *old = Some(v);
            }
        }
        _ => unreachable!(),
    }
}

fn map_contract<C>(mut a: C, ordered: bool, free: bool)
where
    C: SetExt<Key = usize, Value = i64>
        + AddAtExt
        + ChminAtExt
        + ChmaxAtExt
        + InsertIfAbsentExt
        + EraseExt
        + ClearExt
        + LenExt
        + IsEmptyExt
        + HasKeyExt
        + LookupExt
        + EntriesExt,
{
    let mut expected = vec![None; 8];
    check(&a, &expected, ordered);
    for op in 0..=3 {
        for _ in 0..2 {
            update(&mut a, &mut expected[op], op, op, 0, free);
            check(&a, &expected, ordered);
        }
    }
    for (op, k, v) in operations() {
        match op {
            0..=7 => update(&mut a, &mut expected[k], op % 4, k, v, free),
            8 | 9 => {
                let inserted = if free {
                    collection::insert_if_absent(&mut a, k, v)
                } else {
                    InsertIfAbsentExt::insert_if_absent(&mut a, k, v)
                };
                assert_eq!(inserted, expected[k].is_none());
                expected[k].get_or_insert(v);
            }
            10 | 11 => {
                let erased = if free {
                    collection::erase(&mut a, &k)
                } else {
                    EraseExt::erase(&mut a, &k)
                };
                assert_eq!(erased, expected[k].take());
            }
            _ => {
                if free {
                    collection::clear(&mut a);
                } else {
                    ClearExt::clear(&mut a);
                }
                expected.fill(None);
            }
        }
        check(&a, &expected, ordered);
    }
}

fn sequence_contract<C>(a: &mut C, free: bool)
where
    C: SetExt<Key = usize, Value = i64>
        + AddAtExt
        + ChminAtExt
        + ChmaxAtExt
        + SwapExt
        + LenExt
        + IsEmptyExt
        + HasKeyExt
        + LookupExt
        + EntriesExt
        + ?Sized,
{
    let mut expected = vec![Some(0); 8];
    for (op, k, v) in operations() {
        if op < 12 {
            update(a, &mut expected[k], op % 4, k, v, free);
        } else {
            let j = 7 - k;
            if free {
                collection::swap(a, k, j);
            } else {
                SwapExt::swap(a, k, j);
            }
            expected.as_mut_slice().swap(k, j);
        }
        check(a, &expected, true);
    }
}

#[test]
fn numeric_operations() {
    for free in [true, false] {
        map_contract(HashMap::new(), false, free);
        map_contract(BTreeMap::new(), true, free);
        sequence_contract(&mut vec![0; 8], free);
        let mut a = [0; 10];
        sequence_contract(&mut a[1..9], free);
        assert_eq!((a[0], a[9]), (0, 0));
    }
}

#[test]
fn membership_and_counts_after_assignment() {
    for free in [false, true] {
        check_assignments(free);
    }
}

fn check_assignments(free: bool) {
    let (mut hash, mut tree, mut counts) = (HashSet::new(), BTreeSet::new(), CountTable::new());
    let mut bits = vec![false; 8];
    let mut dense = vec![0; 8];
    let mut model = [0; 8];
    for (_, k, v) in [(0, 0, 0), (0, 0, 1), (0, 7, 2), (0, 0, 0), (0, 0, 1)]
        .into_iter()
        .chain(operations())
    {
        let v = v.unsigned_abs() as usize;
        model[k] = v;
        for _ in 0..2 {
            if free {
                collection::set(&mut hash, k, v != 0);
                collection::set(&mut tree, k, v != 0);
                collection::set(&mut bits, k, v != 0);
                collection::set(&mut counts, k, v);
                collection::set(&mut dense, k, v);
            } else {
                assign(&mut hash, k, v != 0);
                assign(&mut tree, k, v != 0);
                assign(&mut bits, k, v != 0);
                assign(&mut counts, k, v);
                assign(&mut dense, k, v);
            }
            let present = model.map(|x| (x != 0).then_some(true));
            check(&hash, &present, false);
            check(&tree, &present, true);
            check(&bits, &model.map(|x| Some(x != 0)), true);
            check(&counts, &model.map(|x| (x != 0).then_some(x)), true);
            check(&dense, &model.map(Some), true);
            for i in 0..8 {
                assert_eq!(hash.lookup(&i).copied().unwrap_or(false), bits[i]);
                assert_eq!(tree.lookup(&i).copied().unwrap_or(false), bits[i]);
                assert_eq!(counts.lookup(&i).copied().unwrap_or(0), dense[i]);
            }
            assert_eq!(counts.total(), model.iter().sum());
            assert_eq!(counts.distinct(), bits.iter().filter(|&&b| b).count());
        }
    }
}

#[test]
fn mixed_count_updates() {
    let mut counts = CountTable::new();
    let mut model = [0_usize; 8];
    for (op, k, v) in operations() {
        let v = v.unsigned_abs() as usize;
        match op {
            0..=2 => {
                counts.set(k, v);
                model[k] = v;
            }
            3 => {
                counts.add(k);
                model[k] += 1;
            }
            4 => {
                counts.add_many(k, v);
                model[k] += v;
            }
            5 => {
                assert_eq!(counts.remove(&k), model[k] != 0);
                model[k] = model[k].saturating_sub(1);
            }
            6..=8 => {
                if op == 6 {
                    AddAtExt::add_at(&mut counts, k, v);
                } else {
                    collection::add_at(&mut counts, k, v);
                }
                model[k] += v;
            }
            9 => {
                assert_eq!(counts.insert_if_absent(k, v), model[k] == 0 && v != 0);
                if model[k] == 0 {
                    model[k] = v;
                }
            }
            10 | 11 => {
                assert_eq!(counts.erase(&k), (model[k] != 0).then_some(model[k]));
                model[k] = 0;
            }
            _ => {
                counts.clear();
                model.fill(0);
            }
        }
        let expected = model.map(|x| (x != 0).then_some(x));
        check(&counts, &expected, true);
        let pairs: Vec<_> = model
            .iter()
            .enumerate()
            .map(|(i, &x)| {
                assert_eq!(counts.count(&i), x);
                (i, x)
            })
            .filter(|&(_, x)| x != 0)
            .collect();
        assert_eq!(counts.total(), model.iter().sum());
        assert_eq!(counts.distinct(), pairs.len());
        assert_eq!(counts.is_empty(), pairs.is_empty());
        assert_eq!(
            counts.iter().map(|(&k, v)| (k, v)).collect::<Vec<_>>(),
            pairs
        );
        assert_eq!(
            counts.mode().map(|(&k, v)| (k, v)),
            pairs
                .iter()
                .copied()
                .min_by_key(|&(_, v)| std::cmp::Reverse(v))
        );
        assert_eq!(
            counts,
            count_table(pairs.iter().flat_map(|&(k, v)| std::iter::repeat_n(k, v)))
        );
    }
}

#[test]
fn registration_and_clear() {
    fn cycle<C, T>(mut a: C, absent: T, value: T, empty_value_registers: bool, ordered: bool)
    where
        C: InsertIfAbsentExt<Key = usize, Value = T>
            + EraseExt
            + ClearExt
            + SetExt
            + LenExt
            + IsEmptyExt
            + HasKeyExt
            + LookupExt
            + EntriesExt,
        T: Copy + Debug + PartialEq,
    {
        for _ in 0..2 {
            ClearExt::clear(&mut a);
            check(&a, &[None], ordered);
            assert_eq!(
                InsertIfAbsentExt::insert_if_absent(&mut a, 0, absent),
                empty_value_registers
            );
            check(&a, &[empty_value_registers.then_some(absent)], ordered);
            assert_eq!(
                EraseExt::erase(&mut a, &0),
                empty_value_registers.then_some(absent)
            );
            assert!(collection::insert_if_absent(&mut a, 0, value));
            assert!(!collection::insert_if_absent(&mut a, 0, absent));
            check(&a, &[Some(value)], ordered);
            assert_eq!(collection::erase(&mut a, &0), Some(value));
            assert_eq!(collection::erase(&mut a, &0), None);
            for v in [absent, value, absent] {
                for _ in 0..2 {
                    SetExt::set(&mut a, 0, v);
                    check(
                        &a,
                        &[(empty_value_registers || v != absent).then_some(v)],
                        ordered,
                    );
                }
            }
            collection::clear(&mut a);
            check(&a, &[None], ordered);
            assign(&mut a, 0, value);
        }
    }
    cycle(HashSet::new(), false, true, false, false);
    cycle(BTreeSet::new(), false, true, false, true);
    cycle(HashMap::new(), false, true, true, false);
    cycle(BTreeMap::new(), false, true, true, true);
    cycle(HashMap::new(), 0, 3, true, false);
    cycle(BTreeMap::new(), 0, 3, true, true);
    cycle(CountTable::new(), 0, 3, false, true);
}

#[test]
fn total_at_limit() {
    let mut table = CountTable::new();
    for n in [usize::MAX, usize::MAX, 1, 0] {
        table.set(0, n);
        assert_eq!(table.total(), n);
        check(&table, &[(n != 0).then_some(n)], true);
    }
    assert!(table.insert_if_absent(0, usize::MAX - 1));
    table.add_at(1, 1);
    table.set(0, usize::MAX - 1);
    assert_eq!(table.total(), usize::MAX);
    assert_eq!(table.erase(&0), Some(usize::MAX - 1));
    assert_eq!(table.total(), 1);
    table.clear();
    assert_eq!(table.total(), 0);
    assert_eq!(table, CountTable::new());
}

#[test]
fn vector_mutations_and_swaps() {
    let mut a = Vec::<i32>::with_capacity(12);
    let mut reference = Vec::new();
    for _ in 0..2 {
        assert_eq!(PopExt::pop(&mut a), reference.pop());
        assert_eq!(collection::pop(&mut a), reference.pop());
        PushExt::push(&mut a, 2);
        reference.push(2);
        collection::push(&mut a, 3);
        reference.push(3);
        assert_eq!(collection::pop(&mut a), reference.pop());
        InsertAtExt::insert_at(&mut a, 0, 1);
        reference.insert(0, 1);
        collection::insert_at(&mut a, 2, 3);
        reference.insert(2, 3);
        assert_eq!(a, reference);
        for (i, j) in [(0, 2), (1, 1)] {
            SwapExt::swap(&mut a, i, j);
            reference.as_mut_slice().swap(i, j);
            assert_eq!(a, reference);
            SwapExt::swap(&mut a[..], i, j);
            reference.as_mut_slice().swap(i, j);
            assert_eq!(a, reference);
        }
        collection::swap(&mut a, 0, 2);
        let (left, right) = reference.split_at_mut(2);
        swap(&mut left[0], &mut right[0]);
        assert_eq!(a, reference);
        assert_eq!(RemoveAtExt::remove_at(&mut a, 2), reference.remove(2));
        assert_eq!(collection::remove_at(&mut a, 0), reference.remove(0));
        a.set(0, a[0] + 1);
        reference[0] += 1;
        assert_eq!(a, reference);
        ClearExt::clear(&mut a);
        reference.clear();
        assert_eq!(a, reference);
        collection::push(&mut a, 1);
        collection::clear(&mut a);
        assert!(a.is_empty());
    }
}

fn must_panic<C: AsRef<[i32]> + ?Sized>(a: &mut C, f: impl FnOnce(&mut C)) {
    let before = a.as_ref().to_vec();
    assert!(catch_unwind(AssertUnwindSafe(|| f(a))).is_err());
    assert_eq!(a.as_ref(), before);
}

#[test]
fn bounds_before_mutation() {
    fn invalid<C>(a: &mut C, k: usize)
    where
        C: SetExt<Key = usize, Value = i32>
            + AddAtExt
            + ChminAtExt
            + ChmaxAtExt
            + SwapExt
            + AsRef<[i32]>
            + ?Sized,
    {
        must_panic(a, |a| a.set(k, 2));
        must_panic(a, |a| a.add_at(k, 2));
        must_panic(a, |a| {
            a.chmin_at(k, 0);
        });
        must_panic(a, |a| {
            a.chmax_at(k, 2);
        });
        for (i, j) in [(0, k), (k, 0), (k, k)] {
            must_panic(a, |a| SwapExt::swap(a, i, j));
        }
    }
    for n in [0, 1, 3] {
        let mut a = Vec::with_capacity(10);
        a.resize(n, 1);
        for k in [n, usize::MAX] {
            invalid(&mut a, k);
            invalid(&mut a[..], k);
            must_panic(&mut a, |a| {
                a.remove_at(k);
            });
        }
        for k in [n + 1, usize::MAX] {
            must_panic(&mut a, |a| a.insert_at(k, 2));
        }
    }
}

#[test]
fn read_only_and_short_lived_key() {
    struct ReadOnly(i32);
    impl CollectionTypes for ReadOnly {
        type Key = String;
        type Value = i32;
    }
    impl LookupExt for ReadOnly {
        fn lookup(&self, k: &String) -> Option<&i32> {
            (k == "key").then_some(&self.0)
        }
    }
    fn borrow<C: LookupExt<Key = String> + ?Sized>(a: &C) -> &C::Value {
        collection::lookup(a, &String::from("key")).unwrap()
    }
    assert_eq!(*borrow(&ReadOnly(7)), 7);
    assert_eq!(*borrow(&HashMap::from([(String::from("key"), 8)])), 8);
    struct Opaque;
    let mut map = HashMap::<Opaque, Opaque, Opaque>::with_hasher(Opaque);
    assert_eq!(collection::len(&map), 0);
    assert!(collection::is_empty(&map));
    assert_eq!(collection::entries(&map).count(), 0);
    collection::clear(&mut map);
    let table = CountTable::<Opaque>::default();
    assert_eq!(table.entries().count(), 0);
}

#[derive(Debug)]
struct Key(usize, &'static str);

impl PartialEq for Key {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}
impl Eq for Key {}
impl Hash for Key {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}
impl Ord for Key {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.cmp(&other.0)
    }
}
impl PartialOrd for Key {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[test]
fn non_clone_and_equivalent_keys() {
    struct Value(i32);
    fn retained<C: SetExt<Key = Key> + EntriesExt + LookupExt + EraseExt + InsertIfAbsentExt>(
        mut a: C,
        value: impl Fn() -> C::Value,
        same: impl Fn(&C::Value, &C::Value) -> bool,
    ) {
        a.set(Key(3, "first"), value());
        a.set(Key(3, "other"), value());
        assert!(!a.insert_if_absent(Key(3, "ignored"), value()));
        {
            let (k, v) = a.entries().next().unwrap();
            assert_eq!(k.borrow().1, "first");
            assert!(same(v, a.lookup(&Key(3, "query")).unwrap()));
        }
        assert!(a.erase(&Key(3, "erase")).is_some());
        a.set(Key(3, "new"), value());
        assert_eq!(a.entries().next().unwrap().0.borrow().1, "new");
    }
    type S = BuildHasherDefault<DefaultHasher>;
    retained(
        HashMap::<_, _, S>::default(),
        || Value(2),
        |x, y| std::ptr::eq(x, y),
    );
    retained(BTreeMap::new(), || Value(2), |x, y| std::ptr::eq(x, y));
    retained(HashSet::<_, S>::default(), || true, bool::eq);
    retained(BTreeSet::new(), || true, bool::eq);
    retained(CountTable::new(), || 3, |x, y| std::ptr::eq(x, y));
    let mut a = vec![Value(1)];
    a.set(0, Value(2));
    assert_eq!(a.lookup(&0).unwrap().0, 2);
    collection::set(&mut a[..], 0, Value(3));
    assert_eq!(a[0].0, 3);
}

#[test]
fn unordered_values() {
    fn test<C: SetExt<Key = usize, Value = f64> + ChminAtExt + ChmaxAtExt + LookupExt + ?Sized>(
        a: &mut C,
    ) {
        a.set(0, 1.);
        assert!(!a.chmin_at(0, f64::NAN));
        assert!(!a.chmax_at(0, f64::NAN));
        assert_eq!(a.lookup(&0), Some(&1.));
        a.set(0, f64::NAN);
        assert!(!a.chmin_at(0, 1.));
        assert!(!a.chmax_at(0, 1.));
        assert!(a.lookup(&0).unwrap().is_nan());
    }
    test(&mut vec![0.]);
    test(&mut [0.][..]);
    test(&mut HashMap::new());
    test(&mut BTreeMap::new());
}

#[test]
fn exactly_one_operation_on_registered_values() {
    use std::cell::Cell;
    thread_local! { static CALLS: Cell<usize> = const {Cell::new(0)}; }
    #[derive(PartialEq)]
    struct Value(i32);
    impl AddAssign for Value {
        fn add_assign(&mut self, rhs: Self) {
            CALLS.set(CALLS.get() + 1);
            self.0 += rhs.0;
        }
    }
    impl PartialOrd for Value {
        fn partial_cmp(&self, rhs: &Self) -> Option<Ordering> {
            CALLS.set(CALLS.get() + 1);
            self.0.partial_cmp(&rhs.0)
        }
    }
    fn test<
        C: AddAtExt<Key = usize, Value = Value> + ChminAtExt + ChmaxAtExt + LookupExt + ?Sized,
    >(
        a: &mut C,
    ) {
        if a.lookup(&0).is_none() {
            a.add_at(0, Value(0));
            assert!(a.chmin_at(1, Value(0)));
            assert!(a.chmax_at(2, Value(0)));
            assert_eq!(CALLS.get(), 0);
        }
        a.add_at(0, Value(2));
        assert_eq!(CALLS.replace(0), 1);
        for v in [2, 1] {
            assert_eq!(a.chmin_at(0, Value(v)), v == 1);
            assert_eq!(CALLS.replace(0), 1);
        }
        for v in [1, 3] {
            assert_eq!(a.chmax_at(0, Value(v)), v == 3);
            assert_eq!(CALLS.replace(0), 1);
        }
    }
    test(&mut vec![Value(0)]);
    test(&mut [Value(0)][..]);
    test(&mut HashMap::new());
    test(&mut BTreeMap::new());
}

#[test]
fn inherent_and_trait_methods_agree() {
    macro_rules! check_size {
        ($a:expr) => {{
            let a = $a;
            assert_eq!(LenExt::len(a), a.len());
            assert_eq!(collection::len(a), a.len());
            assert_eq!(IsEmptyExt::is_empty(a), a.is_empty());
            assert_eq!(collection::is_empty(a), a.is_empty());
        }};
    }
    macro_rules! check_clear {
        ($value:expr) => {{
            let mut direct = $value;
            let mut via_trait = direct.clone();
            let mut via_fn = direct.clone();
            check_size!(&direct);
            direct.clear();
            ClearExt::clear(&mut via_trait);
            collection::clear(&mut via_fn);
            assert_eq!(via_trait, direct);
            assert_eq!(via_fn, direct);
            check_size!(&direct);
        }};
    }
    check_size!(&[1, 2][..]);
    check_size!(&[0; 0][..]);
    check_clear!(vec![1, 2]);
    check_clear!(HashMap::from([(1, 2)]));
    check_clear!(BTreeMap::from([(1, 2)]));
    check_clear!(HashSet::from([1, 2]));
    check_clear!(BTreeSet::from([1, 2]));
    let mut table = count_table([1, 1, 2]);
    for _ in 0..2 {
        assert_eq!(IsEmptyExt::is_empty(&table), table.is_empty());
        assert_eq!(LenExt::len(&table), table.distinct());
        ClearExt::clear(&mut table);
    }
}
