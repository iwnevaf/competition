use super::Submission;
use crate::distances::Rng;
use std::fmt::Write;
use std::time::Duration;

fn limit(release: u64) -> Duration {
    Duration::from_secs(if cfg!(debug_assertions) {
        release * 2
    } else {
        release
    })
}

fn factors(mut n: u64) -> Vec<u64> {
    let mut factors = Vec::new();
    let mut p = 2;
    while p <= n / p {
        while n.is_multiple_of(p) {
            factors.push(p);
            n /= p;
        }
        p += 1;
    }
    if n > 1 {
        factors.push(n);
    }
    factors
}

fn line(values: &[u64]) -> String {
    values
        .iter()
        .map(u64::to_string)
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn prime_factorize() {
    let submission = Submission::compile("prime_factorize", &["prime_sieve"]);
    submission.samples("prime_factorize", |_, _| {});

    let mut rng = Rng(47);
    for _ in 0..50 {
        let values: Vec<u64> = (0..20).map(|_| 1 + rng.next(10_000_000) as u64).collect();
        let input = format!("{}\n{}\n", values.len(), line(&values));
        let expected: String = values
            .iter()
            .map(|&x| {
                let f = factors(x);
                format!("{} {}\n", f.len(), line(&f))
            })
            .collect();
        let actual = submission.run(&input, limit(2));
        assert!(
            actual.split_whitespace().eq(expected.split_whitespace()),
            "{input}"
        );
    }

    let mut input = String::from("200000\n");
    for i in 0..200_000 {
        write!(input, "{} ", 10_000_000 - i).unwrap();
    }
    assert_eq!(submission.run(&input, limit(5)).lines().count(), 200_000);
}

#[test]
fn prime_divisors() {
    let submission = Submission::compile("prime_divisors", &["trial_division"]);
    submission.samples("prime_divisors", |_, _| {});

    for n in 1..=200_u64 {
        let expected: Vec<u64> = (1..=n).filter(|d| n.is_multiple_of(*d)).collect();
        let expected = format!("{} {}", expected.len(), line(&expected));
        let actual = submission.run(&format!("{n}\n"), limit(2));
        assert!(
            actual.split_whitespace().eq(expected.split_whitespace()),
            "n = {n}"
        );
    }

    let output = submission.run("963761198400\n", limit(5));
    assert!(output.starts_with("6720\n"));
}
