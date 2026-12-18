#[path = "support/distances.rs"]
mod distances;

use competition::{
    Bfs, Graph, bfs, bfs_distance, bfs_distances, bfs_to, zero_one_bfs, zero_one_bfs_distance,
    zero_one_bfs_distances, zero_one_bfs_to,
};
use distances::{Edge, Rng, bellman_ford, dijkstra, floyd_warshall};
use std::collections::VecDeque;
use std::panic::{catch_unwind, resume_unwind};
use std::time::{Duration, Instant};

fn reference_bfs(n: usize, edges: &[Edge], directed: bool, sources: &[usize]) -> Bfs {
    let mut adj = vec![vec![]; n];
    for (id, &(u, v, _)) in edges.iter().enumerate() {
        adj[u].push((v, id));
        if !directed {
            adj[v].push((u, id));
        }
    }
    let mut dist = vec![None; n];
    let mut parent = vec![None; n];
    let mut parent_edge = vec![None; n];
    let mut order = Vec::new();
    let mut queue = VecDeque::new();
    for &s in sources {
        if dist[s].is_none() {
            dist[s] = Some(0);
            queue.push_back(s);
        }
    }
    while let Some(u) = queue.pop_front() {
        order.push(u);
        for &(v, id) in &adj[u] {
            if dist[v].is_none() {
                dist[v] = Some(dist[u].unwrap() + 1);
                parent[v] = Some(u);
                parent_edge[v] = Some(id);
                queue.push_back(v);
            }
        }
    }
    Bfs {
        dist,
        parent,
        parent_edge,
        order,
    }
}

fn check_tree(tree: &Bfs, edges: &[Edge], directed: bool, sources: &[usize], weighted: bool) {
    let n = tree.dist.len();
    assert_eq!(tree.parent.len(), n);
    assert_eq!(tree.parent_edge.len(), n);
    assert!(tree.order.iter().map(|&v| tree.dist[v]).is_sorted());
    let mut reached = tree.order.clone();
    reached.sort_unstable();
    assert_eq!(
        reached,
        (0..n)
            .filter(|&v| tree.dist[v].is_some())
            .collect::<Vec<_>>()
    );

    for v in 0..n {
        if sources.contains(&v) || tree.dist[v].is_none() {
            assert_eq!((tree.parent[v], tree.parent_edge[v]), (None, None));
        }
        let Some(distance) = tree.dist[v] else {
            assert_eq!(tree.path_to(v), None);
            continue;
        };
        let mut path = vec![v];
        let mut cost = 0;
        let mut child = v;
        while let Some(p) = tree.parent[child] {
            assert!(path.len() < n, "親に閉路がある");
            let (a, b, w) = edges[tree.parent_edge[child].unwrap()];
            assert!((a, b) == (p, child) || (!directed && (b, a) == (p, child)));
            let step = if weighted { w as usize } else { 1 };
            assert_eq!(tree.dist[p].unwrap() + step, tree.dist[child].unwrap());
            cost += step;
            child = p;
            path.push(p);
        }
        assert!(sources.contains(&child));
        assert_eq!(cost, distance);
        path.reverse();
        assert_eq!(tree.path_to(v), Some(path));
    }
}

