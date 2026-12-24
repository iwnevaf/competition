/// 頂点 `u` から出ていく辺。[`Graph::edges`]`(u)` の要素で、始点 `u` は持たない。
///
/// `for &Edge { to, weight, id } in g.edges(u)` のように分解して使える。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Edge<W> {
    /// 行き先の頂点。
    pub to: usize,
    /// 重み。重みなしのグラフでは `()`。
    pub weight: W,
    /// 辺の添字。グラフを作るときに渡した順に 0 から付く。無向辺は、どちらの向きでも同じ値になる。
    pub id: usize,
}

/// 頂点が `0..n` で、辺が重み `W` を持つグラフ。重みなしなら `Graph`（`Graph<()>`）。
///
/// `i` 番目の辺 `(u, v, w)` は、有向なら `u` から出る辺、無向なら `u` と `v` の両方から出る辺になる。
/// 並行辺と自己ループも持てる。作った後に辺を変えることはできない。
///
/// - 作る: [`Graph::directed`]（有向）・[`Graph::undirected`]（無向）
/// - 調べる: [`edges`](Self::edges)・[`neighbors`](Self::neighbors)・[`degree`](Self::degree)・
///   [`vertex_count`](Self::vertex_count)・[`edge_count`](Self::edge_count)
/// - 探索する: [`bfs`](Self::bfs)・[`zero_one_bfs`](Self::zero_one_bfs)・[`dfs`](Self::dfs)・[`dijkstra`](Self::dijkstra)
///
/// ```
/// use competition::{Edge, Graph};
///
/// // 重みなしの無向グラフ
/// let g = Graph::undirected(4, [(0, 1), (1, 2), (1, 3)]);
/// assert_eq!(g.neighbors(1).collect::<Vec<_>>(), [0, 2, 3]);
///
/// // 重み付きの有向グラフ
/// let g = Graph::directed(3, [(0, 1, 5_u64), (0, 2, 7)]);
/// let sum: u64 = g.edges(0).iter().map(|e| e.weight).sum();
/// assert_eq!(sum, 12);
/// ```
#[derive(Clone, Debug)]
pub struct Graph<W = ()> {
    start: Vec<usize>,
    adj: Vec<Edge<W>>,
    edge_count: usize,
}

/// [`Graph`] を作るときに渡せる辺。利用者が実装する必要はない。
///
/// `(u, v)` は重み `()` の辺、`(u, v, w)` は重み `w` の辺になる。組への参照も渡せて、そのときは重みを複製する。
pub trait IntoEdge<W> {
    /// 辺を `(始点, 終点, 重み)` に変換して返す。
    fn into_edge(self) -> (usize, usize, W);
}

impl IntoEdge<()> for (usize, usize) {
    fn into_edge(self) -> (usize, usize, ()) {
        (self.0, self.1, ())
    }
}

impl<W> IntoEdge<W> for (usize, usize, W) {
    fn into_edge(self) -> (usize, usize, W) {
        self
    }
}

impl IntoEdge<()> for &(usize, usize) {
    fn into_edge(self) -> (usize, usize, ()) {
        (*self).into_edge()
    }
}

impl<W: Clone> IntoEdge<W> for &(usize, usize, W) {
    fn into_edge(self) -> (usize, usize, W) {
        self.clone()
    }
}

impl<W> Graph<W> {
    /// 頂点数 `n` と辺の列を受け取り、有向グラフを返す。`i` 番目の辺 `(u, v)` か `(u, v, w)` は、`u` から `v` への添字 `i` の辺になる。
    ///
    /// 端点は 0 始まりで `n` 未満とし、それ以外があればパニックする。`edges` は 1 回だけ先頭から読む。`O(n + m)`。
    ///
    /// ```
    /// use competition::Graph;
    ///
    /// let g = Graph::directed(3, [(0, 1), (0, 2), (2, 0)]);
    /// assert_eq!(g.neighbors(0).collect::<Vec<_>>(), [1, 2]);
    /// assert_eq!(g.degree(1), 0);
    /// ```
    pub fn directed(n: usize, edges: impl IntoIterator<Item = impl IntoEdge<W>>) -> Self {
        Self::build(n, edges, |u, v, w| [(u, v, w)])
    }

