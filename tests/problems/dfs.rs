use super::Submission;
use crate::reference::{Edge, adjacency, empty, random, recursive};
use competition::{Dfs, UnionFind};
use std::collections::VecDeque;
use std::fmt::Write;
use std::panic::{catch_unwind, resume_unwind};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Problem {
    Order,
    Size,
    Independent,
    Components,
    Bipartite,
}

#[test]
fn dfs_order() {
    verify("dfs_order", Problem::Order);
}
#[test]
fn dfs_subtree_size() {
    verify("dfs_subtree_size", Problem::Size);
}
#[test]
fn dfs_independent_set() {
    verify("dfs_independent_set", Problem::Independent);
}
#[test]
fn dfs_connected_components() {
    verify("dfs_connected_components", Problem::Components);
}
#[test]
fn dfs_bipartite() {
    verify("dfs_bipartite", Problem::Bipartite);
}

fn line<T: std::fmt::Display>(out: &mut String, values: impl IntoIterator<Item = T>) {
    for value in values {
        write!(out, "{value} ").unwrap();
    }
    out.push('\n');
}

/// 大きな入力の照合では、訪問候補と退出を逆順に積み、取り出した時点で初めて訪問を決める。
fn events(n: usize, edges: &[Edge], directed: bool, roots: &[usize]) -> Dfs {
    enum Event {
        Enter(usize, Option<(usize, usize)>),
        Exit(usize),
    }
    let adj = adjacency(n, edges, directed);
    let mut tree = empty(n);
    let mut stack = vec![];
    for &r in roots {
        stack.push(Event::Enter(r, None));
        while let Some(event) = stack.pop() {
            match event {
                Event::Exit(u) => tree.postorder.push(u),
                Event::Enter(u, from) => {
                    if tree.depth[u].is_some() {
                        continue;
                    }
                    tree.preorder.push(u);
                    tree.depth[u] = Some(if let Some((p, id)) = from {
                        tree.parent[u] = Some(p);
                        tree.parent_edge[u] = Some(id);
                        tree.depth[p].unwrap() + 1
                    } else {
                        0
                    });
                    stack.push(Event::Exit(u));
                    stack.extend(
                        adj[u]
                            .iter()
                            .rev()
                            .map(|&(v, id)| Event::Enter(v, Some((u, id)))),
                    );
                }
            }
        }
    }
    tree
}

fn order_output(tree: Dfs) -> String {
    let mut out = format!("{}\n", tree.preorder.len());
    line(&mut out, tree.preorder);
    line(&mut out, tree.postorder);
    for xs in [tree.parent, tree.parent_edge, tree.depth] {
        line(&mut out, xs.into_iter().map(|v| v.map_or(-1, |v| v as i64)));
    }
    out
}

fn bottom_up(n: usize, edges: &[Edge], root: usize) -> impl Iterator<Item = (usize, usize)> {
    let adj = adjacency(n, edges, false);
    let mut parent = vec![None; n];
    let mut queue = VecDeque::from([root]);
    let mut order = vec![];
    while let Some(u) = queue.pop_front() {
        order.push(u);
        for &(v, _) in &adj[u] {
            if Some(v) != parent[u] {
                parent[v] = Some(u);
                queue.push_back(v);
            }
        }
    }
    order
        .into_iter()
        .rev()
        .filter_map(move |v| parent[v].map(|p| (v, p)))
}

fn sizes(n: usize, edges: &[Edge], root: usize) -> String {
    let mut size = vec![1usize; n];
    for (v, p) in bottom_up(n, edges, root) {
        size[p] += size[v];
    }
    let mut out = String::new();
    line(&mut out, size);
    out
}

fn independent(edges: &[Edge], weights: &[u64]) -> u64 {
    let n = weights.len();
    if n <= 12 {
        return (0..1usize << n)
            .filter(|&mask| {
                edges
                    .iter()
                    .all(|&(u, v)| mask >> u & 1 == 0 || mask >> v & 1 == 0)
            })
            .map(|mask| {
                (0..n)
                    .filter(|&v| mask >> v & 1 == 1)
                    .map(|v| weights[v])
                    .sum()
            })
            .max()
            .unwrap();
    }
    // 葉から順に、選んだ場合の利得を親の重みから引く。
    let mut gain = weights.to_vec();
    for (v, p) in bottom_up(n, edges, 0) {
        gain[p] = gain[p].saturating_sub(gain[v]);
    }
    gain.iter().sum()
}

fn components(n: usize, edges: &[Edge]) -> String {
    fn root(parent: &mut [usize], mut v: usize) -> usize {
        while parent[v] != v {
            parent[v] = parent[parent[v]];
            v = parent[v];
        }
        v
    }
    let mut parent: Vec<_> = (0..n).collect();
    for &(u, v) in edges {
        let a = root(&mut parent, u);
        let b = root(&mut parent, v);
        parent[a] = b;
    }
    let mut groups: Vec<Vec<usize>> = vec![];
    let mut index = vec![usize::MAX; n];
    for v in 0..n {
        let r = root(&mut parent, v);
        if index[r] == usize::MAX {
            index[r] = groups.len();
            groups.push(vec![]);
        }
        groups[index[r]].push(v);
    }
    let mut out = format!("{}\n", groups.len());
    for group in groups {
        write!(out, "{} ", group.len()).unwrap();
        line(&mut out, group);
    }
    out
}

fn bipartite(n: usize, edges: &[Edge]) -> bool {
    if n <= 8 {
        return (0..1usize << n)
            .any(|mask| edges.iter().all(|&(u, v)| (mask >> u ^ mask >> v) & 1 == 1));
    }
    let mut uf = UnionFind::new(2 * n);
    for &(u, v) in edges {
        uf.unite(u, v + n);
        uf.unite(v, u + n);
    }
    (0..n).all(|u| !uf.same(u, u + n))
}

