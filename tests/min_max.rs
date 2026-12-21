use competition::{max, min};

#[derive(Debug, PartialEq, Clone, Copy)]
struct Tagged {
    key: i32,
    tag: char,
}

impl PartialOrd for Tagged {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Tagged {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.key.cmp(&other.key)
    }
}

impl Eq for Tagged {}

#[test]
fn picks_smaller_and_larger() {
    assert_eq!(min(1, 2), 1);
    assert_eq!(min(2, 1), 1);
    assert_eq!(max(1, 2), 2);
    assert_eq!(max(2, 1), 2);
}

#[test]
fn ties_return_same_side_as_std() {
    let a = Tagged { key: 0, tag: 'a' };
    let b = Tagged { key: 0, tag: 'b' };
    assert_eq!(min(a, b).tag, 'a');
    assert_eq!(max(a, b).tag, 'b');
}

#[test]
fn integer_bounds() {
    assert_eq!(min(i64::MIN, i64::MAX), i64::MIN);
    assert_eq!(max(i64::MIN, i64::MAX), i64::MAX);
    assert_eq!(min(0u8, u8::MAX), 0);
    assert_eq!(max(0u8, u8::MAX), u8::MAX);
    assert_eq!(min(i128::MIN, i128::MIN), i128::MIN);
    assert_eq!(max(u128::MAX, u128::MAX), u128::MAX);
}

#[test]
fn works_for_non_copy_types() {
    assert_eq!(min("b".to_string(), "a".to_string()), "a");
    assert_eq!(max("b".to_string(), "a".to_string()), "b");
}

#[test]
fn matches_std_on_random_inputs() {
    let mut x: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut next = || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    };
    for _ in 0..10_000 {
        let a = (next() % 21) as i64 - 10;
        let b = (next() % 21) as i64 - 10;
        assert_eq!(min(a, b), std::cmp::min(a, b), "a = {a}, b = {b}");
        assert_eq!(max(a, b), std::cmp::max(a, b), "a = {a}, b = {b}");
        let ta = Tagged {
            key: a as i32,
            tag: 'a',
        };
        let tb = Tagged {
            key: b as i32,
            tag: 'b',
        };
        assert_eq!(min(ta, tb).tag, std::cmp::min(ta, tb).tag);
        assert_eq!(max(ta, tb).tag, std::cmp::max(ta, tb).tag);
    }
}
