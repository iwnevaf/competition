use super::Submission;
use crate::distances::Rng;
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

fn check_factorize(values: &[u64], output: &str) {
    // 制約上限 10^7 までの素数判定表。
    let mut is_prime = vec![true; 10_000_001];
    is_prime[..2].fill(false);
    for p in 2..=3162 {
        for multiple in (p * p..is_prime.len()).step_by(p) {
            is_prime[multiple] = false;
        }
    }
    assert_eq!(output.lines().count(), values.len());
    for (&x, line) in values.iter().zip(output.lines()) {
        let mut tokens = line.split_whitespace().map(|t| t.parse::<u64>().unwrap());
        let count = tokens.next().unwrap() as usize;
        let primes: Vec<u64> = tokens.collect();
        assert_eq!(primes.len(), count, "{x}: {line}");
        assert!(primes.is_sorted(), "{x}: {line}");
        assert!(primes.iter().all(|&p| is_prime[p as usize]), "{x}: {line}");
        assert_eq!(primes.iter().product::<u64>(), x, "{line}");
    }
}

fn check_divisors(n: u64, output: &str) {
    let mut tokens = output.split_whitespace().map(|t| t.parse::<u64>().unwrap());
    let count = tokens.next().unwrap() as usize;
    let divisors: Vec<u64> = tokens.collect();
    let expected: usize = {
        let mut f = factors(n);
        let mut count = 1;
        while let Some(&p) = f.first() {
            let e = f.iter().filter(|&&q| q == p).count();
            count *= e + 1;
            f.drain(..e);
        }
        count
    };
    assert_eq!((count, divisors.len()), (expected, expected), "{n}");
    assert!(divisors.windows(2).all(|w| w[0] < w[1]), "{n}");
    assert!(divisors.iter().all(|&d| n.is_multiple_of(d)), "{n}");
}

#[test]
fn prime_factorize() {
    let submission = Submission::compile("prime_factorize", &["scanner", "prime_sieve"]);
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

    // 小さい値の全探索
    let all: Vec<u64> = (1..=200_000).collect();
    check_factorize(
        &all,
        &submission.run(&format!("{}\n{}\n", all.len(), line(&all)), limit(5)),
    );

    // 制約上限。連続する大きい値、同じ値だけ (出力最大・素数)、全域の乱数
    let mut random = Rng(1047);
    for values in [
        (0..200_000).map(|i| 10_000_000 - i).collect::<Vec<u64>>(),
        vec![8_388_608; 200_000],
        vec![9_999_991; 200_000],
        vec![1; 200_000],
        (0..200_000)
            .map(|_| 1 + random.next(10_000_000) as u64)
            .collect(),
    ] {
        let input = format!("{}\n{}\n", values.len(), line(&values));
        check_factorize(&values, &submission.run(&input, limit(5)));
    }
}

#[test]
fn prime_divisors() {
    let submission = Submission::compile("prime_divisors", &["scanner", "trial_division"]);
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

    let mut rng = Rng(113);
    for _ in 0..100 {
        let n = 1 + rng.next(1_000_000) as u64;
        let expected: Vec<u64> = (1..=n).filter(|d| n.is_multiple_of(*d)).collect();
        let expected = format!("{} {}", expected.len(), line(&expected));
        let actual = submission.run(&format!("{n}\n"), limit(2));
        assert!(
            actual.split_whitespace().eq(expected.split_whitespace()),
            "n = {n}"
        );
    }
    for _ in 0..50 {
        let n = 1 + rng.next(1_000_000_000_000) as u64;
        check_divisors(n, &submission.run(&format!("{n}\n"), limit(5)));
    }
    for n in [
        963_761_198_400,
        1_000_000_000_000,
        999_999_999_999,
        999_999_999_989,
        735_134_400,
        6_469_693_230,
        200_560_490_130,
    ] {
        check_divisors(n, &submission.run(&format!("{n}\n"), limit(5)));
    }
}
