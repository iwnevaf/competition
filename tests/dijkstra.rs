#[path = "support/weighted_distances.rs"]
mod reference;
use competition::{Graph, dijkstra, dijkstra_distance, dijkstra_distances, dijkstra_to};
use reference::{Rng, bellman_ford};
use std::panic::catch_unwind;
use std::time::{Duration, Instant};

fn check(n: usize, edges: &[(usize, usize, u8)], directed: bool, sources: &[usize]) {
    let g = if directed {
        Graph::directed(n, edges.iter().copied())
    } else {
        Graph::undirected(n, edges.iter().copied())
    };
    let starts = || sources.iter().copied();
    let expected: Vec<_> = bellman_ford(n, edges, directed, sources)
        .into_iter()
        .map(|d| d.and_then(|x| u8::try_from(x).ok()))
        .collect();
    let r = g.dijkstra(starts());
    assert_eq!(r.dist, expected);
    assert_eq!(dijkstra(&g, starts()).dist, expected);
    assert_eq!(g.dijkstra_distances(starts()), expected);
    assert_eq!(dijkstra_distances(&g, starts()), expected);
    assert_eq!(r.parent.len(), n);
    assert_eq!(r.parent_edge.len(), n);
    let mut seen = vec![false; n];
    let mut last = 0;
    for &v in &r.order {
        let d = r.dist[v].unwrap();
        assert!(!seen[v] && last <= d);
        last = d;
        if !sources.contains(&v) {
            let u = r.parent[v].unwrap();
            assert!(seen[u]);
            let e = g
                .edges(u)
                .iter()
                .find(|e| Some(e.id) == r.parent_edge[v])
                .unwrap();
            assert_eq!(e.to, v);
            assert_eq!(r.dist[u].unwrap().checked_add(e.weight), Some(d));
        }
        seen[v] = true;
    }
    for (v, &d) in expected.iter().enumerate() {
        assert_eq!(seen[v], d.is_some());
        if d.is_none() || sources.contains(&v) {
            assert_eq!((r.parent[v], r.parent_edge[v]), (None, None));
        }
        assert_eq!(g.dijkstra_distance(starts(), v), d);
        assert_eq!(dijkstra_distance(&g, starts(), v), d);
        assert_eq!(dijkstra_to(&g, starts(), v).map(|a| a.dist), d);
        let goal = g.dijkstra_to(starts(), v);
        assert_eq!(goal.as_ref().map(|a| a.dist), d);
        for path in [r.path_to(v), goal.map(|a| a.path())] {
            assert_eq!(path.is_some(), d.is_some());
            let Some(path) = path else { continue };
            assert!(sources.contains(&path[0]));
            assert_eq!(path.last(), Some(&v));
            if sources.contains(&v) {
                assert_eq!(path, [v]);
            }
            let mut visited = vec![false; n];
            for &u in &path {
                assert!(!std::mem::replace(&mut visited[u], true));
            }
            let sum: usize = path
                .windows(2)
                .map(|p| {
                    g.edges(p[0])
                        .iter()
                        .filter(|e| e.to == p[1])
                        .map(|e| usize::from(e.weight))
                        .min()
                        .unwrap()
                })
                .sum();
            assert_eq!(sum, usize::from(d.unwrap()));
        }
    }
}

#[test]
fn fixed() {
    check(0, &[], true, &[]);
    let edges = [
        (0, 0, 0),
        (0, 1, 255),
        (1, 2, 0),
        (2, 1, 0),
        (2, 3, 1),
        (2, 4, 2),
        (0, 4, 54),
        (0, 4, 5),
        (0, 5, 2),
        (5, 4, 3),
        (0, 6, 200),
        (6, 7, 60),
        (0, 7, 250),
    ];
    for sources in [&[][..], &[0, 0], &[1, 2, 4], &[0, 1, 2, 3, 4, 5, 6, 7, 8]] {
        check(9, &edges, true, sources);
        check(9, &edges, false, sources);
    }
    let g = Graph::directed(4, [(0, 1, u128::MAX), (1, 2, 0), (1, 3, 1)]);
    assert_eq!(
        g.dijkstra_distances([0]),
        [Some(0), Some(u128::MAX), Some(u128::MAX), None]
    );
}

#[test]
fn invalid_input_and_early_exit() {
    let g = Graph::directed(3, [(0, 1, 1i32), (1, 2, -1)]);
    assert_eq!(g.dijkstra_distance([0], 1), Some(1));
    assert_eq!(g.dijkstra_to([0], 1).unwrap().path(), [0, 1]);
    assert_eq!(g.dijkstra_distances([2]), [None, None, Some(0)]);
    assert!(catch_unwind(|| g.dijkstra([0])).is_err());
    assert!(catch_unwind(|| g.dijkstra_distances([0])).is_err());
    assert!(catch_unwind(|| g.dijkstra_to([0], 2)).is_err());
    assert!(catch_unwind(|| g.dijkstra_distance([0], 2)).is_err());
    assert!(catch_unwind(|| g.dijkstra_distance([0, 3], 0)).is_err());
    assert!(catch_unwind(|| g.dijkstra_to([], 3)).is_err());
    assert!(catch_unwind(|| g.dijkstra([]).path_to(3)).is_err());
}

#[test]
fn random() {
    for seed in 1..=1000 {
        let mut rng = Rng(seed);
        let n = rng.next(10) + 1;
        let edges: Vec<_> = (0..rng.next(50))
            .map(|_| (rng.next(n), rng.next(n), rng.next(256) as u8))
            .collect();
        let s: Vec<_> = (0..rng.next(2 * n)).map(|_| rng.next(n)).collect();
        for directed in [false, true] {
            if let Err(err) = catch_unwind(|| check(n, &edges, directed, &s)) {
                eprintln!(
                    "seed={seed}, n={n}, directed={directed}, edges={edges:?}, sources={s:?}"
                );
                std::panic::resume_unwind(err);
            }
        }
    }
}

#[test]
fn limits() {
    let n = 200_000;
    let m = 500_000;
    let g = Graph::directed(
        n,
        (1..n - 1)
            .map(|v| (v - 1, v, 1u64))
            .chain((0..m - n + 2).map(|i| (0, 1 + i % (n - 2), 1_000_000_000u64))),
    );
    let limit = Duration::from_secs(if cfg!(debug_assertions) { 10 } else { 2 });
    let expected: Vec<_> = (0..n).map(|i| (i < n - 1).then_some(i as u64)).collect();
    for t in [n - 2, n - 1] {
        let start = Instant::now();
        let r = g.dijkstra_to([0], t);
        assert!(start.elapsed() < limit);
        assert_eq!(r.as_ref().map(|a| a.dist), expected[t]);
        if let Some(a) = r {
            assert!(a.path().into_iter().eq(0..n - 1));
        }
        let start = Instant::now();
        assert_eq!(g.dijkstra_distance([0], t), expected[t]);
        assert!(start.elapsed() < limit);
    }
    let start = Instant::now();
    assert_eq!(g.dijkstra([0]).dist, expected);
    assert!(start.elapsed() < limit);
    let start = Instant::now();
    assert_eq!(g.dijkstra_distances([0]), expected);
    assert!(start.elapsed() < limit);
}
