use competition::{ChminChmax, chmax, chmin};
use std::cmp::Ordering;

#[test]
fn integer_bounds() {
    macro_rules! check {
        ($($t:ty),*) => { $({
            let (lo,hi)=(<$t>::MIN,<$t>::MAX);
            let mut x=hi;
            assert!(chmin(&mut x,lo));
            assert!(!chmin(&mut x,hi));
            assert_eq!(x,lo);
            assert!(chmax(&mut x,hi));
            assert!(!chmax(&mut x,lo));
            assert_eq!(x,hi);
        })* };
    }
    check!(
        i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize
    );
}

struct Entry {
    key: i32,
    id: String,
}

impl PartialEq for Entry {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key
    }
}
impl PartialOrd for Entry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.key.partial_cmp(&other.key)
    }
}

#[test]
fn equal_keys_keep_original_entry() {
    let entry = |id: &str| Entry {
        key: 3,
        id: id.to_owned(),
    };
    let mut x = entry("original");
    assert!(!chmin(&mut x, entry("min")));
    assert_eq!(x.id, "original");
    assert!(!chmax(&mut x, entry("max")));
    assert_eq!(x.id, "original");
}

#[test]
fn floats_and_nan() {
    let mut x = 1.0;
    assert!(chmin(&mut x, -0.5));
    assert_eq!(x, -0.5);
    assert!(chmax(&mut x, 2.5));
    assert_eq!(x, 2.5);
    for update in [chmin::<f64>, chmax] {
        assert!(!update(&mut x, f64::NAN));
        assert_eq!(x, 2.5);
        let mut nan = f64::NAN;
        assert!(!update(&mut nan, x));
        assert!(nan.is_nan());
    }
}

#[test]
fn random_methods_match_functions() {
    let mut seed = 0x66ab_cdef_u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed as i8
    };
    for _ in 0..10_000 {
        let (x, y) = (next(), next());
        let (mut a, mut b) = (x, x);
        assert_eq!(chmin(&mut a, y), b.chmin(y), "{x}, {y}");
        assert_eq!((a, b), (x.min(y), x.min(y)), "{x}, {y}");
        let (mut a, mut b) = (x, x);
        assert_eq!(chmax(&mut a, y), b.chmax(y), "{x}, {y}");
        assert_eq!((a, b), (x.max(y), x.max(y)), "{x}, {y}");
    }
}

#[test]
fn macros_read_before_borrowing_destination() {
    let mut dp = vec![3, 10];
    let (i, j, cost) = (1, 0, 2);
    assert!(chmin!(dp[i], dp[j] + cost));
    assert_eq!(dp, [3, 5]);
    assert!(chmax!(dp[j], dp[i] + cost));
    assert_eq!(dp, [7, 5]);
    assert!(chmin!(dp[i], dp[i] - 1));
    assert!(chmax!(dp[j], dp[j] + 1));
    assert_eq!(dp, [8, 4]);
}

#[test]
fn macros_evaluate_value_then_index_once() {
    let mut log = Vec::new();
    let mut dp = [2, 5];
    let mut index = |i: usize| {
        log.push(i);
        i
    };
    assert!(chmin!(dp[index(1)], dp[index(0)]));
    assert!(!chmax!(dp[index(0)], dp[index(1)]));
    assert_eq!(log, [0, 1, 1, 0]);
    assert_eq!(dp, [2, 2]);
}

#[test]
fn macros_accept_constant_imported_as_value() {
    const LIMIT: i32 = 5;
    use LIMIT as value;

    let mut x = 8;
    assert!(chmin!(x, value));
    assert_eq!(x, 5);
    assert!(chmax!(x, value + 1));
    assert_eq!(x, 6);
}
