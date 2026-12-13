use competition::{PrefixSumsExt, prefix_sums};
use std::num::Wrapping;
use std::ops::Add;

#[test]
fn accepts_owned_and_borrowed_vectors() {
    let values = vec![3_i64, -5, 4];
    let expected = [0, 3, -2, 2];
    assert_eq!(prefix_sums(values.iter().copied(), 0), expected);
    assert_eq!(prefix_sums(values, 0), expected);
}

#[test]
fn accepts_a_chain_with_an_unknown_length() {
    let values = || {
        (1_u64..=5)
            .map(|value| value * 2)
            .filter(|value| value % 4 == 0)
            .chain([10])
    };
    let sums = prefix_sums(values(), 0);
    assert_eq!(sums, [0, 4, 12, 22]);
    assert_eq!(values().prefix_sums(0), sums);
}

#[test]
fn can_keep_reading_an_iterator_after_a_prefix() {
    let mut values = [3_i32, 1, 4, 1].into_iter();

    assert_eq!(values.by_ref().take(2).prefix_sums(0), [0, 3, 4]);
    assert_eq!(values.collect::<Vec<_>>(), [4, 1]);
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Text(String);

impl Add for Text {
    type Output = Self;

    fn add(mut self, other: Self) -> Self {
        self.0.push_str(&other.0);
        self
    }
}

#[test]
fn accepts_non_copy_values_and_preserves_order() {
    let values = ["a", "b", "c"].map(|value| Text(value.to_owned()));
    let outputs = prefix_sums(values, Text(String::new()));
    let expected = ["", "a", "ab", "abc"].map(|value| Text(value.to_owned()));

    assert_eq!(outputs, expected);
}

#[test]
fn uses_the_elements_addition_rule() {
    let sums = prefix_sums([Wrapping(u8::MAX), Wrapping(2)], Wrapping(0));
    assert_eq!(sums, [Wrapping(0), Wrapping(u8::MAX), Wrapping(1)]);
}

#[test]
fn matches_naive_sum_for_every_range_of_small_inputs() {
    let inputs: [&[i64]; 4] = [&[], &[0], &[3, -5, 4], &[-2, 0, -6, 7, 1]];
    for values in inputs {
        let sums = values.iter().copied().prefix_sums(0);
        assert_eq!(sums.len(), values.len() + 1);

        for l in 0..=values.len() {
            for r in l..=values.len() {
                let expected = values[l..r].iter().sum();
                assert_eq!(
                    sums[r] - sums[l],
                    expected,
                    "values={values:?}, l={l}, r={r}"
                );
            }
        }
    }
}