fn check(n: usize, edges: &[Edge], directed: bool, sources: &[usize]) -> (Bfs, Bfs) {
    let g = if directed {
        Graph::directed(n, edges)
    } else {
        Graph::undirected(n, edges)
    };
    let plain = bfs(&g, sources.iter().copied());
    assert_eq!(plain, g.bfs(sources.iter().copied()));
    assert_eq!(plain, reference_bfs(n, edges, directed, sources));
    assert_eq!(plain.dist, floyd_warshall(n, edges, directed, sources));
    check_tree(&plain, edges, directed, sources, false);

    let weighted = zero_one_bfs(&g, sources.iter().copied());
    assert_eq!(weighted, g.zero_one_bfs(sources.iter().copied()));
    assert_eq!(weighted.dist, bellman_ford(n, edges, directed, sources));
    check_tree(&weighted, edges, directed, sources, true);
    let starts = || sources.iter().copied();
    assert_eq!(g.bfs_distances(starts()), plain.dist);
    assert_eq!(bfs_distances(&g, starts()), plain.dist);
    assert_eq!(g.zero_one_bfs_distances(starts()), weighted.dist);
    assert_eq!(zero_one_bfs_distances(&g, starts()), weighted.dist);
    for t in 0..n {
        assert_eq!(g.bfs_distance(starts(), t), plain.dist[t]);
        assert_eq!(bfs_distance(&g, starts(), t), plain.dist[t]);
        for result in [g.bfs_to(starts(), t), bfs_to(&g, starts(), t)] {
            assert_eq!(result.as_ref().map(|r| r.dist), plain.dist[t]);
            assert_eq!(result.map(|r| r.path()), plain.path_to(t));
        }
        assert_eq!(g.zero_one_bfs_distance(starts(), t), weighted.dist[t]);
        assert_eq!(zero_one_bfs_distance(&g, starts(), t), weighted.dist[t]);
        for result in [
            g.zero_one_bfs_to(starts(), t),
            zero_one_bfs_to(&g, starts(), t),
        ] {
            assert_eq!(result.as_ref().map(|r| r.dist), weighted.dist[t]);
            if let Some(r) = result {
                let path = r.path();
                assert!(sources.contains(&path[0]));
                assert_eq!(path.last(), Some(&t));
                if sources.contains(&t) {
                    assert_eq!(path, [t]);
                }
                let mut seen = vec![false; n];
                for &v in &path {
                    assert!(!seen[v]);
                    seen[v] = true;
                }
                let cost = path
                    .windows(2)
                    .map(|p| {
                        g.edges(p[0])
                            .iter()
                            .filter(|e| e.to == p[1])
                            .map(|e| e.weight as usize)
                            .min()
                            .unwrap()
                    })
                    .sum::<usize>();
                assert_eq!(cost, r.dist);
            }
        }
    }
    (plain, weighted)
}

