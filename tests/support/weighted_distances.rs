pub struct Rng(pub u64);

impl Rng {
    pub fn next(&mut self, bound: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as usize % bound
    }
}

pub fn bellman_ford<W: Copy + Into<u128>>(
    n: usize,
    edges: &[(usize, usize, W)],
    directed: bool,
    sources: &[usize],
) -> Vec<Option<u128>> {
    let mut d = vec![u128::MAX; n];
    for &s in sources {
        d[s] = 0;
    }
    for _ in 1..n {
        let mut changed = false;
        for &(u, v, w) in edges {
            let next = d[u].saturating_add(w.into());
            if next < d[v] {
                d[v] = next;
                changed = true;
            }
            if !directed {
                let next = d[v].saturating_add(w.into());
                if next < d[u] {
                    d[u] = next;
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    d.into_iter()
        .map(|x| (x != u128::MAX).then_some(x))
        .collect()
}
