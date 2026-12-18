#[path = "support/dfs.rs"]
mod reference;

use competition::{Dfs, Graph, dfs};
use reference::{Edge, random, recursive};
use std::panic::{catch_unwind, resume_unwind};
use std::time::{Duration, Instant};

fn check(n: usize, edges: &[Edge], directed: bool, roots: &[usize]) -> Dfs {
    let g = if directed {
        Graph::directed(n, edges)
    } else {
        Graph::undirected(n, edges)
    };
    let tree = dfs(&g, roots.iter().copied());
    assert_eq!(tree, g.dfs(roots.iter().copied()));
    assert_eq!(tree, recursive(n, edges, directed, roots));
    let mut pre = tree.preorder.clone();
    let mut post = tree.postorder.clone();
    pre.sort_unstable();
    post.sort_unstable();
    assert_eq!(pre, post);
    assert_eq!(
        pre,
        (0..n)
            .filter(|&v| tree.depth[v].is_some())
            .collect::<Vec<_>>()
    );
    for v in 0..n {
        let Some(d) = tree.depth[v] else {
            assert_eq!(tree.path_to(v), None);
            continue;
        };
        let path = tree.path_to(v).unwrap();
        assert_eq!(path.len(), d + 1);
        assert_eq!(path[d], v);
        assert!(roots.contains(&path[0]));
        assert_eq!(tree.parent[path[0]], None);
        for pair in path.windows(2) {
            let (p, u) = (pair[0], pair[1]);
            assert_eq!(tree.parent[u], Some(p));
            let e = edges[tree.parent_edge[u].unwrap()];
            assert!(e == (p, u) || (!directed && e == (u, p)));
        }
    }
    tree
}

#[test]
fn empty_isolated_and_sequential_roots() {
    check(0, &[], false, &[]);
    check(1, &[], false, &[0]);
    check(3, &[(0, 1)], true, &[]);
    let tree = check(5, &[(0, 1), (3, 1)], false, &[2, 0, 1, 0]);
    assert_eq!(tree.preorder, [2, 0, 1, 3]);
    assert_eq!(tree.postorder, [2, 3, 1, 0]);
    assert_eq!(tree.depth, [Some(0), Some(1), Some(0), Some(2), None]);
    let tree = check(6, &[(0, 4), (1, 3), (2, 4)], false, &[0, 1, 2, 3, 4, 5]);
    assert_eq!(tree.preorder, [0, 4, 2, 1, 3, 5]);
    assert_eq!(tree.parent.iter().filter(|p| p.is_none()).count(), 3);
}

#[test]
fn siblings_and_non_tree_edges() {
    for (a, b) in [(1, 2), (2, 1)] {
        let tree = check(3, &[(0, a), (0, b), (1, 2)], false, &[0]);
        assert_eq!(tree.preorder, [0, a, b]);
        assert_eq!(tree.parent[b], Some(a));
    }
    let tree = check(
        4,
        &[(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)],
        false,
        &[0],
    );
    assert_eq!(tree.path_to(3).unwrap(), [0, 1, 2, 3]);
    let tree = check(2, &[(0, 1), (0, 1), (1, 1)], true, &[0, 1, 0]);
    assert_eq!(tree.parent_edge, [None, Some(0)]);
    let tree = check(
        4,
        &[(0, 1), (1, 2), (2, 0), (0, 2), (0, 3), (3, 2)],
        true,
        &[0],
    );
    assert_eq!(tree.parent_edge, [None, Some(0), Some(1), Some(4)]);
    check(2, &[(0, 1)], true, &[1]);
}

#[test]
fn reversed_postorder_is_topological_for_dag() {
    let edges = [(0, 1), (2, 1), (1, 4), (2, 3), (3, 4)];
    let tree = check(5, &edges, true, &[0, 1, 2, 3, 4]);
    let mut rank = [0; 5];
    for (i, &v) in tree.postorder.iter().rev().enumerate() {
        rank[v] = i;
    }
    assert!(edges.iter().all(|&(u, v)| rank[u] < rank[v]));
}

#[test]
fn path_center_and_star() {
    let path: Vec<_> = (1..7).map(|v| (v - 1, v)).collect();
    assert_eq!(check(7, &path, false, &[3]).preorder, [3, 2, 1, 0, 4, 5, 6]);
    let star: Vec<_> = (1..7).map(|v| (0, v)).collect();
    assert_eq!(check(7, &star, false, &[0]).preorder, [0, 1, 2, 3, 4, 5, 6]);
    assert_eq!(
        check(7, &star, false, &[2]).depth.into_iter().max(),
        Some(Some(2))
    );
}

