pub struct Rng(pub u64);

impl Rng {
    pub fn next(&mut self, bound: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as usize % bound
    }
}

pub fn bellman_ford(
    n: usize,
    edges: &[(usize, usize, u8)],
    directed: bool,
    sources: &[usize],
) -> Vec<Option<u128>> {
    let mut d = vec![u128::MAX; n];
    for &s in sources {
        d[s] = 0;
    }
    for _ in 1..n {
        for &(u, v, w) in edges {
            d[v] = d[v].min(d[u].saturating_add(w.into()));
            if !directed {
                d[u] = d[u].min(d[v].saturating_add(w.into()));
            }
        }
    }
    d.into_iter()
        .map(|x| (x != u128::MAX).then_some(x))
        .collect()
}
