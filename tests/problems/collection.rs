use super::{Submission, expand};
use std::fmt::Write;
use std::time::Duration;

const MODULES: &[&str] = &["scanner", "chmin_chmax", "collection"];
const N: usize = 200_000;
const LIMIT: Duration = Duration::from_secs(if cfg!(debug_assertions) { 15 } else { 5 });
const SEED: u64 = 0x67fe_993a_7731_88ad;

struct Rng(u64);

impl Rng {
    fn next(&mut self, bound: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as usize % bound
    }
}

fn check(s: &Submission, input: &str, expected: &str) {
    let actual = s.run(input, Duration::from_secs(2));
    assert!(
        actual.split_whitespace().eq(expected.split_whitespace()),
        "seed={SEED} input={input}\n期待出力 {expected}\n実出力 {actual}"
    );
}

fn large(s: &Submission, repeat: bool, input: &str, expected: &str) {
    println!("repeat={repeat}");
    let actual = s.run(input, LIMIT);
    assert!(
        actual.split_whitespace().eq(expected.split_whitespace()),
        "repeat={repeat}"
    );
}

#[test]
fn collection_updates() {
    let id = "collection_updates";
    let source = expand::submission(id, MODULES);
    let tree = source
        .replace("vec![0_i64; n]", "std::collections::BTreeMap::new()")
        .replace("let (n, q)", "let (_n, q)");
    assert!(tree.contains("BTreeMap::new()"));
    for s in [
        Submission::compile_source(id, &source),
        Submission::compile_source("collection_updates_tree", &tree),
    ] {
        s.samples(id, |_, _| {});
        let mut rng = Rng(SEED);
        for _ in 0..25 {
            let n = rng.next(8) + 1;
            let mut input = format!("{n} 50\n");
            let mut expected = String::new();
            for _ in 0..50 {
                let k = rng.next(n);
                let [x, delta, cap] = std::array::from_fn(|_| rng.next(21) as i64 - 10);
                writeln!(input, "{k} {x} {delta} {cap}").unwrap();
                writeln!(expected, "{}", (x + delta).min(cap)).unwrap();
            }
            check(&s, &input, &expected);
        }
        for repeat in [false, true] {
            let mut input = format!("{N} {N}\n");
            let mut expected = String::new();
            for i in 0..N {
                let k = if repeat { N - 1 } else { i };
                if i % 2 == 0 {
                    writeln!(input, "{k} 1000000000 1000000000 1").unwrap();
                    expected.push_str("1\n");
                } else {
                    writeln!(input, "{k} -1000000000 -1000000000 1").unwrap();
                    expected.push_str("-2000000000\n");
                }
            }
            large(&s, repeat, &input, &expected);
        }
    }
}

#[test]
fn set_membership() {
    let id = "set_membership";
    let s = Submission::compile(id, MODULES);
    s.samples(id, |_, _| {});
    let mut rng = Rng(SEED);
    for _ in 0..25 {
        let n = rng.next(8) + 1;
        let mut input = format!("{n} 50\n");
        let mut expected = String::new();
        let mut seen = vec![0; n];
        for _ in 0..50 {
            let k = rng.next(n);
            let b = rng.next(2);
            writeln!(input, "{k} {b}").unwrap();
            seen[k] = b;
            writeln!(expected, "{}", seen.iter().sum::<usize>()).unwrap();
        }
        check(&s, &input, &expected);
    }
    for repeat in [false, true] {
        let mut input = format!("{N} {N}\n");
        let mut expected = String::new();
        for i in 0..N {
            let k = if repeat { 0 } else { i };
            let b = 1 - i % 2;
            writeln!(input, "{k} {b}").unwrap();
            writeln!(expected, "{}", if repeat { b } else { i / 2 + 1 }).unwrap();
        }
        large(&s, repeat, &input, &expected);
    }
}

#[test]
fn set_counts() {
    let id = "set_counts";
    let s = Submission::compile(id, &["scanner", "count_table"]);
    s.samples(id, |_, _| {});
    let mut rng = Rng(SEED);
    for _ in 0..25 {
        let mut input = String::from("50\n");
        let mut expected = String::new();
        let mut stock = Vec::new();
        for _ in 0..50 {
            let k = rng.next(8) * 100_000_000;
            let v = rng.next(5);
            writeln!(input, "{k} {v}").unwrap();
            stock.retain(|&(key, _)| key != k);
            if v != 0 {
                stock.push((k, v));
            }
            let total: usize = stock.iter().map(|&(_, count)| count).sum();
            writeln!(expected, "{total} {}", stock.len()).unwrap();
        }
        check(&s, &input, &expected);
    }
    for repeat in [false, true] {
        let mut input = format!("{N}\n");
        let mut expected = String::new();
        for i in 0..N {
            let k = if repeat { 1_000_000_000 } else { i };
            let b = i % 2;
            writeln!(input, "{k} {}", b * 10000).unwrap();
            let distinct = if repeat { b } else { i.div_ceil(2) };
            writeln!(expected, "{} {distinct}", distinct * 10000).unwrap();
        }
        large(&s, repeat, &input, &expected);
    }
}

#[test]
fn expanded_swap() {
    let mut source = expand::library(MODULES);
    source.push_str(
        r#"
use std::mem::swap;

fn main() {
    let mut a = vec![1, 2];
    collection::swap(&mut a, 0, 1);
    let (mut x, mut y) = (1, 2);
    swap(&mut x, &mut y);
    assert_eq!(a, [x, y]);
}
"#,
    );
    assert!(!source.contains("pub use collection::*"));
    Submission::compile_source("collection_swap", &source).run("", Duration::from_secs(2));
}
