use competition::{CountTable, CountTableExt, count_table, count_table_dense};
use std::time::{Duration, Instant};

fn entries<K: Ord + Clone>(table: &CountTable<K>) -> Vec<(K, usize)> {
    table
        .iter()
        .map(|(key, count)| (key.clone(), count))
        .collect()
}

#[test]
fn empty_input_gives_empty_table() {
    let table = count_table(Vec::<i32>::new());
    assert!(table.is_empty());
    assert_eq!(table.total(), 0);
    assert_eq!(table.distinct(), 0);
    assert_eq!(table.count(&1), 0);
    assert_eq!(table.mode(), None);
    assert_eq!(table.iter().count(), 0);
    assert_eq!(table, CountTable::new());
}

#[test]
fn counts_single_same_and_distinct_inputs() {
    let single = count_table([7_u8]);
    assert_eq!(entries(&single), [(7, 1)]);

    let same = count_table([4_i64; 5]);
    assert_eq!(entries(&same), [(4, 5)]);
    assert_eq!((same.total(), same.distinct()), (5, 1));

    let distinct = count_table([3_i64, -1, 2]);
    assert_eq!(entries(&distinct), [(-1, 1), (2, 1), (3, 1)]);
    assert_eq!((distinct.total(), distinct.distinct()), (3, 3));
}

#[test]
fn count_of_missing_key_is_zero() {
    let table = count_table([1, 1, 2]);
    assert_eq!(table.count(&1), 2);
    assert_eq!(table.count(&2), 1);
    assert_eq!(table.count(&0), 0);
    assert_eq!(table.count(&i32::MAX), 0);
}

#[test]
fn add_many_with_zero_does_not_create_a_key() {
    let mut table = CountTable::new();
    table.add_many(5, 0);
    assert!(table.is_empty());
    assert_eq!(table, CountTable::new());

    table.add_many(5, 3);
    table.add_many(5, 0);
    table.add(5);
    assert_eq!(entries(&table), [(5, 4)]);
    assert_eq!(table.total(), 4);
}

#[test]
fn remove_reports_whether_it_removed() {
    let mut table = count_table([1, 1, 2]);
    assert!(!table.remove(&3));
    assert!(table.remove(&1));
    assert_eq!(table.count(&1), 1);
    assert!(table.remove(&1));
    assert!(!table.remove(&1));
    assert_eq!(table.count(&1), 0);
    assert_eq!(table.total(), 1);
}

#[test]
fn a_key_removed_to_zero_leaves_no_trace() {
    let mut table = count_table([1, 2, 2]);
    assert!(table.remove(&1));
    assert_eq!(table.distinct(), 1);
    assert_eq!(entries(&table), [(2, 2)]);
    assert_eq!(table, count_table([2, 2]));

    assert!(table.remove(&2));
    assert!(table.remove(&2));
    assert!(table.is_empty());
    assert_eq!(table.mode(), None);
    assert_eq!(table, CountTable::new());
}

#[test]
fn equal_multisets_are_equal_regardless_of_construction() {
    let mut built = CountTable::new();
    built.add_many(3, 2);
    built.add(1);
    built.add(9);
    built.remove(&9);
    assert_eq!(built, count_table([1, 3, 3]));
    assert_eq!(built, count_table([3, 1, 3]));
    assert_ne!(built, count_table([1, 3]));
}

#[test]
fn mode_returns_the_smallest_key_on_ties() {
    assert_eq!(count_table([5, 2, 5, 2, 9]).mode(), Some((&2, 2)));
    assert_eq!(count_table([9, 9, 1, 1, 4, 4, 0]).mode(), Some((&1, 2)));
    assert_eq!(count_table([-3, 8, 8]).mode(), Some((&8, 2)));
    assert_eq!(count_table([-3, 8]).mode(), Some((&-3, 1)));
}

#[test]
fn iterates_in_ascending_key_order() {
    let table = count_table([5, 1, 3, 1, 5, 5]);
    assert_eq!(entries(&table), [(1, 2), (3, 1), (5, 3)]);
    assert_eq!(
        table.into_iter().collect::<Vec<_>>(),
        [(1, 2), (3, 1), (5, 3)]
    );
}

