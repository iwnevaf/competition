use competition::{
    BinarySearchRangeExt, CoordinateCompression, CoordinateCompressionExt, CountTableExt, compress,
};
use std::cmp::Ordering;
use std::time::{Duration, Instant};

#[test]
fn empty_input_gives_empty_table() {
    let (ranks, comp) = compress(Vec::<i32>::new());
    assert!(ranks.is_empty());
    assert!(comp.is_empty());
    assert_eq!(comp.len(), 0);
    assert_eq!(comp.values(), &[] as &[i32]);
    assert_eq!(comp.rank(&1), None);
    assert_eq!((comp.lower_bound(&1), comp.upper_bound(&1)), (0, 0));
    assert_eq!(comp, CoordinateCompression::new(Vec::<i32>::new()));
    assert_eq!(comp, CoordinateCompression::default());
}

#[test]
fn assigns_ranks_without_gaps_for_duplicates() {
    let (ranks, comp) = compress([30, 10, 20, 10]);
    assert_eq!(ranks, [2, 0, 1, 0]);
    assert_eq!(comp.values(), [10, 20, 30]);
    assert_eq!(comp.len(), 3);
    assert_eq!(comp.value(1), &20);
}

#[test]
fn handles_all_same_and_all_distinct_inputs() {
    let (ranks, comp) = compress([4_u8; 5]);
    assert_eq!(ranks, [0; 5]);
    assert_eq!(comp.values(), [4]);

    let (ranks, comp) = compress([3, 1, 2]);
    assert_eq!(ranks, [2, 0, 1]);
    assert_eq!(comp.values(), [1, 2, 3]);
}

#[test]
fn handles_negative_and_extreme_values() {
    let (ranks, comp) = compress([0, i64::MAX, -5, i64::MIN, -5]);
    assert_eq!(ranks, [2, 3, 1, 0, 1]);
    assert_eq!(comp.values(), [i64::MIN, -5, 0, i64::MAX]);
    assert_eq!(comp.rank(&i64::MIN), Some(0));
    assert_eq!(comp.rank(&i64::MAX), Some(3));
    assert_eq!(comp.upper_bound(&i64::MAX), 4);
    assert_eq!(comp.lower_bound(&i64::MIN), 0);
}

#[test]
fn rank_finds_only_present_values() {
    let comp = CoordinateCompression::new([10, 30, 50]);
    assert_eq!(comp.rank(&10), Some(0));
    assert_eq!(comp.rank(&30), Some(1));
    assert_eq!(comp.rank(&50), Some(2));
    for absent in [0, 20, 40, 60] {
        assert_eq!(comp.rank(&absent), None, "absent={absent}");
    }
}

#[test]
fn bounds_cover_present_absent_and_out_of_range_values() {
    let comp = CoordinateCompression::new([10, 20, 30, 40]);
    // (x, lower_bound, upper_bound)
    let cases = [
        (5, 0, 0),
        (10, 0, 1),
        (15, 1, 1),
        (20, 1, 2),
        (30, 2, 3),
        (40, 3, 4),
        (45, 4, 4),
    ];
    for (x, lower, upper) in cases {
        assert_eq!(comp.lower_bound(&x), lower, "x={x}");
        assert_eq!(comp.upper_bound(&x), upper, "x={x}");
    }
    assert_eq!(comp.lower_bound(&15)..comp.upper_bound(&30), 1..3);
}

#[test]
fn bounds_match_first_true_on_the_ranks() {
    let comp = CoordinateCompression::new([-7, -2, 0, 3, 3, 9]);
    for x in -10..=12 {
        assert_eq!(
            comp.lower_bound(&x),
            (0..comp.len()).first_true(|i| *comp.value(i) >= x),
            "x={x}"
        );
        assert_eq!(
            comp.upper_bound(&x),
            (0..comp.len()).first_true(|i| *comp.value(i) > x),
            "x={x}"
        );
    }
}

#[test]
fn works_with_non_copy_values_and_borrowed_lookups() {
    let comp = CoordinateCompression::new(["pear", "apple", "fig", "apple"].map(String::from));
    assert_eq!(comp.values(), ["apple", "fig", "pear"]);
    assert_eq!(comp.rank("fig"), Some(1));
    assert_eq!(comp.rank("kiwi"), None);
    assert_eq!(comp.lower_bound("kiwi"), 2);
    assert_eq!(comp.upper_bound("fig"), 2);
}

#[test]
fn pairs_with_an_id_keep_equal_values_apart() {
    let (ranks, comp) = compress([(5, 0), (3, 1), (5, 2)]);
    assert_eq!(ranks, [1, 0, 2]);
    assert_eq!(comp.len(), 3);
}

#[test]
#[should_panic]
fn value_panics_out_of_range() {
    CoordinateCompression::new([1, 2]).value(2);
}

/// `Ord` はキーだけを見るので、メモが違っても等しい。
#[derive(Clone, Debug)]
struct Tagged {
    key: i32,
    memo: &'static str,
}

