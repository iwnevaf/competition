use competition::Dfs;

pub type Edge = (usize, usize);

pub fn adjacency(n: usize, edges: &[Edge], directed: bool) -> Vec<Vec<(usize, usize)>> {
    let mut adj = vec![vec![]; n];
    for (i, &(u, v)) in edges.iter().enumerate() {
        adj[u].push((v, i));
        if !directed {
            adj[v].push((u, i));
        }
    }
    adj
}

pub fn empty(n: usize) -> Dfs {
    Dfs {
        preorder: vec![],
        postorder: vec![],
        parent: vec![None; n],
        parent_edge: vec![None; n],
        depth: vec![None; n],
    }
}

pub fn recursive(n: usize, edges: &[Edge], directed: bool, roots: &[usize]) -> Dfs {
    fn visit(adj: &[Vec<(usize, usize)>], tree: &mut Dfs, u: usize, d: usize) {
        tree.preorder.push(u);
        tree.depth[u] = Some(d);
        for &(v, i) in &adj[u] {
            if tree.depth[v].is_none() {
                tree.parent[v] = Some(u);
                tree.parent_edge[v] = Some(i);
                visit(adj, tree, v, d + 1);
            }
        }
        tree.postorder.push(u);
    }
    let adj = adjacency(n, edges, directed);
    let mut tree = empty(n);
    for &r in roots {
        if tree.depth[r].is_none() {
            visit(&adj, &mut tree, r, 0);
        }
    }
    tree
}

pub fn random(mut seed: u64) -> impl FnMut(usize) -> usize {
    move |bound| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed as usize % bound
    }
}
