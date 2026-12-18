use crate::Graph;

#[cfg(test)]
mod tests;

/// 深さ優先探索の結果。親・親への辺・深さの配列の長さはグラフの頂点数。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dfs {
    /// 到達した各頂点を初めて訪れた順（行きがけ順）。
    pub preorder: Vec<usize>,
    /// 到達した各頂点の子をすべて訪れ終えた順（帰りがけ順）。
    pub postorder: Vec<usize>,
    /// DFS 木の親。根と到達しない頂点は `None`。
    pub parent: Vec<Option<usize>>,
    /// 親からの辺の入力時の添字（`Edge::id`）。親がなければ `None`。
    pub parent_edge: Vec<Option<usize>>,
    /// DFS 木の根からの辺の本数。到達しない頂点は `None`。
    pub depth: Vec<Option<usize>>,
}

impl Dfs {
    /// DFS 木の根から `v` までの経路を両端を含む頂点列で返す。
    /// 根なら `[v]`、未到達なら `None`。範囲外ならパニックする。
    /// 到達時は `O(depth[v] + 1)`、未到達なら `O(1)`。
    pub fn path_to(&self, v: usize) -> Option<Vec<usize>> {
        self.depth[v]?;
        let mut path: Vec<_> = std::iter::successors(Some(v), |&u| self.parent[u]).collect();
        path.reverse();
        Some(path)
    }
}

/// `roots` を順に見て、未訪問ならその頂点を根に深さ優先探索する。
/// 各頂点の辺を入力順にたどる再帰版と同じ訪問順・親を返す。辺の重みは使わない。
/// 根の候補は空でも重複してもよい。範囲外の頂点があればパニックする。
/// 頂点数 `n`、辺数 `m`、重複込みの候補数 `k` に対して時間 `O(n + m + k)`、追加領域 `O(n)`。
pub fn dfs<W>(g: &Graph<W>, roots: impl IntoIterator<Item = usize>) -> Dfs {
    traverse(g, roots).0
}

/// 探索結果と、調べた隣接リストの要素数を返す。
fn traverse<W>(g: &Graph<W>, roots: impl IntoIterator<Item = usize>) -> (Dfs, usize) {
    let n = g.vertex_count();
    let mut tree = Dfs {
        preorder: Vec::new(),
        postorder: Vec::new(),
        parent: vec![None; n],
        parent_edge: vec![None; n],
        depth: vec![None; n],
    };
    let mut stack = Vec::new();
    let mut scanned = 0;
    for root in roots {
        if tree.depth[root].is_some() {
            continue;
        }
        tree.depth[root] = Some(0);
        tree.preorder.push(root);
        stack.push((root, 0));
        while let Some((u, next)) = stack.last_mut() {
            let u = *u;
            let Some(edge) = g.edges(u).get(*next) else {
                tree.postorder.push(u);
                stack.pop();
                continue;
            };
            *next += 1;
            scanned += 1;
            let v = edge.to;
            if tree.depth[v].is_some() {
                continue;
            }
            tree.parent[v] = Some(u);
            tree.parent_edge[v] = Some(edge.id);
            tree.depth[v] = Some(stack.len());
            tree.preorder.push(v);
            stack.push((v, 0));
        }
    }
    (tree, scanned)
}

impl<W> Graph<W> {
    /// [`dfs`] と同じ。根の候補を順に見て未訪問の頂点から深さ優先探索する。
    pub fn dfs(&self, roots: impl IntoIterator<Item = usize>) -> Dfs {
        dfs(self, roots)
    }
}
