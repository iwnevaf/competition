use super::Submission;
use std::fmt::Write;
use std::time::Duration;

const MOD: u64 = 998_244_353;
const N: usize = 500_000;
const LIMIT: Duration = Duration::from_secs(if cfg!(debug_assertions) { 15 } else { 5 });
const SEED: u64 = 0x9955_50ae_1589_1723;

struct Rng(u64);

impl Rng {
    fn next(&mut self, bound: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % bound
    }

    fn range(&mut self, n: usize) -> (usize, usize) {
        let a = self.next(n as u64 + 1) as usize;
        let b = self.next(n as u64 + 1) as usize;
        (a.min(b), a.max(b))
    }
}

fn check_small(s: &Submission, input: &str, expected: &str) {
    let actual = s.run(input, Duration::from_secs(2));
    assert!(
        actual.split_whitespace().eq(expected.split_whitespace()),
        "seed={SEED} input={input}\n期待出力 {expected}\n実出力 {actual}"
    );
}

fn check_large(s: &Submission, input: &str, expected: &str) {
    let actual = s.run(input, LIMIT);
    let mut answers = actual.split_whitespace();
    for (i, value) in expected.split_whitespace().enumerate() {
        assert_eq!(answers.next(), Some(value), "query {i}");
    }
    assert_eq!(answers.next(), None);
}

#[test]
fn prefix_sums_composite() {
    let id = "prefix_sums_composite";
    let s = Submission::compile(id, &["scanner", "prefix_sums"]);
    s.samples(id, |_, _| {});
    let mut rng = Rng(SEED);
    for n in (0..=20).cycle().take(42) {
        let mut input = format!("{n} 50\n");
        let mut expected = String::new();
        let functions: Vec<_> = (0..n)
            .map(|_| {
                let a = rng.next(MOD - 1) + 1;
                let b = rng.next(MOD);
                writeln!(input, "{a} {b}").unwrap();
                (a, b)
            })
            .collect();
        for _ in 0..50 {
            let (l, r) = rng.range(n);
            let x = rng.next(MOD);
            writeln!(input, "{l} {r} {x}").unwrap();
            let y = functions[l..r]
                .iter()
                .fold(x, |v, &(a, b)| (a * v + b) % MOD);
            writeln!(expected, "{y}").unwrap();
        }
        check_small(&s, &input, &expected);
    }

    let mut input = format!("{N} {N}\n");
    let mut expected = String::new();
    let mut powers = vec![1_u64];
    for i in 0..N {
        writeln!(input, "2 {}", (MOD + 1 - i as u64) % MOD).unwrap();
        powers.push(powers[i] * 2 % MOD);
    }
    for l in 0..N {
        let x = l + 1;
        writeln!(input, "{l} {N} {x}").unwrap();
        writeln!(expected, "{}", (N as u64 + powers[N - l]) % MOD).unwrap();
    }
    check_large(&s, &input, &expected);
}

#[test]
fn prefix_sums_count() {
    let id = "prefix_sums_count";
    let s = Submission::compile(id, &["scanner", "prefix_sums"]);
    s.samples(id, |_, _| {});
    let mut rng = Rng(SEED);
    for n in 1..=42 {
        let text: String = (0..n)
            .map(|_| char::from(b'a' + rng.next(4) as u8))
            .collect();
        let mut input = format!("{n} 50\n{text}\n");
        let mut expected = String::new();
        for _ in 0..50 {
            let (l, r) = rng.range(n);
            writeln!(input, "{l} {r}").unwrap();
            writeln!(expected, "{}", text[l..r].matches('a').count()).unwrap();
        }
        check_small(&s, &input, &expected);
    }

    let mut input = format!("{N} {N}\n");
    input.extend("abc".chars().cycle().take(N));
    input.push('\n');
    let mut expected = String::new();
    for l in 0..N {
        writeln!(input, "{l} {N}").unwrap();
        writeln!(expected, "{}", N.div_ceil(3) - l.div_ceil(3)).unwrap();
    }
    check_large(&s, &input, &expected);
}
