use super::Submission;
#[path = "../support/weighted_distances.rs"]
mod reference;
use reference::{Rng, bellman_ford};
use std::fmt::Write;
use std::time::Duration;

const MODULES: &[&str] = &[
    "scanner",
    "index_or_minus_one",
    "monoid",
    "binary_power",
    "prime_field",
    "algebra",
    "graph",
    "dijkstra",
];

#[test]
fn dijkstra_distances() {
    verify("dijkstra_distances", false);
}

#[test]
fn dijkstra_distance() {
    verify("dijkstra_distance", true);
}

fn verify(id: &str, goal: bool) {
    let program = Submission::compile(id, MODULES);
    program.samples(id, |_, _| {});
    let limit = Duration::from_secs(if cfg!(debug_assertions) { 10 } else { 2 });
    let mut rng = Rng(42);
    for _ in 0..50 {
        let n = 1 + rng.next(15);
        let m = rng.next(60);
        let t = rng.next(n);
        let k = if goal { 1 } else { rng.next(n + 1) };
        let sources: Vec<_> = (0..k).map(|_| rng.next(n)).collect();
        let mut input = if goal {
            format!("{n} {m} {} {t}\n", sources[0])
        } else {
            format!("{n} {m} {k}\n")
        };
        if !goal {
            for s in &sources {
                writeln!(input, "{s}").unwrap();
            }
        }
        let edges: Vec<_> = (0..m)
            .map(|_| {
                let (u, v, w) = (rng.next(n), rng.next(n), rng.next(256) as u8);
                writeln!(input, "{u} {v} {w}").unwrap();
                (u, v, w)
            })
            .collect();
        let dist = bellman_ford(n, &edges, goal, &sources);
        let mut expected = String::new();
        for (v, d) in dist.iter().enumerate() {
            if !goal || v == t {
                writeln!(expected, "{}", d.map_or(-1, |x| x as i128)).unwrap();
            }
        }
        assert_eq!(program.run(&input, limit), expected, "{input}");
    }
    let n = 200_000;
    let m = 500_000;
    let mut input = if goal {
        format!("{n} {m} 0 {}\n", n - 1)
    } else {
        format!("{n} {m} 2\n0 {}\n", n - 1)
    };
    for v in 1..n {
        writeln!(input, "{} {v} 1000000000", v - 1).unwrap();
    }
    for _ in n - 1..m {
        input.push_str("0 1 1000000000\n");
    }
    let expected = if goal {
        format!("{}\n", (n - 1) as u64 * 1_000_000_000)
    } else {
        let mut output = String::new();
        for i in 0..n {
            writeln!(output, "{}", i.min(n - i - 1) as u64 * 1_000_000_000).unwrap();
        }
        output
    };
    assert_eq!(program.run(&input, limit), expected);

    if !goal {
        let mut rng = Rng(42);
        let mut input = format!("{n} {m} 1\n0\n");
        let edges: Vec<_> = (0..m)
            .map(|_| {
                let (u, v, w) = (rng.next(n), rng.next(n), rng.next(1_000_000_001) as u32);
                writeln!(input, "{u} {v} {w}").unwrap();
                (u, v, w)
            })
            .collect();
        let dist = bellman_ford(n, &edges, false, &[0]);
        assert!(dist.iter().flatten().count() > n / 2);
        let mut expected = String::new();
        for d in dist {
            writeln!(expected, "{}", d.map_or(-1, |x| x as i128)).unwrap();
        }
        assert_eq!(program.run(&input, limit), expected);
    }
}
