use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub type Edge = (usize, usize, u8);

pub struct Rng(pub u64);

impl Rng {
    pub fn next(&mut self, bound: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as usize % bound
    }

    pub fn edges(&mut self, n: usize, m: usize) -> Vec<Edge> {
        (0..m)
            .map(|_| (self.next(n), self.next(n), self.next(2) as u8))
            .collect()
    }
}

pub fn arcs(edges: &[Edge], directed: bool) -> impl Iterator<Item = Edge> {
    edges.iter().flat_map(move |&(u, v, w)| {
        [(u, v, w), (v, u, w)]
            .into_iter()
            .take(if directed { 1 } else { 2 })
    })
}

pub fn floyd_warshall(
    n: usize,
    edges: &[Edge],
    directed: bool,
    sources: &[usize],
) -> Vec<Option<usize>> {
    let mut d = vec![vec![usize::MAX; n]; n];
    for (u, v, _) in arcs(edges, directed) {
        d[u][v] = 1;
    }
    for (i, row) in d.iter_mut().enumerate() {
        row[i] = 0;
    }
    for k in 0..n {
        for i in 0..n {
            for j in 0..n {
                d[i][j] = d[i][j].min(d[i][k].saturating_add(d[k][j]));
            }
        }
    }
    (0..n)
        .map(|v| {
            sources
                .iter()
                .map(|&s| d[s][v])
                .min()
                .filter(|&x| x != usize::MAX)
        })
        .collect()
}

pub fn bellman_ford(
    n: usize,
    edges: &[Edge],
    directed: bool,
    sources: &[usize],
) -> Vec<Option<usize>> {
    let mut d = vec![usize::MAX; n];
    for &s in sources {
        d[s] = 0;
    }
    for _ in 0..n {
        for (u, v, w) in arcs(edges, directed) {
            d[v] = d[v].min(d[u].saturating_add(w as usize));
        }
    }
    d.into_iter()
        .map(|x| (x != usize::MAX).then_some(x))
        .collect()
}

pub fn dijkstra(n: usize, edges: &[Edge], directed: bool, sources: &[usize]) -> Vec<Option<usize>> {
    let mut adj = vec![vec![]; n];
    for (u, v, w) in arcs(edges, directed) {
        adj[u].push((v, w));
    }
    let mut d = vec![None; n];
    let mut heap = BinaryHeap::new();
    for &s in sources {
        if d[s].is_none() {
            d[s] = Some(0);
            heap.push(Reverse((0, s)));
        }
    }
    while let Some(Reverse((cost, u))) = heap.pop() {
        if d[u] != Some(cost) {
            continue;
        }
        for &(v, w) in &adj[u] {
            let next = cost + w as usize;
            if d[v].is_none_or(|old| next < old) {
                d[v] = Some(next);
                heap.push(Reverse((next, v)));
            }
        }
    }
    d
}
