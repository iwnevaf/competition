use super::Submission;
use std::fmt::Write;
use std::time::Duration;

const N: usize = 500_000;
const LIMIT: Duration = Duration::from_secs(if cfg!(debug_assertions) { 15 } else { 5 });
const SMALL: Duration = Duration::from_secs(2);

struct Rng(u64);

impl Rng {
    fn below(&mut self, bound: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as usize % bound
    }

    fn value(&mut self) -> i64 {
        self.below(21) as i64 - 10
    }
}

fn join(values: &[i64]) -> String {
    values.iter().map(|v| format!("{v} ")).collect()
}

fn answers(s: &Submission, input: &str, limit: Duration) -> Vec<i64> {
    s.run(input, limit)
        .split_whitespace()
        .map(|t| t.parse().unwrap())
        .collect()
}

#[test]
fn fenwick_inversion() {
    let id = "fenwick_inversion";
    let s = Submission::compile(id, &["scanner", "coordinate_compression", "fenwick_tree"]);
    s.samples(id, |_, _| {});
    let mut rng = Rng(0x1111_2222_3333_4445);
    for n in (0..=20).cycle().take(60) {
        let a: Vec<i64> = (0..n).map(|_| rng.value()).collect();
        let expected = (0..n)
            .map(|i| a[i + 1..].iter().filter(|&&y| a[i] > y).count() as i64)
            .sum::<i64>();
        let input = format!("{n}\n{}\n", join(&a));
        assert_eq!(answers(&s, &input, SMALL), [expected], "input={input}");
    }

    let a: Vec<i64> = (0..N as i64).rev().collect();
    let input = format!("{N}\n{}\n", join(&a));
    assert_eq!(
        answers(&s, &input, LIMIT),
        [(N as i64) * (N as i64 - 1) / 2]
    );
}

#[test]
fn fenwick_point_updates() {
    let id = "fenwick_point_updates";
    let s = Submission::compile(id, &["scanner", "fenwick_tree"]);
    s.samples(id, |_, _| {});
    let mut rng = Rng(0x5555_6666_7777_8889);
    for n in (1..=20).cycle().take(40) {
        let mut a: Vec<i64> = (0..n).map(|_| rng.value()).collect();
        let mut input = format!("{n} 50\n{}\n", join(&a));
        let mut expected = Vec::new();
        for _ in 0..50 {
            let (kind, p, x) = (rng.below(4), rng.below(n), rng.value());
            match kind {
                0 => {
                    writeln!(input, "0 {p} {x}").unwrap();
                    a[p] += x;
                }
                1 => {
                    writeln!(input, "1 {p} {x}").unwrap();
                    a[p] = x;
                }
                2 => {
                    writeln!(input, "2 {p}").unwrap();
                    expected.push(a[p]);
                }
                _ => {
                    let r = p + rng.below(n - p + 1);
                    writeln!(input, "3 {p} {r}").unwrap();
                    expected.push(a[p..r].iter().sum());
                }
            }
        }
        assert_eq!(answers(&s, &input, SMALL), expected, "input={input}");
    }

    let mut input = format!("{N} {N}\n{}\n", join(&vec![1; N]));
    let mut expected = Vec::new();
    for i in 0..N / 2 {
        writeln!(input, "1 {i} 2\n3 0 {N}").unwrap();
        expected.push((N + i + 1) as i64);
    }
    assert_eq!(answers(&s, &input, LIMIT), expected);
}

#[test]
fn fenwick_max_increasing_sum() {
    let id = "fenwick_max_increasing_sum";
    let s = Submission::compile(id, &["scanner", "coordinate_compression", "fenwick_tree"]);
    s.samples(id, |_, _| {});
    let mut rng = Rng(0x9999_aaaa_bbbb_cccd);
    for n in (0..=20).cycle().take(60) {
        let h: Vec<i64> = (0..n).map(|_| rng.value()).collect();
        let w: Vec<i64> = (0..n).map(|_| rng.below(10) as i64 + 1).collect();
        let mut best = vec![0; n];
        for i in 0..n {
            let previous = (0..i).filter(|&j| h[j] < h[i]).map(|j| best[j]).max();
            best[i] = w[i] + previous.unwrap_or(0);
        }
        let input = format!("{n}\n{}\n{}\n", join(&h), join(&w));
        let expected = best.into_iter().max().unwrap_or(0);
        assert_eq!(answers(&s, &input, SMALL), [expected], "input={input}");
    }

    let h: Vec<i64> = (0..N as i64).collect();
    let input = format!("{N}\n{}\n{}\n", join(&h), join(&vec![1_000_000_000; N]));
    assert_eq!(answers(&s, &input, LIMIT), [N as i64 * 1_000_000_000]);
}
