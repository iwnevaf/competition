use crate::{Graph, One, Zero};
use std::collections::VecDeque;

#[cfg(test)]
mod tests;

/// BFS・0-1 BFS の結果。`order` 以外の配列の長さはグラフの頂点数。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bfs {
    /// 最も近い始点からの距離。到達しない頂点は `None`。
    pub dist: Vec<Option<usize>>,
    /// 最短路木の親。始点と到達しない頂点は `None`。
    pub parent: Vec<Option<usize>>,
    /// 親からの辺の入力時の添字（`Edge::id`）。親がなければ `None`。
    pub parent_edge: Vec<Option<usize>>,
    /// 到達した各頂点を距離の確定順に並べた列。距離は広義単調増加。
    pub order: Vec<usize>,
}

impl Bfs {
    /// 始点から `v` への最短路を両端を含む頂点列で返す。
    /// 始点なら `[v]`、到達しないなら `None`。範囲外ならパニックする。
    /// 時間計算量は経路の頂点数を `k` として `O(k + 1)`。
    pub fn path_to(&self, v: usize) -> Option<Vec<usize>> {
        self.dist[v]?;
        let mut path: Vec<_> = std::iter::successors(Some(v), |&u| self.parent[u]).collect();
        path.reverse();
        Some(path)
    }
}

/// 辺の重みを無視し、いずれかの始点からの最小辺数と最短路木を返す。
/// 同じ距離の候補は始点の順、次に各頂点の辺の入力順で探索して先に見つけたものを選ぶ。
/// 始点列は空でも重複してもよい。範囲外の始点があればパニックする。
/// 頂点数 `n`、辺数 `m`、重複込みの始点数 `k` に対して時間計算量は `O(n + m + k)`。
pub fn bfs<W>(g: &Graph<W>, sources: impl IntoIterator<Item = usize>) -> Bfs {
    search(g, sources, |_| true).0
}

/// 重みが 0 か 1 のグラフで、いずれかの始点からの最小重み和と最短路木を返す。
/// 同じ距離の候補の選び方は不定。始点列は空でも重複してもよい。
/// 範囲外の始点があるか、到達した頂点から出る辺の重みが 0・1 以外ならパニックする。
/// 頂点数 `n`、辺数 `m`、重複込みの始点数 `k` に対して時間計算量は `O(n + m + k)`。
pub fn zero_one_bfs<W>(g: &Graph<W>, sources: impl IntoIterator<Item = usize>) -> Bfs
where
    W: Copy + PartialEq + Zero + One,
{
    search(g, sources, |&weight| {
        if weight == W::zero() {
            false
        } else {
            assert!(weight == W::one(), "辺の重みが 0・1 以外です");
            true
        }
    })
    .0
}

/// 各辺のコストを `costs_one` で判定し、探索結果とキューに追加した回数を返す。
fn search<W>(
    g: &Graph<W>,
    sources: impl IntoIterator<Item = usize>,
    costs_one: impl Fn(&W) -> bool,
) -> (Bfs, usize) {
    let n = g.vertex_count();
    let mut tree = Bfs {
        dist: vec![None; n],
        parent: vec![None; n],
        parent_edge: vec![None; n],
        order: Vec::new(),
    };
    let mut queue = VecDeque::new();
    for s in sources {
        if tree.dist[s].is_none() {
            tree.dist[s] = Some(0);
            queue.push_back((s, 0));
        }
    }
    let mut pushes = queue.len();
    while let Some((u, d)) = queue.pop_front() {
        if tree.dist[u] != Some(d) {
            continue;
        }
        tree.order.push(u);
        for e in g.edges(u) {
            let v = e.to;
            let one = costs_one(&e.weight);
            let next = d + usize::from(one);
            if tree.dist[v].is_some_and(|old| old <= next) {
                continue;
            }
            tree.dist[v] = Some(next);
            tree.parent[v] = Some(u);
            tree.parent_edge[v] = Some(e.id);
            if one {
                queue.push_back((v, next));
            } else {
                queue.push_front((v, next));
            }
            pushes += 1;
        }
    }
    (tree, pushes)
}

impl<W> Graph<W> {
    /// [`bfs`] と同じ。辺の本数で最短距離を求める。
    pub fn bfs(&self, sources: impl IntoIterator<Item = usize>) -> Bfs {
        bfs(self, sources)
    }

    /// [`zero_one_bfs`] と同じ。重み 0・1 の和で最短距離を求める。
    pub fn zero_one_bfs(&self, sources: impl IntoIterator<Item = usize>) -> Bfs
    where
        W: Copy + PartialEq + Zero + One,
    {
        zero_one_bfs(self, sources)
    }
}