struct Case<'a> {
    n: usize,
    edges: &'a [Edge],
    directed: bool,
    roots: &'a [usize],
    weights: &'a [u64],
}

impl Case<'_> {
    fn input(&self, problem: Problem) -> String {
        let mut out = String::new();
        let n = self.n;
        let m = self.edges.len();
        match problem {
            Problem::Order => {
                writeln!(out, "{n} {m} {} {}", self.directed as u8, self.roots.len()).unwrap();
                line(&mut out, self.roots);
            }
            Problem::Size => writeln!(out, "{n} {}", self.roots[0]).unwrap(),
            Problem::Independent => {
                writeln!(out, "{n}").unwrap();
                line(&mut out, self.weights);
            }
            _ => writeln!(out, "{n} {m}").unwrap(),
        }
        for (u, v) in self.edges {
            writeln!(out, "{u} {v}").unwrap();
        }
        out
    }

    fn expected(&self, problem: Problem) -> String {
        let (n, edges) = (self.n, self.edges);
        match problem {
            Problem::Order => {
                let search = if n <= 8 { recursive } else { events };
                order_output(search(n, edges, self.directed, self.roots))
            }
            Problem::Size => sizes(n, edges, self.roots[0]),
            Problem::Independent => independent(edges, self.weights).to_string(),
            Problem::Components => components(n, edges),
            Problem::Bipartite => if bipartite(n, edges) { "Yes" } else { "No" }.to_string(),
        }
    }

    fn check(&self, submission: &Submission, problem: Problem, label: &str) {
        let input = self.input(problem);
        let result = catch_unwind(|| {
            let limit = Duration::from_secs(if cfg!(debug_assertions) { 20 } else { 2 });
            let start = Instant::now();
            let output = submission.run(&input, limit);
            if self.n > 12 {
                eprintln!("{problem:?} {label}: {:?}", start.elapsed());
            }
            let expected = self.expected(problem);
            let mut actual = output.split_whitespace();
            for (i, token) in expected.split_whitespace().enumerate() {
                assert_eq!(actual.next(), Some(token), "{label} 出力の位置 {i}");
            }
            assert_eq!(actual.next(), None);
        });
        if let Err(err) = result {
            if self.n <= 12 {
                eprintln!("{input}");
            }
            resume_unwind(err);
        }
    }
}

fn shuffle<T>(items: &mut [T], next: &mut impl FnMut(usize) -> usize) {
    for i in (1..items.len()).rev() {
        items.swap(i, next(i + 1));
    }
}

fn random_tree(n: usize, next: &mut impl FnMut(usize) -> usize) -> Vec<Edge> {
    let mut labels: Vec<_> = (0..n).collect();
    shuffle(&mut labels, next);
    let mut edges: Vec<_> = (1..n).map(|v| (labels[next(v)], labels[v])).collect();
    shuffle(&mut edges, next);
    edges
}

/// 50 万頂点、Linux x86_64、Intel Core Ultra 7 155H、rustc 1.99.1。
/// 提出形は rustc -O、入出力込みで各 2 秒（dev のテスト時は 20 秒）。
fn verify(id: &str, problem: Problem) {
    let submission = Submission::compile(
        id,
        &[
            "scanner",
            "index_or_minus_one",
            "yes_no",
            "graph",
            "depth_first_search",
        ],
    );
    submission.samples(id, |_, _| {});
    let mut next = random(0xa23b_96d5_f243_1587);
    let tree_only = matches!(problem, Problem::Size | Problem::Independent);
    let max_n = if problem == Problem::Independent {
        12
    } else {
        8
    };
    for n in 1..=max_n {
        for m in 0..=20 {
            let edges: Vec<_> = if tree_only {
                random_tree(n, &mut next)
            } else {
                (0..m).map(|_| (next(n), next(n))).collect()
            };
            let k = if problem == Problem::Order {
                next(n + 2)
            } else {
                1
            };
            let roots: Vec<_> = (0..k).map(|_| next(n)).collect();
            let weights: Vec<_> = (0..n).map(|_| next(1_000_000_001) as u64).collect();
            Case {
                n,
                edges: &edges,
                directed: problem == Problem::Order && next(2) == 1,
                roots: &roots,
                weights: &weights,
            }
            .check(&submission, problem, "乱択");
        }
    }
    const N: usize = 500_000;
    let weights: Vec<_> = (0..N).map(|_| next(1_000_000_001) as u64).collect();
    let run = |edges: &[Edge], roots: &[usize], label: &str| {
        Case {
            n: N,
            edges,
            directed: false,
            roots,
            weights: &weights,
        }
        .check(&submission, problem, label);
    };
    let mut edges: Vec<_> = (1..N).map(|v| (v - 1, v)).collect();
    run(&edges, &[0], "パス");
    edges.reverse();
    run(&edges, &[0], "パス逆順");
    shuffle(&mut edges, &mut next);
    run(&edges, &[0], "パス乱択順");
    if matches!(problem, Problem::Order | Problem::Size) {
        run(&edges, &[N / 2], "パス中央");
    }
    let star: Vec<_> = (1..N).map(|v| (0, v)).collect();
    run(&star, &[0], "星");
    let tree = random_tree(N, &mut next);
    run(&tree, &[0], "乱択木");
    if !tree_only {
        let edges: Vec<_> = (0..N).map(|_| (next(N), next(N))).collect();
        run(&edges, &(0..N).collect::<Vec<_>>(), "乱択グラフ");
    }
}