#[test]
fn works_with_non_copy_keys_and_borrowed_lookups() {
    let table = count_table(["b", "a", "b"].map(String::from));
    assert_eq!(table.count("a"), 1);
    assert_eq!(table.count("b"), 2);
    assert_eq!(table.count("c"), 0);

    let mut table = table;
    assert!(table.remove("b"));
    assert_eq!(table.count("b"), 1);
    assert_eq!(table.mode(), Some((&"a".to_owned(), 1)));
}

#[test]
fn all_entry_points_agree() {
    let values = || [4_u32, 1, 4, 4, 2, 1].into_iter();
    let expected = count_table(values());
    assert_eq!(values().count_table(), expected);
    assert_eq!(values().collect::<CountTable<_>>(), expected);

    let mut extended = CountTable::new();
    extended.extend(values().take(3));
    extended.extend(values().skip(3));
    assert_eq!(extended, expected);

    let sparse = entries(&expected);
    let dense = values().map(|v| v as usize).count_table_dense(5);
    assert_eq!(dense, [0, 2, 1, 0, 3]);
    for (key, count) in sparse {
        assert_eq!(dense[key as usize], count);
    }
}

#[test]
fn can_keep_reading_an_iterator_after_a_prefix() {
    let mut values = [1, 1, 2, 3].into_iter();
    assert_eq!(values.by_ref().take(2).count_table(), count_table([1, 1]));
    assert_eq!(values.collect::<Vec<_>>(), [2, 3]);
}

#[test]
fn dense_counts_fill_the_whole_range() {
    assert_eq!(count_table_dense([], 0), Vec::<usize>::new());
    assert_eq!(count_table_dense([], 3), [0, 0, 0]);
    assert_eq!(count_table_dense([2, 0, 2, 2], 3), [1, 0, 3]);
    assert_eq!(count_table_dense([0], 1), [1]);
    assert_eq!([1_usize, 1].into_iter().count_table_dense(2), [0, 2]);
}

#[test]
#[should_panic(expected = "size = 3")]
fn dense_counts_reject_a_value_out_of_range() {
    count_table_dense([0, 3], 3);
}

#[test]
#[should_panic(expected = "size = 0")]
fn dense_counts_reject_any_value_for_zero_size() {
    count_table_dense([0], 0);
}

// 以下は仕様 Issue の `solve` 案 1〜4。

#[test]
fn solve_most_frequent_value() {
    fn solve(a: Vec<i64>) -> (i64, usize) {
        let table = count_table(a);
        let (value, count) = table.mode().unwrap();
        (*value, count)
    }
    assert_eq!(solve(vec![3, -1, 3, -1, 7]), (-1, 2));
}

#[test]
fn solve_anagram() {
    fn solve(s: &str, t: &str) -> bool {
        s.chars().count_table() == t.chars().count_table()
    }
    assert!(solve("listen", "silent"));
    assert!(!solve("listen", "silenc"));
    assert!(solve("", ""));
}

#[test]
fn solve_max_distinct_in_window() {
    fn solve(a: &[u32], k: usize) -> usize {
        let mut window = CountTable::new();
        let mut best = 0;
        for (i, &x) in a.iter().enumerate() {
            window.add(x);
            if i >= k {
                window.remove(&a[i - k]);
            }
            if i + 1 >= k {
                best = best.max(window.distinct());
            }
        }
        best
    }
    assert_eq!(solve(&[1, 2, 1, 3, 3, 4], 3), 3);
    assert_eq!(solve(&[5, 5, 5], 2), 1);
}

