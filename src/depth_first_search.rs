use crate::Graph;

#[cfg(test)]
mod tests;

/// 深さ優先探索の結果。グラフの頂点を `0..n` とし、親をたどってできる木（DFS 木）と訪問順を表す。`dfs` が返す。
///
/// - 子の結果を親に集める（部分木の大きさ、木 DP）: `postorder` の順に、`v` の値を `parent[v]` に加える。
/// - 親の結果を子に配る（根からの距離）: `preorder` の順に、`parent[v]` の値から `v` の値を作る。
///
/// ```
/// use competition::Graph;
///
/// // 根 0 の木で、部分木の大きさを求める
/// let g = Graph::undirected(4, [(0, 1), (1, 2), (0, 3)]);
/// let t = g.dfs([0]);
/// let mut size = vec![1; 4];
/// for &v in &t.postorder {
///     if let Some(p) = t.parent[v] {
///         size[p] += size[v];
///     }
/// }
/// assert_eq!(size, [4, 2, 1, 1]);
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dfs {
    /// 訪れた頂点を、訪れた順（行きがけ順）に並べた列。親は子より先に来る。
    pub preorder: Vec<usize>,
    /// 訪れた頂点を、出ていく辺をすべて見終えた順（帰りがけ順）に並べた列。子は親より先に来る。
    pub postorder: Vec<usize>,
    /// 長さ `n`。`parent[v]` は、`v` へ進む直前の頂点。`v` が根か、訪れていなければ `None`。
    pub parent: Vec<Option<usize>>,
    /// 長さ `n`。`parent_edge[v]` は、`parent[v]` から `v` へ進んだ辺の添字（`Edge::id`）。`parent[v]` が `None` なら `None`。
    pub parent_edge: Vec<Option<usize>>,
    /// 長さ `n`。`depth[v]` は、DFS 木の根から `v` までの辺の本数。訪れていなければ `None`。
    pub depth: Vec<Option<usize>>,
}

impl Dfs {
    /// DFS 木の根から頂点 `v` までの経路を、両端を含む頂点の列で返す。`v` が根なら `[v]`、訪れていなければ `None`。
    ///
    /// 木では唯一の経路になる。一般のグラフでは最短とは限らない。
    /// `v` が `n` 以上ならパニックする。`O(depth[v] + 1)`。
    pub fn path_to(&self, v: usize) -> Option<Vec<usize>> {
        self.depth[v]?;
        let mut path: Vec<_> = std::iter::successors(Some(v), |&u| self.parent[u]).collect();
        path.reverse();
        Some(path)
    }
}

/// 根の候補 `roots` を順に見て、未訪問の頂点から深さ優先でたどり、訪問順・親・深さを [`Dfs`] で返す。
///
/// 頂点 `u` では、出ていく辺を添字の順に見て、未訪問の行き先があればすぐに進む。結果は一意に決まり、辺の重みは使わない。
/// 単一の根は `[r]`、全頂点を覆うなら `0..n` を渡す。重複しても空でもよい。範囲外の頂点があればパニックする。
/// 再帰しないので、深い木でもスタックがあふれない。
/// 時間 `O(n + m + k)`、追加のメモリ `O(n)`（`n` は頂点数、`m` は辺の数、`k` は候補の数）。
///
/// ```
/// use competition::{Graph, dfs};
///
/// let g = Graph::undirected(4, [(0, 1), (1, 2), (0, 3)]);
/// let t = dfs(&g, [0]);
/// assert_eq!(t.preorder, [0, 1, 2, 3]);
/// assert_eq!(t.postorder, [2, 1, 3, 0]);
/// assert_eq!(t.depth, [Some(0), Some(1), Some(2), Some(1)]);
/// ```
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
    /// [`dfs`]`(self, roots)` と同じ。根の候補 `roots` を順に見て、未訪問の頂点から深さ優先でたどり、訪問順・親・深さを [`Dfs`] で返す。
    ///
    /// 頂点 `u` では、出ていく辺を添字の順に見て、未訪問の行き先があればすぐに進む。結果は一意に決まり、辺の重みは使わない。
    /// 単一の根は `[r]`、全頂点を覆うなら `0..n` を渡す。重複しても空でもよい。範囲外の頂点があればパニックする。
    /// 再帰しないので、深い木でもスタックがあふれない。
    /// 時間 `O(n + m + k)`、追加のメモリ `O(n)`（`n` は頂点数、`m` は辺の数、`k` は候補の数）。
    ///
    /// ```
    /// use competition::Graph;
    ///
    /// let g = Graph::undirected(4, [(0, 1), (1, 2), (0, 3)]);
    /// let t = g.dfs([0]);
    /// assert_eq!(t.preorder, [0, 1, 2, 3]);
    /// assert_eq!(t.postorder, [2, 1, 3, 0]);
    /// assert_eq!(t.depth, [Some(0), Some(1), Some(2), Some(1)]);
    /// ```
    pub fn dfs(&self, roots: impl IntoIterator<Item = usize>) -> Dfs {
        dfs(self, roots)
    }
}