#[test]
fn random_graphs_match_reference_algorithms() {
    let mut rng = Rng(0x54a8_0c25_f857_78b3);
    check(0, &[], false, &[]);
    for n in 1..=8 {
        for m in 0..=20 {
            for k in 0..=3 {
                for _ in 0..8 {
                    let edges = rng.edges(n, m);
                    let sources: Vec<_> = (0..k).map(|_| rng.next(n)).collect();
                    for directed in [false, true] {
                        if let Err(err) = catch_unwind(|| check(n, &edges, directed, &sources)) {
                            eprintln!(
                                "n={n}, edges={edges:?}, directed={directed}, sources={sources:?}"
                            );
                            resume_unwind(err);
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn empty_isolated_and_unreachable() {
    check(0, &[], true, &[]);
    let (tree, _) = check(3, &[], false, &[1]);
    assert_eq!(tree.order, [1]);
    assert_eq!(tree.path_to(1), Some(vec![1]));
    let (tree, _) = check(2, &[(0, 1, 1)], true, &[1]);
    assert_eq!(tree.dist, [None, Some(0)]);
    check(3, &[(0, 1, 1)], true, &[]);
}

#[test]
fn edge_order_breaks_ties() {
    for (a, b) in [(1, 2), (2, 1)] {
        let (tree, _) = check(
            4,
            &[(0, a, 1), (0, b, 1), (1, 3, 1), (2, 3, 1)],
            false,
            &[0],
        );
        assert_eq!(tree.path_to(3), Some(vec![0, a, 3]));
    }
    for w in [0, 1] {
        let (tree, weighted) = check(
            2,
            &[(0, 0, 0), (0, 0, 1), (0, 1, w), (0, 1, 1 - w)],
            true,
            &[0],
        );
        assert_eq!(tree.parent_edge[1], Some(2));
        assert_eq!(weighted.parent_edge[1], Some(2 + w as usize));
    }
}

#[test]
fn complete_graph_and_path() {
    let edges: Vec<_> = (0..5)
        .flat_map(|u| (u + 1..5).map(move |v| (u, v, 1)))
        .collect();
    let (tree, weighted) = check(5, &edges, false, &[2]);
    assert_eq!(tree.order, [2, 0, 1, 3, 4]);
    assert_eq!(tree.parent, [Some(2), Some(2), None, Some(2), Some(2)]);
    assert_eq!(weighted.dist, tree.dist);
    let path: Vec<_> = (0..6).map(|u| (u, u + 1, 0)).collect();
    let (tree, weighted) = check(7, &path, false, &[3]);
    assert_eq!(tree.order, [3, 2, 4, 1, 5, 0, 6]);
    assert_eq!(weighted.dist, [Some(0); 7]);
    let (tree, _) = check(7, &path, false, &[0]);
    assert_eq!(tree.path_to(6), Some((0..7).collect()));
}

#[test]
fn multiple_sources_and_iterators() {
    let edges = [(0, 1, 1), (1, 2, 1), (2, 3, 1), (3, 4, 1), (4, 5, 0)];
    for (a, b) in [(0, 4), (4, 0)] {
        let (tree, _) = check(6, &edges, false, &[a, a, b, 5, b]);
        assert_eq!(&tree.order[..3], &[a, b, 5]);
        assert_eq!(tree.path_to(2).unwrap()[0], a);
        assert_eq!(tree.path_to(3), Some(vec![4, 3]));
    }
    let g = Graph::undirected(6, edges);
    let all = g.bfs(0..6);
    assert_eq!(all.order, (0..6).collect::<Vec<_>>());
    assert_eq!(all.dist, [Some(0); 6]);
    assert_eq!(all.parent, [None; 6]);
    let s = vec![2];
    assert_eq!(g.bfs([2]), g.bfs(Some(2)));
    assert_eq!(g.bfs(s.clone()), g.bfs(2..3));
    assert_eq!(g.bfs(s.iter().copied()), g.bfs([2]));
    assert_eq!(g.zero_one_bfs([2]), g.zero_one_bfs(Some(2)));
    assert_eq!(g.zero_one_bfs(s), g.zero_one_bfs(2..3));
}

#[test]
fn zero_cycle_and_later_improvement() {
    let (_, tree) = check(3, &[(0, 1, 0), (1, 2, 0), (2, 0, 0)], true, &[0]);
    assert_eq!(tree.dist, [Some(0); 3]);
    let (_, tree) = check(4, &[(0, 3, 1), (0, 1, 1), (0, 2, 0), (2, 3, 0)], true, &[0]);
    assert_eq!(tree.dist[3], Some(0));
    assert_eq!(tree.parent[3], Some(2));
}

#[test]
fn invalid_vertices_panic() {
    let g = Graph::directed(2, [(0, 1, 1usize)]);
    assert!(catch_unwind(|| g.bfs([0, 2])).is_err());
    assert!(catch_unwind(|| g.zero_one_bfs([0, 2])).is_err());
    assert!(catch_unwind(|| g.bfs([]).path_to(2)).is_err());
    assert!(catch_unwind(|| g.bfs_distances([0, 2])).is_err());
    assert!(catch_unwind(|| g.zero_one_bfs_distances([0, 2])).is_err());
    for (sources, t) in [(vec![0, 2], 0), (vec![], 2)] {
        assert!(catch_unwind(|| g.bfs_distance(sources.clone(), t)).is_err());
        assert!(catch_unwind(|| g.zero_one_bfs_distance(sources.clone(), t)).is_err());
        assert!(catch_unwind(|| g.bfs_to(sources.clone(), t)).is_err());
        assert!(catch_unwind(|| g.zero_one_bfs_to(sources.clone(), t)).is_err());
    }
}

#[test]
fn goal_weight_validation_stops_at_settlement() {
    let g = Graph::directed(3, [(0, 1, 1u8), (1, 2, 2)]);
    assert!(catch_unwind(|| g.zero_one_bfs_distances([0])).is_err());
    assert!(catch_unwind(|| g.zero_one_bfs_distance([0], 2)).is_err());
    assert!(catch_unwind(|| g.zero_one_bfs_to([0], 2)).is_err());
    assert_eq!(g.zero_one_bfs_distance([0], 1), Some(1));
    assert_eq!(g.zero_one_bfs_to([0], 1).unwrap().path(), [0, 1]);
    assert_eq!(g.bfs_distance([0], 2), Some(2));
    assert_eq!(g.bfs_to([0], 2).unwrap().path(), [0, 1, 2]);
}

#[test]
fn validates_every_reachable_weight_only() {
    for e in [(0, 1, 2i32), (0, 0, 2), (1, 0, 2), (1, 2, 2), (1, 2, -1)] {
        let g = Graph::directed(3, [(0, 1, 1), e]);
        assert!(catch_unwind(|| g.zero_one_bfs([0])).is_err(), "{e:?}");
    }
    let g = Graph::directed(3, [(0, 1, 1i64), (2, 0, 2)]);
    assert_eq!(g.zero_one_bfs([0]).dist, [Some(0), Some(1), None]);
    assert_eq!(
        Graph::directed(2, [(0, 1, 0usize)]).zero_one_bfs([0]).dist,
        [Some(0); 2]
    );
}

#[test]
fn bfs_ignores_weights_without_cloning() {
    let g = Graph::directed(3, [(0, 1, 0u64), (1, 2, 1_000_000_000_000_000_000)]);
    assert_eq!(g.bfs([0]).dist, [Some(0), Some(1), Some(2)]);
    struct Weight;
    assert_eq!(
        Graph::directed(2, [(0, 1, Weight)]).bfs([0]).dist[1],
        Some(1)
    );
}

/// Linux x86_64、Intel Core Ultra 7 155H、rustc 1.99.1。
/// 探索のみ cargo test --release で 1 秒、dev で 10 秒以内。
fn timed<T>(label: &str, search: impl FnOnce() -> T) -> T {
    let start = Instant::now();
    let tree = search();
    let elapsed = start.elapsed();
    eprintln!("{label}: {elapsed:?}");
    assert!(elapsed <= Duration::from_secs(if cfg!(debug_assertions) { 10 } else { 1 }));
    tree
}

#[test]
fn long_path_and_reconstruction() {
    const N: usize = 500_001;
    let graph = Graph::undirected(N, (1..N).map(|i| (i - 1, i, 0u8)));
    let tree = timed("bfs パス", || graph.bfs([0]));
    assert_eq!(tree.dist, (0..N).map(Some).collect::<Vec<_>>());
    let path = (0..N).collect::<Vec<_>>();
    assert_eq!(tree.path_to(N - 1).unwrap(), path);
    let zero = graph.zero_one_bfs([0]);
    assert_eq!(zero.dist[N - 1], Some(0));
    assert_eq!(zero.path_to(N - 1).unwrap(), path);
    assert_eq!(timed("パス全点", || graph.bfs_distances([0])), tree.dist);
    assert_eq!(
        timed("パス指定点", || graph.bfs_distance([0], N - 1)),
        Some(N - 1)
    );
    assert_eq!(
        timed("パス復元用", || graph.bfs_to([0], N - 1))
            .unwrap()
            .path(),
        path
    );
    assert_eq!(
        timed("0 パス全点", || graph.zero_one_bfs_distances([0])),
        zero.dist
    );
    assert_eq!(
        timed("0 パス指定点", || graph
            .zero_one_bfs_distance([0], N - 1)),
        Some(0)
    );
    assert_eq!(
        timed("0 パス復元用", || graph.zero_one_bfs_to([0], N - 1))
            .unwrap()
            .path(),
        path
    );
}

#[test]
fn large_random_graphs() {
    const N: usize = 500_000;
    let mut edges = Rng(0x7726_b752_33ce_f295).edges(N, N);
    let sources: Vec<_> = (0..N).step_by(1000).collect();
    for directed in [true, false] {
        let graph = if directed {
            Graph::directed(N, &edges)
        } else {
            Graph::undirected(N, &edges)
        };
        let label = if directed {
            "0-1 BFS 有向"
        } else {
            "0-1 BFS 無向"
        };
        let tree = timed(label, || graph.zero_one_bfs(sources.iter().copied()));
        assert_eq!(tree.dist, dijkstra(N, &edges, directed, &sources));
        let starts = || sources.iter().copied();
        assert_eq!(
            timed(label, || graph.zero_one_bfs_distances(starts())),
            tree.dist
        );
        assert_eq!(
            timed(label, || graph.zero_one_bfs_distance(starts(), N - 1)),
            tree.dist[N - 1]
        );
        assert_eq!(
            timed(label, || graph.zero_one_bfs_to(starts(), N - 1)).map(|r| r.dist),
            tree.dist[N - 1]
        );
    }
    for e in &mut edges {
        e.2 = 1;
    }
    let graph = Graph::undirected(N, &edges);
    let tree = timed("bfs 乱択", || graph.bfs(sources.iter().copied()));
    assert_eq!(tree.dist, dijkstra(N, &edges, false, &sources));
    let starts = || sources.iter().copied();
    assert_eq!(timed("全点", || graph.bfs_distances(starts())), tree.dist);
    assert_eq!(
        timed("指定点", || graph.bfs_distance(starts(), N - 1)),
        tree.dist[N - 1]
    );
    assert_eq!(
        timed("復元用", || graph.bfs_to(starts(), N - 1)).map(|r| r.dist),
        tree.dist[N - 1]
    );
}

fn compare_times<T: Eq>(label: &str, structure: impl Fn() -> T, distances: impl Fn() -> T) {
    let expected = structure();
    let measure = |run: &dyn Fn() -> T| {
        let start = Instant::now();
        let actual = std::hint::black_box(run());
        let compute = start.elapsed();
        assert!(actual == expected, "{label}");
        let start = Instant::now();
        drop(actual);
        compute + start.elapsed()
    };
    let mut full = Vec::new();
    let mut only = Vec::new();
    for i in 0..22 {
        let (a, b) = if i % 2 == 0 {
            (measure(&structure), measure(&distances))
        } else {
            let b = measure(&distances);
            (measure(&structure), b)
        };
        if i >= 2 {
            full.push(a);
            only.push(b);
        }
    }
    let median = |mut v: Vec<Duration>| {
        v.sort_unstable();
        (v[9] + v[10]).as_secs_f64() * 500.
    };
    println!("{label}: {:.3} / {:.3} ms", median(full), median(only));
}

#[test]
#[ignore = "他のテストと分けて時間を比較する"]
fn compare_bfs_distances() {
    const N: usize = 20_000;
    let line = Graph::directed(N, (1..N).map(|v| (v - 1, v, (v % 2) as u8)));
    let mut edges = Rng(0x704f_9472_a385_f332).edges(N, 4 * N);
    edges.extend((1..N).map(|v| (v - 1, v, 1)));
    let random = Graph::directed(N + 1, edges);
    for (name, g, t) in [
        ("近距離", &line, 10),
        ("遠距離", &line, N - 1),
        ("乱択", &random, N - 1),
        ("未到達", &random, N),
    ] {
        println!("{name}（構造体 / 距離専用）");
        compare_times("BFS 全点", || g.bfs([0]).dist, || g.bfs_distances([0]));
        compare_times(
            "BFS 指定点",
            || g.bfs_to([0], t).map(|r| r.dist),
            || g.bfs_distance([0], t),
        );
        compare_times(
            "0-1 全点",
            || g.zero_one_bfs([0]).dist,
            || g.zero_one_bfs_distances([0]),
        );
        compare_times(
            "0-1 指定点",
            || g.zero_one_bfs_to([0], t).map(|r| r.dist),
            || g.zero_one_bfs_distance([0], t),
        );
    }
}
