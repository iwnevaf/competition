/// ある頂点から出ていく辺。始点は [`Graph::edges`] の引数で指定する。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Edge<W> {
    /// 行き先の頂点。
    pub to: usize,
    /// 重み。重みなしでは `()`。
    pub weight: W,
    /// 入力順に 0 から振った添字。無向辺は両方向で同じ値を持つ。
    pub id: usize,
}

/// 頂点が `0..n` の、構築後に辺を変更できないグラフ。
///
/// 重みなしでは `W = ()`。辺数を `m` として、重みが別途確保する領域を除く
/// メモリ使用量は `O(n + m)`。
#[derive(Clone, Debug)]
pub struct Graph<W = ()> {
    start: Vec<usize>,
    adj: Vec<Edge<W>>,
    edge_count: usize,
}

/// [`Graph`] に渡す辺。`(u, v)` は重み `()`、`(u, v, w)` は重み `w` として扱う。
/// タプルの参照も渡せる。その場合は重みを複製する。
pub trait IntoEdge<W> {
    /// 辺を `(始点, 終点, 重み)` に変換する。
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
    /// `n` 頂点の有向グラフを作る。入力の各辺を始点から終点への 1 要素として持つ。
    ///
    /// 端点が `n` 以上ならパニックする。参照からの重みの複製を含む辺の変換が
    /// 1 本あたり定数時間なら、辺数を `m` として時間計算量は `O(n + m)`。
    pub fn directed(n: usize, edges: impl IntoIterator<Item = impl IntoEdge<W>>) -> Self {
        Self::build(n, edges, |u, v, w| [(u, v, w)])
    }

    /// `n` 頂点の無向グラフを作る。重みを複製して両方向に同じ添字の辺を持つ。
    /// 自己ループは同じ頂点に 2 要素続けて現れる。
    ///
    /// 端点が `n` 以上ならパニックする。辺の変換と重みの複製が
    /// 1 本あたり定数時間なら、辺数を `m` として時間計算量は `O(n + m)`。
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

    /// 頂点数を返す。時間計算量は `O(1)`。
    pub fn vertex_count(&self) -> usize {
        self.start.len() - 1
    }

    /// 入力した辺の数を返す。無向辺も 1 本と数える。時間計算量は `O(1)`。
    pub fn edge_count(&self) -> usize {
        self.edge_count
    }

    /// 頂点 `u` から出ていく辺を入力の添字の昇順で返す。並行辺もすべて含む。
    ///
    /// `u` が範囲外ならパニックする。時間計算量は `O(1)`。
    pub fn edges(&self, u: usize) -> &[Edge<W>] {
        &self.adj[self.start[u]..self.start[u + 1]]
    }

    /// [`Self::edges`] と同じ順に行き先を返す。重複は取り除かない。
    ///
    /// `u` が範囲外ならパニックする。生成は `O(1)`、全走査は `O(degree(u))`。
    pub fn neighbors(
        &self,
        u: usize,
    ) -> impl ExactSizeIterator<Item = usize> + DoubleEndedIterator + '_ {
        self.edges(u).iter().map(|edge| edge.to)
    }

    /// 頂点 `u` から出ていく辺の数を返す。無向の自己ループは 2 と数える。
    ///
    /// `u` が範囲外ならパニックする。時間計算量は `O(1)`。
    pub fn degree(&self, u: usize) -> usize {
        self.edges(u).len()
    }
}
