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
        Some(restore_path(&self.parent, v))
    }
}

/// ゴールまでの探索結果。距離と経路復元に必要な親だけを保持する。
#[derive(Clone, Debug)]
pub struct BfsGoal {
    /// 最も近い始点からゴールまでの距離。
    pub dist: usize,
    target: usize,
    parent: Vec<Option<usize>>,
}

impl BfsGoal {
    /// 始点からゴールまでの両端を含む最短路。ゴールが始点ならゴールだけを返す。
    /// 時間と追加領域は経路の頂点数に比例する。
    pub fn path(&self) -> Vec<usize> {
        restore_path(&self.parent, self.target)
    }
}

fn restore_path(parent: &[Option<usize>], target: usize) -> Vec<usize> {
    let mut path: Vec<_> = std::iter::successors(Some(target), |&u| parent[u]).collect();
    path.reverse();
    path
}

/// 辺の重みを無視し、いずれかの始点からの最小辺数と最短路木を返す。
/// 同じ距離の候補は始点の順、次に各頂点の辺の入力順で探索して先に見つけたものを選ぶ。
/// 始点列は空でも重複してもよい。範囲外の始点があればパニックする。
/// 頂点数 `n`、辺数 `m`、重複込みの始点数 `k` に対して時間計算量は `O(n + m + k)`。
pub fn bfs<W>(g: &Graph<W>, sources: impl IntoIterator<Item = usize>) -> Bfs {
    search_tree(g, sources, |_| true)
}

/// 重みが 0 か 1 のグラフで、いずれかの始点からの最小重み和と最短路木を返す。
/// 同じ距離の候補の選び方は不定。始点列は空でも重複してもよい。
/// 範囲外の始点があるか、到達した頂点から出る辺の重みが 0・1 以外ならパニックする。
/// 頂点数 `n`、辺数 `m`、重複込みの始点数 `k` に対して時間計算量は `O(n + m + k)`。
pub fn zero_one_bfs<W>(g: &Graph<W>, sources: impl IntoIterator<Item = usize>) -> Bfs
where
    W: Copy + PartialEq + Zero + One,
{
    search_tree(g, sources, costs_one)
}

/// 重みを無視し、最も近い始点からの最小辺数を各頂点について返す。未到達は `None`。
/// 始点列は空でも重複してもよい。始点が範囲外ならパニックする。
/// 頂点数 `n`、辺数 `m`、重複込みの始点数 `k` に対して時間 `O(n + m + k)`、追加領域 `O(n)`。
pub fn bfs_distances<W>(
    g: &Graph<W>,
    sources: impl IntoIterator<Item = usize>,
) -> Vec<Option<usize>> {
    search_distances(g, sources, None, |_| true)
}

/// 重みを無視し、最も近い始点からの最小辺数をゴール `t` について返す。未到達は `None`。
/// `t` の確定直後に出辺を調べずに終了する。
/// 始点列は空でも重複してもよい。始点または `t` が範囲外ならパニックする。
/// 頂点数 `n`、辺数 `m`、重複込みの始点数 `k` に対して時間 `O(n + m + k)`、追加領域 `O(n)`。
pub fn bfs_distance<W>(
    g: &Graph<W>,
    sources: impl IntoIterator<Item = usize>,
    t: usize,
) -> Option<usize> {
    search_distances(g, sources, Some(t), |_| true)[t]
}

/// 重みを無視し、最も近い始点からの最小辺数とゴール `t` までの経路復元用の情報を返す。未到達は `None`。
/// 同距離では始点順・辺の入力順に従う。
/// `t` の確定直後に出辺を調べずに終了する。
/// 始点列は空でも重複してもよい。始点または `t` が範囲外ならパニックする。
/// 頂点数 `n`、辺数 `m`、重複込みの始点数 `k` に対して時間 `O(n + m + k)`、追加領域 `O(n)`。
pub fn bfs_to<W>(
    g: &Graph<W>,
    sources: impl IntoIterator<Item = usize>,
    t: usize,
) -> Option<BfsGoal> {
    search_goal(g, sources, t, |_| true)
}

