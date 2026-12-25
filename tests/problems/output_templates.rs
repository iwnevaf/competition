use super::Submission;
use std::time::Duration;

const MODULES: &[&str] = &["scanner", "yes_no", "index_or_minus_one", "display_line"];
const LIMIT: Duration = Duration::from_secs(2);

struct Rng(u64);
impl Rng {
    fn next(&mut self, bound: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % bound
    }
    fn array(&mut self, n: usize, bound: u64) -> Vec<i64> {
        (0..n).map(|_| self.next(bound) as i64 - 3).collect()
    }
}

fn join(values: &[i64]) -> String {
    values
        .iter()
        .map(|v| v.to_string())
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn yes_no_sorted() {
    let s = Submission::compile("yes_no_sorted", MODULES);
    s.samples("yes_no_sorted", |_, _| {});
    let mut rng = Rng(0x1234_5678_9abc_def1);
    for case in 0..60 {
        let n = 1 + rng.next(6) as usize;
        let mut a = rng.array(n, 5);
        if case % 2 == 0 {
            a.sort();
        }
        let input = format!("{n}\n{}\n", join(&a));
        let expected = if a.windows(2).all(|w| w[0] <= w[1]) {
            "Yes"
        } else {
            "No"
        };
        assert_eq!(s.run(&input, LIMIT), format!("{expected}\n"), "{input}");
    }
}

#[test]
fn first_index_or_minus_one() {
    let s = Submission::compile("first_index_or_minus_one", MODULES);
    s.samples("first_index_or_minus_one", |_, _| {});
    let mut rng = Rng(0x0fed_cba9_8765_4321);
    for _ in 0..60 {
        let n = 1 + rng.next(6) as usize;
        let a = rng.array(n, 6);
        let x = rng.next(8) as i64 - 3;
        let input = format!("{n} {x}\n{}\n", join(&a));
        let expected = (0..n).find(|&i| a[i] >= x).map_or(-1, |i| i as i64);
        assert_eq!(s.run(&input, LIMIT), format!("{expected}\n"), "{input}");
    }
}

#[test]
fn queries_or_minus_one() {
    let s = Submission::compile("queries_or_minus_one", MODULES);
    s.samples("queries_or_minus_one", |_, _| {});
    let mut rng = Rng(0x2468_ace0_1357_9bdf);
    for _ in 0..60 {
        let n = 1 + rng.next(6) as usize;
        let q = 1 + rng.next(6) as usize;
        let a = rng.array(n, 6);
        let queries = rng.array(q, 8);
        let input = format!("{n} {q}\n{}\n{}\n", join(&a), join(&queries));
        let expected: Vec<String> = queries
            .iter()
            .map(|x| match a.iter().position(|v| v == x) {
                Some(i) => i.to_string(),
                None => "-1".to_string(),
            })
            .collect();
        assert_eq!(
            s.run(&input, LIMIT),
            format!("{}\n", expected.join(" ")),
            "{input}"
        );
    }
}

/// `println!("{}", x)` を使った参照出力とバイト列まで一致する。
#[test]
fn display_line_types() {
    let s = Submission::compile("display_line_types", MODULES);
    s.samples("display_line_types", |_, _| {});
    for n in [-1_000_000_007i64, -3, -1, 0, 1, 2, 7, i64::MAX / 8] {
        let expected = format!(
            "{n}\n{}\nn={n}\nx\n日本語\n\n({n}, {})\n",
            n as f64 / 4.0,
            -n
        );
        assert_eq!(s.run(&format!("{n}\n"), LIMIT), expected, "n={n}");
    }
}
