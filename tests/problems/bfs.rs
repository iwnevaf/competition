use super::Submission;
use crate::distances::{Edge, Rng, arcs, bellman_ford, dijkstra, floyd_warshall};
use std::collections::HashSet;
use std::fmt::Write;
use std::panic::{catch_unwind, resume_unwind};
use std::time::{Duration, Instant};

const MODULES: &[&str] = &[
    "monoid",
    "binary_power",
    "prime_field",
    "algebra",
    "graph",
    "breadth_first_search",
];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Problem {
    Distance,
    MultiSource,
    ShortestPath,
    ZeroOne,
    Target,
    ZeroOneTarget,
}

impl Problem {
    fn directed_target(self) -> bool {
        matches!(self, Self::Target | Self::ZeroOneTarget)
    }

    fn weighted(self) -> bool {
        matches!(self, Self::ZeroOne | Self::ZeroOneTarget)
    }
}

#[test]
fn bfs_target() {
    verify("bfs_target", Problem::Target);
}

#[test]
fn zero_one_bfs_target() {
    verify("zero_one_bfs_target", Problem::ZeroOneTarget);
}

#[test]
fn bfs_distance() {
    verify("bfs_distance", Problem::Distance);
}

#[test]
fn bfs_multi_source() {
    verify("bfs_multi_source", Problem::MultiSource);
}

#[test]
fn bfs_shortest_path() {
    verify("bfs_shortest_path", Problem::ShortestPath);
}

#[test]
fn zero_one_bfs_distance() {
    verify("zero_one_bfs_distance", Problem::ZeroOne);
}

fn check_path(edges: &[Edge], s: usize, t: usize, distance: Option<usize>, output: &str) {
    let Some(d) = distance else {
        assert!(output.split_whitespace().eq(["-1"]));
        return;
    };
    let mut tokens = output
        .split_whitespace()
        .map(|x| x.parse::<usize>().unwrap());
    assert_eq!(tokens.next(), Some(d));
    let path: Vec<_> = tokens.collect();
    assert_eq!(path.len(), d + 1);
    assert_eq!(path[0], s);
    assert_eq!(path[d], t);
    let pairs: HashSet<_> = arcs(edges, false).map(|(u, v, _)| (u, v)).collect();
    assert!(path.windows(2).all(|p| pairs.contains(&(p[0], p[1]))));
}

fn check_path_sample(input: &str, output: &str) {
    let mut tokens = input
        .split_whitespace()
        .map(|x| x.parse::<usize>().unwrap());
    let mut next = || tokens.next().unwrap();
    let (n, m, s, t) = (next(), next(), next(), next());
    let edges: Vec<_> = (0..m).map(|_| (next(), next(), 1)).collect();
    check_path(
        &edges,
        s,
        t,
        floyd_warshall(n, &edges, false, &[s])[t],
        output,
    );
}

struct Case {
    n: usize,
    edges: Vec<Edge>,
    directed: bool,
    sources: Vec<usize>,
    target: usize,
}

impl Case {
    fn input(&self, problem: Problem) -> String {
        let mut input = format!("{} {} ", self.n, self.edges.len());
        match problem {
            Problem::MultiSource => {
                writeln!(input, "{}", self.sources.len()).unwrap();
                for s in &self.sources {
                    write!(input, "{s} ").unwrap();
                }
                input.push('\n');
            }
            Problem::ShortestPath | Problem::Target | Problem::ZeroOneTarget => {
                writeln!(input, "{} {}", self.sources[0], self.target).unwrap()
            }
            _ => writeln!(input, "{} {}", self.directed as u8, self.sources[0]).unwrap(),
        }
        for &(u, v, w) in &self.edges {
            if problem.weighted() || problem.directed_target() {
                writeln!(input, "{u} {v} {w}").unwrap();
            } else {
                writeln!(input, "{u} {v}").unwrap();
            }
        }
        input
    }

    fn check(&self, submission: &Submission, problem: Problem) {
        let input = self.input(problem);
        let large = self.n > 8;
        let result = catch_unwind(|| {
            let seconds = if cfg!(debug_assertions) { 20 } else { 2 };
            let start = Instant::now();
            let output = submission.run(&input, Duration::from_secs(seconds));
            if large {
                eprintln!(
                    "{problem:?} n={}, m={}: {:?}",
                    self.n,
                    self.edges.len(),
                    start.elapsed()
                );
            }
            let reference = if large {
                dijkstra
            } else if problem.weighted() {
                bellman_ford
            } else {
                floyd_warshall
            };
            let dist = reference(self.n, &self.edges, self.directed, &self.sources);
            if problem == Problem::ShortestPath {
                check_path(
                    &self.edges,
                    self.sources[0],
                    self.target,
                    dist[self.target],
                    &output,
                );
            } else if problem.directed_target() {
                assert_eq!(
                    output.trim(),
                    dist[self.target].map_or(-1, |d| d as i64).to_string()
                );
            } else {
                let mut actual = output.split_whitespace().map(|s| s.parse::<i64>().unwrap());
                for (i, d) in dist.into_iter().enumerate() {
                    assert_eq!(actual.next(), Some(d.map_or(-1, |d| d as i64)), "頂点 {i}");
                }
                assert_eq!(actual.next(), None);
            }
        });
        if let Err(err) = result {
            if !large {
                eprintln!("{input}");
            }
            resume_unwind(err);
        }
    }
}

/// Linux x86_64、Intel Core Ultra 7 155H、rustc 1.99.1、提出形は rustc -O。
/// N = M = 50 万の乱択と 50 万頂点のパスを入出力込みで各 2 秒（dev では 20 秒）。
fn verify(id: &str, problem: Problem) {
    let submission = Submission::compile(id, MODULES);
    submission.samples(id, |input, output| {
        if problem == Problem::ShortestPath {
            check_path_sample(input, output);
        }
    });

    let mut rng = Rng(0x704f_9472_a385_f332);
    for n in 1..=8 {
        for m in 0..=20 {
            let directed = problem.directed_target()
                || (matches!(problem, Problem::Distance | Problem::ZeroOne) && rng.next(2) == 1);
            let k = if problem == Problem::MultiSource {
                rng.next(4)
            } else {
                1
            };
            Case {
                n,
                edges: rng.edges(n, m),
                directed,
                sources: (0..k).map(|_| rng.next(n)).collect(),
                target: rng.next(n),
            }
            .check(&submission, problem);
        }
    }
    const N: usize = 500_000;
    let mut edges = rng.edges(N, N);
    if !problem.weighted() {
        for edge in &mut edges {
            edge.2 = 1;
        }
    }
    let sources = if problem == Problem::MultiSource {
        (0..N).map(|_| rng.next(N)).collect()
    } else {
        vec![edges[0].0]
    };
    Case {
        n: N,
        edges,
        directed: problem.directed_target(),
        sources,
        target: N - 1,
    }
    .check(&submission, problem);

    let weights: &[Option<u8>] = if problem.weighted() {
        &[Some(0), Some(1), None]
    } else {
        &[Some(1)]
    };
    for &weight in weights {
        let edges = (1..N)
            .map(|v| (v - 1, v, weight.unwrap_or_else(|| rng.next(2) as u8)))
            .collect();
        Case {
            n: N,
            edges,
            directed: problem.directed_target() || problem.weighted(),
            sources: vec![0],
            target: N - 1,
        }
        .check(&submission, problem);
    }
}