/// 最も近い始点からの重み 0・1 の最小和を各頂点について返す。未到達は `None`。
/// 走査した辺の重みが 0・1 以外ならパニックする。
/// 始点列は空でも重複してもよい。始点が範囲外ならパニックする。
/// 頂点数 `n`、辺数 `m`、重複込みの始点数 `k` に対して時間 `O(n + m + k)`、追加領域 `O(n)`。
pub fn zero_one_bfs_distances<W>(
    g: &Graph<W>,
    sources: impl IntoIterator<Item = usize>,
) -> Vec<Option<usize>>
where
    W: Copy + PartialEq + Zero + One,
{
    search_distances(g, sources, None, costs_one)
}

/// 最も近い始点からの重み 0・1 の最小和をゴール `t` について返す。未到達は `None`。
/// 走査した辺の重みが 0・1 以外ならパニックする。
/// `t` の確定直後に出辺を調べずに終了する。
/// 始点列は空でも重複してもよい。始点または `t` が範囲外ならパニックする。
/// 頂点数 `n`、辺数 `m`、重複込みの始点数 `k` に対して時間 `O(n + m + k)`、追加領域 `O(n)`。
pub fn zero_one_bfs_distance<W>(
    g: &Graph<W>,
    sources: impl IntoIterator<Item = usize>,
    t: usize,
) -> Option<usize>
where
    W: Copy + PartialEq + Zero + One,
{
    search_distances(g, sources, Some(t), costs_one)[t]
}

/// 最も近い始点からの重み 0・1 の最小和とゴール `t` までの経路復元用の情報を返す。未到達は `None`。
/// 同距離の最短路の選び方は不定。
/// 走査した辺の重みが 0・1 以外ならパニックする。
/// `t` の確定直後に出辺を調べずに終了する。
/// 始点列は空でも重複してもよい。始点または `t` が範囲外ならパニックする。
/// 頂点数 `n`、辺数 `m`、重複込みの始点数 `k` に対して時間 `O(n + m + k)`、追加領域 `O(n)`。
pub fn zero_one_bfs_to<W>(
    g: &Graph<W>,
    sources: impl IntoIterator<Item = usize>,
    t: usize,
) -> Option<BfsGoal>
where
    W: Copy + PartialEq + Zero + One,
{
    search_goal(g, sources, t, costs_one)
}

fn costs_one<W: Copy + PartialEq + Zero + One>(&weight: &W) -> bool {
    if weight == W::zero() {
        false
    } else {
        assert!(weight == W::one(), "辺の重みが 0・1 以外です");
        true
    }
}

fn search_tree<W>(
    g: &Graph<W>,
    sources: impl IntoIterator<Item = usize>,
    costs_one: impl Fn(&W) -> bool,
) -> Bfs {
    let mut parent = vec![None; g.vertex_count()];
    let mut parent_edge = vec![None; g.vertex_count()];
    let mut order = Vec::new();
    let (dist, _) = search(
        g,
        sources,
        None,
        costs_one,
        |v, u, id| {
            parent[v] = Some(u);
            parent_edge[v] = Some(id);
        },
        |u| order.push(u),
    );
    Bfs {
        dist,
        parent,
        parent_edge,
        order,
    }
}

fn search_goal<W>(
    g: &Graph<W>,
    sources: impl IntoIterator<Item = usize>,
    t: usize,
    costs_one: impl Fn(&W) -> bool,
) -> Option<BfsGoal> {
    let mut parent = vec![None; g.vertex_count()];
    let (dist, _) = search(
        g,
        sources,
        Some(t),
        costs_one,
        |v, u, _| parent[v] = Some(u),
        |_| {},
    );
    Some(BfsGoal {
        dist: dist[t]?,
        target: t,
        parent,
    })
}