    /// 頂点数 `n` と辺の列を受け取り、無向グラフを返す。`i` 番目の辺 `(u, v)` か `(u, v, w)` は、`u` から `v` と `v` から `u` の両方の辺になり、どちらも添字 `i` を持つ。
    ///
    /// 自己ループは、同じ頂点から出る辺として 2 回続けて現れる。
    /// 端点は 0 始まりで `n` 未満とし、それ以外があればパニックする。`edges` は 1 回だけ先頭から読む。`O(n + m)`。
    ///
    /// ```
    /// use competition::Graph;
    ///
    /// let g = Graph::undirected(3, [(0, 1), (0, 2)]);
    /// assert_eq!(g.neighbors(0).collect::<Vec<_>>(), [1, 2]);
    /// assert_eq!(g.neighbors(1).collect::<Vec<_>>(), [0]);
    /// ```
    pub fn undirected(n: usize, edges: impl IntoIterator<Item = impl IntoEdge<W>>) -> Self
    where
        W: Clone,
    {
        Self::build(n, edges, |u, v, w| [(u, v, w.clone()), (v, u, w)])
    }

    fn build<const D: usize>(
        n: usize,
        edges: impl IntoIterator<Item = impl IntoEdge<W>>,
        directions: impl Fn(usize, usize, W) -> [(usize, usize, W); D],
    ) -> Self {
        let edges = edges.into_iter();
        let capacity = edges.size_hint().0 * D;
        let mut start = vec![0; n.checked_add(1).unwrap()];
        let mut adj = Vec::with_capacity(capacity);
        let mut positions = Vec::with_capacity(capacity);
        for (id, edge) in edges.enumerate() {
            let (u, v, weight) = edge.into_edge();
            assert!(
                u < n && v < n,
                "辺 {id} の端点 ({u}, {v}) が 0..{n} の範囲外です"
            );
            for (from, to, weight) in directions(u, v, weight) {
                start[from] += 1;
                positions.push(from);
                adj.push(Edge { to, weight, id });
            }
        }

        for u in 1..=n {
            start[u] += start[u - 1];
        }
        for pos in positions.iter_mut().rev() {
            let end = &mut start[*pos];
            *end -= 1;
            *pos = *end;
        }
        for i in 0..adj.len() {
            while positions[i] != i {
                let j = positions[i];
                adj.swap(i, j);
                positions.swap(i, j);
            }
        }

        Self {
            start,
            edge_count: adj.len() / D,
            adj,
        }
    }

    /// 頂点数 `n` を返す。`O(1)`。
    pub fn vertex_count(&self) -> usize {
        self.start.len() - 1
    }

    /// 作るときに渡した辺の数 `m` を返す。無向辺も 1 本と数える。`O(1)`。
    pub fn edge_count(&self) -> usize {
        self.edge_count
    }

    /// 頂点 `u` から出ていく辺を、添字の昇順に並べたスライスを返す。並行辺もすべて含む。
    ///
    /// `u` が `n` 以上ならパニックする。`O(1)`。
    pub fn edges(&self, u: usize) -> &[Edge<W>] {
        &self.adj[self.start[u]..self.start[u + 1]]
    }

    /// 頂点 `u` から出ていく辺の行き先を、[`edges`](Self::edges) と同じ順に返すイテレータ。並行辺があれば、同じ頂点が複数回現れる。
    ///
    /// `u` が `n` 以上ならパニックする。最後まで回して `O(degree(u))`。
    pub fn neighbors(
        &self,
        u: usize,
    ) -> impl ExactSizeIterator<Item = usize> + DoubleEndedIterator + '_ {
        self.edges(u).iter().map(|edge| edge.to)
    }

    /// 頂点 `u` から出ていく辺の数を返す。無向グラフの自己ループは 2 と数える。
    ///
    /// `u` が `n` 以上ならパニックする。`O(1)`。
    pub fn degree(&self, u: usize) -> usize {
        self.edges(u).len()
    }
}
