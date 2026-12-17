use competition::{Edge, Graph, IntoEdge};
use std::fmt::Debug;
use std::panic::{catch_unwind, resume_unwind};
use std::time::{Duration, Instant};

fn check<W: Clone + Debug + Eq>(
    graph: &Graph<W>,
    n: usize,
    edges: &[(usize, usize, W)],
    undirected: bool,
) {
    let mut expected = vec![Vec::new(); n];
    for (id, &(u, v, ref weight)) in edges.iter().enumerate() {
        expected[u].push(Edge {
            to: v,
            weight: weight.clone(),
            id,
        });
        if undirected {
            expected[v].push(Edge {
                to: u,
                weight: weight.clone(),
                id,
            });
        }
    }

    let case = format!("n={n}, edges={edges:?}, undirected={undirected}");
    assert_eq!(graph.vertex_count(), n, "{case}");
    assert_eq!(graph.edge_count(), edges.len(), "{case}");
    for (u, row) in expected.iter().enumerate() {
        assert_eq!(graph.edges(u), row, "u={u}, {case}");
        assert_eq!(graph.degree(u), row.len(), "u={u}, {case}");
        let neighbors: Vec<_> = row.iter().map(|e| e.to).collect();
        assert_eq!(graph.neighbors(u).len(), row.len(), "u={u}, {case}");
        assert_eq!(
            graph.neighbors(u).collect::<Vec<_>>(),
            neighbors,
            "u={u}, {case}"
        );
        assert!(
            graph.neighbors(u).rev().eq(neighbors.into_iter().rev()),
            "u={u}, {case}"
        );
    }
}

fn check_unweighted(n: usize, pairs: &[(usize, usize)]) {
    let triples: Vec<_> = pairs.iter().map(|&(u, v)| (u, v, ())).collect();
    let directed = Graph::directed(n, pairs.iter().copied());
    let undirected = Graph::undirected(n, pairs.iter().copied());
    for graph in [
        directed,
        Graph::directed(n, pairs),
        Graph::directed(n, triples.clone()),
        Graph::directed(n, &triples),
    ] {
        check(&graph, n, &triples, false);
    }
    for graph in [
        undirected,
        Graph::undirected(n, pairs),
        Graph::undirected(n, triples.clone()),
        Graph::undirected(n, &triples),
    ] {
        check(&graph, n, &triples, true);
    }
}

#[test]
fn empty_graphs_and_isolated_vertices() {
    check_unweighted(0, &[]);
    check_unweighted(1, &[]);
    check_unweighted(5, &[(1, 3)]);
}

#[test]
fn parallel_edges_and_loops_preserve_input_ids_and_order() {
    check_unweighted(2, &[(0, 1), (0, 1)]);
    check_unweighted(1, &[(0, 0)]);
    let mut pairs = [(2, 1), (1, 0), (1, 1), (0, 1), (1, 2), (1, 0)];
    check_unweighted(3, &pairs);
    pairs.reverse();
    check_unweighted(3, &pairs);
}

#[test]
fn invalid_endpoints_and_queries_panic() {
    for n in [0, 2] {
        for edge in [(0, n), (n, 0), (0, usize::MAX), (usize::MAX, 0)] {
            assert!(catch_unwind(|| Graph::directed(n, [edge])).is_err());
            assert!(catch_unwind(|| Graph::undirected(n, [edge])).is_err());
        }
        let graph = Graph::directed(n, Vec::<(usize, usize)>::new());
        assert!(catch_unwind(|| graph.edges(n)).is_err());
        assert!(catch_unwind(|| graph.neighbors(n)).is_err());
        assert!(catch_unwind(|| graph.degree(n)).is_err());
    }
}

#[test]
fn owned_and_borrowed_weights_need_no_copy() {
    let edges = vec![
        (1, 0, "a".to_owned()),
        (0, 0, "b".to_owned()),
        (1, 0, "c".to_owned()),
    ];
    check(&Graph::directed(2, &edges), 2, &edges, false);
    check(&Graph::undirected(2, &edges), 2, &edges, true);
    check(&Graph::undirected(2, edges.clone()), 2, &edges, true);
}

