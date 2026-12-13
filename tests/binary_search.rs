use competition::{BinarySearchInteger, BinarySearchRangeExt, first_true, last_true};
use std::fmt::Debug;
use std::ops::Range;
use std::panic::catch_unwind;
use std::sync::atomic::{AtomicUsize, Ordering};

fn assert_boundaries<T>(range: Range<T>, cut: T, first: T, last: Option<T>)
where
    T: BinarySearchInteger + Debug,
{
    let check = |value| {
        assert!(range.contains(&value), "{value:?} is outside {range:?}");
        value >= cut
    };

    assert_eq!(
        first_true(range.clone(), check),
        first,
        "range={range:?}, cut={cut:?}"
    );
    assert_eq!(range.clone().first_true(check), first);
    assert_eq!(
        last_true(range.clone(), |value| !check(value)),
        last,
        "range={range:?}, cut={cut:?}"
    );
    assert_eq!(range.clone().last_true(|value| !check(value)), last);
}

#[test]
fn handles_empty_singleton_and_negative_ranges() {
    assert_boundaries(3_i32..3, 3, 3, None);
    assert_boundaries(-5..-4, -5, -5, None);
    assert_boundaries(-5..-4, -4, -4, Some(-5));
    assert_boundaries(-6..-3, -5, -5, Some(-6));
    assert_boundaries(-2..3, 0, 0, Some(-1));
}

#[test]
fn rejects_reversed_ranges_before_calling_predicate() {
    let (start, end) = (5_i32, 2);
    let range = start..end;
    let calls = AtomicUsize::new(0);
    let check = |_| {
        calls.fetch_add(1, Ordering::Relaxed);
        false
    };

    assert!(catch_unwind(|| first_true(range.clone(), check)).is_err());
    assert!(catch_unwind(|| range.clone().first_true(check)).is_err());
    assert!(catch_unwind(|| last_true(range.clone(), check)).is_err());
    assert!(catch_unwind(|| range.last_true(check)).is_err());
    assert_eq!(calls.load(Ordering::Relaxed), 0);
}

#[test]
fn handles_primitive_integer_limits() {
    macro_rules! check_limits {
        ($($integer:ty),* $(,)?) => {
            $(
                let (min, max) = (<$integer>::MIN, <$integer>::MAX);
                assert_boundaries(min..max, min, min, None);
                assert_boundaries(min..max, min + 1, min + 1, Some(min));
                assert_boundaries(min..max, max - 1, max - 1, Some(max - 2));
                assert_boundaries(min..max, max, max, Some(max - 1));
                assert_boundaries(min..min + 2, min + 1, min + 1, Some(min));
                assert_boundaries(max - 2..max, max - 1, max - 1, Some(max - 2));
            )*
        };
    }

    check_limits!(
        i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize
    );
    assert_boundaries(i128::MIN..i128::MAX, 0, 0, Some(-1));
}

fn compare_with_linear_search(range: Range<i32>, cut: i32) {
    let first = range
        .clone()
        .find(|&value| value >= cut)
        .unwrap_or(range.end);
    let last = range.clone().rev().find(|&value| value < cut);
    assert_boundaries(range, cut, first, last);
}

#[test]
fn matches_linear_search_on_small_ranges() {
    for start in -5..=5 {
        for end in start..=5 {
            for cut in -6..=6 {
                compare_with_linear_search(start..end, cut);
            }
        }
    }
}

#[test]
fn matches_linear_search_on_random_ranges() {
    let mut state = 0xc39c_8f2a_a806_98b7_u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % 201) as i32 - 100
    };

    for _ in 0..2_000 {
        let (a, b, cut) = (next(), next(), next());
        compare_with_linear_search(a.min(b)..a.max(b), cut);
    }
}

#[test]
fn evaluates_at_most_128_candidates_over_the_widest_range() {
    let range = i128::MIN..i128::MAX;
    let mut calls = 0;
    assert_eq!(
        first_true(range.clone(), |value| {
            calls += 1;
            value >= 0
        }),
        0
    );
    assert!(calls <= 128, "{calls} predicate calls");

    let mut calls = 0;
    assert_eq!(
        last_true(range, |value| {
            calls += 1;
            value < 0
        }),
        Some(-1)
    );
    assert!(calls <= 128, "{calls} predicate calls");
}