#[test]
fn root_iterators_and_non_clone_weights() {
    struct Weight;
    let g = Graph::directed(2, [(0, 1, Weight)]);
    let tree = g.dfs([0]);
    assert_eq!(tree, dfs(&g, vec![0]));
    assert_eq!(tree, g.dfs(0..1));
    assert_eq!(tree, g.dfs([0].iter().copied()));
    assert_eq!(tree, g.dfs(Some(0)));
    assert!(catch_unwind(|| g.dfs([0, 2])).is_err());
    assert!(catch_unwind(|| tree.path_to(2)).is_err());
}

#[test]
fn random_graphs_match_recursion() {
    let mut next = random(0x1dfe_434c_d51a_4c2f);
    for n in 0..=8 {
        for m in 0..=if n == 0 { 0 } else { 20 } {
            for _ in 0..8 {
                let edges: Vec<_> = (0..m).map(|_| (next(n), next(n))).collect();
                for k in 0..=if n == 0 { 0 } else { 4 } {
                    let roots: Vec<_> = if k == 4 {
                        (0..n).collect()
                    } else {
                        (0..k).map(|_| next(n)).collect()
                    };
                    for directed in [false, true] {
                        if let Err(err) = catch_unwind(|| check(n, &edges, directed, &roots)) {
                            eprintln!(
                                "n={n}, edges={edges:?}, directed={directed}, roots={roots:?}"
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
fn random_subtrees_are_intervals() {
    let mut next = random(0x308c_065d_0289_1477);
    for n in 1..=30 {
        for _ in 0..16 {
            let edges: Vec<_> = (1..n).map(|v| (next(v), v)).collect();
            let root = next(n);
            let tree = check(n, &edges, false, &[root]);
            for u in 0..n {
                let subtree: Vec<_> = (0..n)
                    .filter(|&v| tree.path_to(v).unwrap().contains(&u))
                    .collect();
                let start = tree.preorder.iter().position(|&v| v == u).unwrap();
                let end = tree.postorder.iter().position(|&v| v == u).unwrap() + 1;
                for interval in [
                    &tree.preorder[start..start + subtree.len()],
                    &tree.postorder[end - subtree.len()..end],
                ] {
                    let mut actual = interval.to_vec();
                    actual.sort_unstable();
                    assert_eq!(actual, subtree, "edges={edges:?}, root={root}, u={u}");
                }
            }
        }
    }
}

#[test]
fn complete_binary_tree_matches_recursion() {
    let n = (1 << 19) - 1;
    let edges: Vec<_> = (1..n).map(|v| ((v - 1) / 2, v)).collect();
    let g = Graph::undirected(n, &edges);
    assert_eq!(g.dfs([0]), recursive(n, &edges, false, &[0]));
}

/// Linux x86_64、Intel Core Ultra 7 155H、rustc 1.99.1。
/// 頂点数 50 万。全頂点からの森の走査のみ release で 1 秒、dev で 10 秒以内。
fn timed(graph: &Graph) -> Dfs {
    let n = graph.vertex_count();
    let start = Instant::now();
    let tree = dfs(graph, 0..n);
    let elapsed = start.elapsed();
    eprintln!("n={n}, m={}: {elapsed:?}", graph.edge_count());
    assert!(elapsed <= Duration::from_secs(if cfg!(debug_assertions) { 10 } else { 1 }));
    assert_eq!(tree.preorder.len(), n);
    assert_eq!(tree.postorder.len(), n);
    tree
}

#[test]
fn deep_paths_and_random_graph() {
    const N: usize = 500_000;
    for reverse in [false, true] {
        let path = Graph::undirected(
            N,
            (1..N).map(|i| {
                let v = if reverse { N - i } else { i };
                (v - 1, v)
            }),
        );
        let tree = timed(&path);
        assert_eq!(tree.depth[N - 1], Some(N - 1));
        assert!(tree.path_to(N - 1).unwrap().into_iter().eq(0..N));
        assert!(tree.postorder.into_iter().eq((0..N).rev()));
    }
    let path = Graph::directed(N, (1..N).map(|v| (v - 1, v)));
    assert_eq!(path.dfs([N - 1]).preorder, [N - 1]);
    assert_eq!(path.dfs([0]).depth[N - 1], Some(N - 1));
    let mut next = random(0x63a2_7889_c61f_7295);
    let g = Graph::undirected(N, (0..N).map(|_| (next(N), next(N))));
    let tree = timed(&g);
    for v in 0..N {
        if let Some(p) = tree.parent[v] {
            assert_eq!(tree.depth[v], Some(tree.depth[p].unwrap() + 1));
            assert!(
                g.edges(p)
                    .iter()
                    .any(|e| e.to == v && Some(e.id) == tree.parent_edge[v])
            );
        } else {
            assert_eq!(tree.depth[v], Some(0));
        }
    }
}