#[test]
fn solve_equal_pairs_with_dense_counts() {
    fn solve(a: Vec<usize>, m: usize) -> usize {
        let cnt = a.into_iter().count_table_dense(m);
        cnt.iter().map(|&c| c * c.saturating_sub(1) / 2).sum()
    }
    assert_eq!(solve(vec![0, 1, 0, 0, 2, 1], 3), 4);
    assert_eq!(solve(vec![], 3), 0);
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

/// 多重集合を `Vec` で持つ愚直な実装。
#[derive(Default)]
struct Naive(Vec<i32>);

impl Naive {
    fn count(&self, key: i32) -> usize {
        self.0.iter().filter(|&&x| x == key).count()
    }

    fn remove(&mut self, key: i32) -> bool {
        match self.0.iter().position(|&x| x == key) {
            Some(i) => {
                self.0.swap_remove(i);
                true
            }
            None => false,
        }
    }

    fn entries(&self) -> Vec<(i32, usize)> {
        let mut sorted = self.0.clone();
        sorted.sort_unstable();
        let mut entries: Vec<(i32, usize)> = Vec::new();
        for x in sorted {
            match entries.last_mut() {
                Some((key, count)) if *key == x => *count += 1,
                _ => entries.push((x, 1)),
            }
        }
        entries
    }
}

#[test]
fn random_operations_match_naive_multiset() {
    for seed in 1..=300_u64 {
        let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let range = 1 + rng.next(8) as i32;
        let mut table = CountTable::new();
        let mut naive = Naive::default();

        for step in 0..60 {
            let key = rng.next(range as u64) as i32 - range / 2;
            match rng.next(4) {
                0 | 1 => {
                    table.add(key);
                    naive.0.push(key);
                }
                2 => {
                    let times = rng.next(3) as usize;
                    table.add_many(key, times);
                    naive.0.extend(std::iter::repeat_n(key, times));
                }
                _ => assert_eq!(
                    table.remove(&key),
                    naive.remove(key),
                    "seed={seed}, step={step}"
                ),
            }

            let expected = naive.entries();
            assert_eq!(entries(&table), expected, "seed={seed}, step={step}");
            assert_eq!(table.total(), naive.0.len(), "seed={seed}, step={step}");
            assert_eq!(table.distinct(), expected.len(), "seed={seed}, step={step}");
            assert_eq!(
                table.count(&key),
                naive.count(key),
                "seed={seed}, step={step}"
            );
            let mode = expected
                .iter()
                .fold(None, |best: Option<(i32, usize)>, &(key, count)| {
                    best.filter(|&(_, c)| c >= count).or(Some((key, count)))
                });
            assert_eq!(
                table.mode().map(|(key, count)| (*key, count)),
                mode,
                "seed={seed}, step={step}"
            );
            assert_eq!(
                table,
                expected.iter().fold(CountTable::new(), |mut t, &(k, c)| {
                    t.add_many(k, c);
                    t
                })
            );
        }
    }
}

#[test]
fn random_dense_counts_match_sparse_counts() {
    for seed in 1..=200_u64 {
        let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let size = rng.next(10) as usize;
        let values: Vec<usize> = if size == 0 {
            Vec::new()
        } else {
            (0..rng.next(40))
                .map(|_| rng.next(size as u64) as usize)
                .collect()
        };

        let dense = count_table_dense(values.iter().copied(), size);
        let sparse = count_table(values.iter().copied());
        assert_eq!(dense.len(), size, "seed={seed}");
        for (v, &count) in dense.iter().enumerate() {
            assert_eq!(count, sparse.count(&v), "seed={seed}, v={v}");
        }
        assert_eq!(dense.iter().sum::<usize>(), values.len(), "seed={seed}");
    }
}

/// 入力条件: `n = 5 * 10^5` 個の整数。疎な表は異なるキーが最大 `n` 種類
/// （値の範囲 `0..10^9`）、配列は値の範囲 `0..n`。時間上限: それぞれ 5 秒
/// （`cargo test` の dev プロファイルでも測る。リリースビルドではさらに短い）。
#[test]
fn large_inputs_finish_within_the_time_limit() {
    const N: usize = 500_000;
    const LIMIT: Duration = Duration::from_secs(5);
    let mut rng = Rng(0x1234_5678_9ABC_DEF1);
    let sparse_values: Vec<u32> = (0..N).map(|_| rng.next(1_000_000_000) as u32).collect();
    let dense_values: Vec<usize> = (0..N).map(|_| rng.next(N as u64) as usize).collect();

    let start = Instant::now();
    let table = count_table(sparse_values.iter().copied());
    let elapsed = start.elapsed();
    assert!(elapsed < LIMIT, "疎な表の構築に {elapsed:?} かかった");
    assert_eq!(table.total(), N);

    let start = Instant::now();
    let dense = count_table_dense(dense_values.iter().copied(), N);
    let elapsed = start.elapsed();
    assert!(elapsed < LIMIT, "配列の構築に {elapsed:?} かかった");
    assert_eq!(dense.iter().sum::<usize>(), N);

    let mut table = table;
    let start = Instant::now();
    for &value in &sparse_values {
        assert!(table.remove(&value));
    }
    let elapsed = start.elapsed();
    assert!(elapsed < LIMIT, "全要素の remove に {elapsed:?} かかった");
    assert!(table.is_empty());
}