fn search_distances<W>(
    g: &Graph<W>,
    sources: impl IntoIterator<Item = usize>,
    target: Option<usize>,
    costs_one: impl Fn(&W) -> bool,
) -> Vec<Option<usize>> {
    search(g, sources, target, costs_one, |_, _, _| {}, |_| {}).0
}

/// 緩和時と確定時に必要な情報を記録し、距離配列とキューへの追加回数を返す。
/// ゴール指定時はゴール以外の距離に暫定値が含まれる。
fn search<W>(
    g: &Graph<W>,
    sources: impl IntoIterator<Item = usize>,
    target: Option<usize>,
    costs_one: impl Fn(&W) -> bool,
    mut update: impl FnMut(usize, usize, usize),
    mut settle: impl FnMut(usize),
) -> (Vec<Option<usize>>, usize) {
    let n = g.vertex_count();
    if let Some(t) = target {
        assert!(t < n);
    }
    let mut dist = vec![None; n];
    let mut queue = VecDeque::new();
    for s in sources {
        if dist[s].is_none() {
            dist[s] = Some(0);
            queue.push_back((s, 0));
        }
    }
    let mut pushes = queue.len();
    while let Some((u, d)) = queue.pop_front() {
        if dist[u] != Some(d) {
            continue;
        }
        if Some(u) == target {
            break;
        }
        settle(u);
        for e in g.edges(u) {
            let v = e.to;
            let one = costs_one(&e.weight);
            let next = d + usize::from(one);
            if dist[v].is_some_and(|old| old <= next) {
                continue;
            }
            dist[v] = Some(next);
            update(v, u, e.id);
            if one {
                queue.push_back((v, next));
            } else {
                queue.push_front((v, next));
            }
            pushes += 1;
        }
    }
    (dist, pushes)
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

    /// [`bfs_distances`] と同じ。重みを無視した最小辺数を各頂点について返す。未到達は `None`。
    pub fn bfs_distances(&self, sources: impl IntoIterator<Item = usize>) -> Vec<Option<usize>> {
        bfs_distances(self, sources)
    }

    /// [`bfs_distance`] と同じ。重みを無視した最小辺数をゴール `t` について返す。未到達は `None`。
    pub fn bfs_distance(
        &self,
        sources: impl IntoIterator<Item = usize>,
        t: usize,
    ) -> Option<usize> {
        bfs_distance(self, sources, t)
    }

    /// [`bfs_to`] と同じ。重みを無視した最小辺数とゴール `t` までの経路復元用の情報を返す。未到達は `None`。
    pub fn bfs_to(&self, sources: impl IntoIterator<Item = usize>, t: usize) -> Option<BfsGoal> {
        bfs_to(self, sources, t)
    }

    /// [`zero_one_bfs_distances`] と同じ。重み 0・1 の最小和を各頂点について返す。未到達は `None`。
    pub fn zero_one_bfs_distances(
        &self,
        sources: impl IntoIterator<Item = usize>,
    ) -> Vec<Option<usize>>
    where
        W: Copy + PartialEq + Zero + One,
    {
        zero_one_bfs_distances(self, sources)
    }

    /// [`zero_one_bfs_distance`] と同じ。重み 0・1 の最小和をゴール `t` について返す。未到達は `None`。
    pub fn zero_one_bfs_distance(
        &self,
        sources: impl IntoIterator<Item = usize>,
        t: usize,
    ) -> Option<usize>
    where
        W: Copy + PartialEq + Zero + One,
    {
        zero_one_bfs_distance(self, sources, t)
    }

    /// [`zero_one_bfs_to`] と同じ。重み 0・1 の最小和とゴール `t` までの経路復元用の情報を返す。未到達は `None`。
    pub fn zero_one_bfs_to(
        &self,
        sources: impl IntoIterator<Item = usize>,
        t: usize,
    ) -> Option<BfsGoal>
    where
        W: Copy + PartialEq + Zero + One,
    {
        zero_one_bfs_to(self, sources, t)
    }
}