#[test]
fn directed_moves_non_clone_weights() {
    struct Weight(i32);
    let graph = Graph::directed(2, [(1, 0, Weight(7)), (0, 1, Weight(9))]);
    assert_eq!(graph.edges(0)[0].weight.0, 9);
    assert_eq!(graph.edges(1)[0].weight.0, 7);
}

#[test]
fn random_graphs_match_adjacency_lists() {
    let mut seed = 0xd6e8_feb8_6659_fd93_u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    for n in 0..=8 {
        let max_edges = if n == 0 { 0 } else { 20 };
        for m in 0..=max_edges {
            for _ in 0..32 {
                let edges: Vec<_> = (0..m)
                    .map(|_| (next() as usize % n, next() as usize % n, next()))
                    .collect();
                for undirected in [false, true] {
                    let result = catch_unwind(|| {
                        let graph = if undirected {
                            Graph::undirected(n, &edges)
                        } else {
                            Graph::directed(n, &edges)
                        };
                        check(&graph, n, &edges, undirected);
                    });
                    if let Err(payload) = result {
                        eprintln!("n={n}, edges={edges:?}, undirected={undirected}");
                        resume_unwind(payload);
                    }
                }
            }
        }
    }
}

#[test]
fn converts_each_input_once_and_clones_only_for_reverse_edges() {
    use std::cell::Cell;

    struct Weight<'a>(&'a Cell<usize>);
    impl Clone for Weight<'_> {
        fn clone(&self) -> Self {
            self.0.set(self.0.get() + 1);
            Self(self.0)
        }
    }

    struct Input<'a> {
        conversions: &'a Cell<usize>,
        weight: Weight<'a>,
    }
    impl<'a> IntoEdge<Weight<'a>> for Input<'a> {
        fn into_edge(self) -> (usize, usize, Weight<'a>) {
            self.conversions.set(self.conversions.get() + 1);
            (0, 1, self.weight)
        }
    }

    let conversions = Cell::new(0);
    let clones = Cell::new(0);
    let inputs = || {
        (0..10).map(|_| Input {
            conversions: &conversions,
            weight: Weight(&clones),
        })
    };
    Graph::directed(2, inputs());
    assert_eq!(conversions.get(), 10);
    assert_eq!(clones.get(), 0);
    Graph::undirected(2, inputs());
    assert_eq!(conversions.get(), 20);
    assert_eq!(clones.get(), 10);
}

/// n = m = 5·10^5、重み u64 の無向閉路を頂点番号とは異なる順で入力する。
/// 構築と全辺の走査を cargo test --release で 1 秒以内、dev で 10 秒以内とする。
/// 実行環境: Linux x86_64、Intel Core Ultra 7 155H、rustc 1.99.1。
#[test]
fn builds_and_traverses_large_graph_within_time_limit() {
    const N: usize = 500_000;
    let edges = (0..N).map(|id| {
        let u = (id * 997) % N;
        (u, (u + 1) % N, id as u64 + 1)
    });
    let limit = Duration::from_secs(if cfg!(debug_assertions) { 10 } else { 1 });
    let start = Instant::now();
    let graph = Graph::undirected(N, edges);
    let mut visited = 0;
    for u in 0..N {
        let row = graph.edges(u);
        assert_eq!(row.len(), 2);
        assert!(row[0].id < row[1].id && row[1].id < N);
        for e in row {
            let from = e.id * 997 % N;
            let to = (from + 1) % N;
            assert!((u, e.to) == (from, to) || (u, e.to) == (to, from));
            assert_eq!(e.weight, e.id as u64 + 1);
            visited += 1;
        }
    }
    let elapsed = start.elapsed();
    assert_eq!(visited, 2 * N);
    assert_eq!(graph.edge_count(), N);
    eprintln!("構築と全辺の走査: {elapsed:?}");
    assert!(elapsed <= limit, "{elapsed:?}");
}