impl PartialEq for Tagged {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key
    }
}
impl Eq for Tagged {}
impl PartialOrd for Tagged {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Tagged {
    fn cmp(&self, other: &Self) -> Ordering {
        self.key.cmp(&other.key)
    }
}

#[test]
fn keeps_the_first_of_equal_elements() {
    let tagged = |key, memo| Tagged { key, memo };
    let input = || {
        [
            tagged(2, "a"),
            tagged(1, "b"),
            tagged(2, "c"),
            tagged(1, "d"),
        ]
    };

    let (ranks, comp) = compress(input());
    assert_eq!(ranks, [1, 0, 1, 0]);
    let memos: Vec<_> = comp.values().iter().map(|t| t.memo).collect();
    assert_eq!(memos, ["b", "a"]);

    let comp = CoordinateCompression::new(input());
    let memos: Vec<_> = comp.values().iter().map(|t| t.memo).collect();
    assert_eq!(memos, ["b", "a"]);
}

#[test]
fn all_entry_points_agree() {
    let values = || [4_i32, -1, 4, 9, -1].into_iter();
    let (ranks, comp) = compress(values());
    assert_eq!(values().compress(), (ranks.clone(), comp.clone()));
    assert_eq!(values().collect::<CoordinateCompression<_>>(), comp);
    assert_eq!(CoordinateCompression::new(values()), comp);
    for (rank, value) in ranks.iter().zip(values()) {
        assert_eq!(*comp.value(*rank), value);
    }
}

// 仕様 Issue の `solve` 案 1・2。

#[test]
fn solve_counts_after_compression() {
    fn solve(a: Vec<i64>) -> Vec<usize> {
        let (ranks, comp) = compress(a);
        ranks.into_iter().count_table_dense(comp.len())
    }
    assert_eq!(solve(vec![1_000_000_000, 5, 1_000_000_000, -3]), [1, 1, 2]);
    assert_eq!(solve(vec![]), Vec::<usize>::new());
}

#[test]
fn solve_ranks_of_each_element() {
    fn solve(a: Vec<i64>) -> Vec<usize> {
        let (ranks, _) = a.into_iter().compress();
        ranks
    }
    assert_eq!(solve(vec![7, 7, -1, 100]), [1, 1, 0, 2]);
}

// 乱択テスト。失敗時は seed を表示する。

struct Rng(u64);

impl Rng {
    fn next(&mut self, bound: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % bound
    }
}

#[test]
fn random_inputs_match_sort_and_dedup() {
    for seed in 1..=500_u64 {
        let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let range = 1 + rng.next(12) as i32;
        let values: Vec<i32> = (0..rng.next(30))
            .map(|_| rng.next(range as u64) as i32 - range / 2)
            .collect();

        let mut expected = values.clone();
        expected.sort_unstable();
        expected.dedup();

        let (ranks, comp) = compress(values.iter().copied());
        assert_eq!(comp.values(), expected, "seed={seed}");
        assert_eq!(
            comp,
            CoordinateCompression::new(values.iter().copied()),
            "seed={seed}"
        );
        assert_eq!(
            comp,
            values.iter().copied().collect::<CoordinateCompression<_>>(),
            "seed={seed}"
        );
        assert_eq!(ranks.len(), values.len(), "seed={seed}");
        for (i, &value) in values.iter().enumerate() {
            assert_eq!(*comp.value(ranks[i]), value, "seed={seed}, i={i}");
        }

        for x in (-range - 2)..=(range + 2) {
            let lower = expected.iter().filter(|&&v| v < x).count();
            let upper = expected.iter().filter(|&&v| v <= x).count();
            assert_eq!(comp.lower_bound(&x), lower, "seed={seed}, x={x}");
            assert_eq!(comp.upper_bound(&x), upper, "seed={seed}, x={x}");
            let rank = expected.iter().position(|&v| v == x);
            assert_eq!(comp.rank(&x), rank, "seed={seed}, x={x}");
        }
    }
}

/// 入力条件: `n = 5 * 10^5` 個の整数（値の範囲 `0..10^9`、異なる値は最大 `n` 種類）。
/// 時間上限: `compress` と全要素の `rank` をそれぞれ 5 秒
/// （`cargo test` の dev プロファイルでも測る。リリースビルドではさらに短い）。
#[test]
fn large_inputs_finish_within_the_time_limit() {
    const N: usize = 500_000;
    const LIMIT: Duration = Duration::from_secs(5);
    let mut rng = Rng(0x1234_5678_9ABC_DEF1);
    let values: Vec<u32> = (0..N).map(|_| rng.next(1_000_000_000) as u32).collect();

    let start = Instant::now();
    let (ranks, comp) = compress(values.iter().copied());
    let elapsed = start.elapsed();
    assert!(elapsed < LIMIT, "compress に {elapsed:?} かかった");
    assert_eq!(ranks.len(), N);

    let start = Instant::now();
    for (&value, &rank) in values.iter().zip(&ranks) {
        assert_eq!(comp.rank(&value), Some(rank));
    }
    let elapsed = start.elapsed();
    assert!(elapsed < LIMIT, "全要素の rank に {elapsed:?} かかった");
}
