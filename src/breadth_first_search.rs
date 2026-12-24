use crate::{Graph, One, Zero};
use std::collections::VecDeque;

#[cfg(test)]
mod tests;

/// 幅優先探索の結果。グラフの頂点を `0..n` とし、各頂点への最短路を 1 本ずつ選んだ木（最短路木）を表す。
///
/// `bfs`・`zero_one_bfs` が返す。距離は `r.dist[v]`、経路は `r.path_to(v)` で得る。
///
/// ```
/// use competition::Graph;
///
/// let g = Graph::undirected(4, [(0, 1), (0, 2)]);
/// let r = g.bfs([0]);
/// assert_eq!(r.dist, [Some(0), Some(1), Some(1), None]);
/// assert_eq!(r.path_to(2), Some(vec![0, 2]));
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bfs {
    /// 長さ `n`。`dist[v]` は、最も近い始点から `v` への距離。到達しなければ `None`。
    pub dist: Vec<Option<usize>>,
    /// 長さ `n`。`parent[v]` は、選んだ最短路で `v` の直前に通る頂点。`v` が始点か、到達しなければ `None`。
    pub parent: Vec<Option<usize>>,
    /// 長さ `n`。`parent_edge[v]` は、`parent[v]` から `v` への、最短路で使う辺の添字（`Edge::id`）。`parent[v]` が `None` なら `None`。
    pub parent_edge: Vec<Option<usize>>,
    /// 到達した頂点を、距離の昇順に並べた列。親は子より先に来る。
    ///
    /// 同じ距離の頂点は、`bfs` では見つけた順（始点は与えた順）に並び、`zero_one_bfs` では順を決めていない。
    pub order: Vec<usize>,
}

impl Bfs {
    /// 始点から頂点 `v` への最短路を、両端を含む頂点の列で返す。`v` が始点なら `[v]`、到達しなければ `None`。
    ///
    /// `v` が `n` 以上ならパニックする。経路の頂点数を `L` として `O(1 + L)`。
    pub fn path_to(&self, v: usize) -> Option<Vec<usize>> {
        self.dist[v]?;
        Some(restore_path(&self.parent, v))
    }
}

/// 1 点 `t` を指定した幅優先探索の結果。始点から `t` への距離 `dist` と、最短路を返す [`path`](Self::path) を持つ。
///
/// `bfs_to`・`zero_one_bfs_to` が返す。
#[derive(Clone, Debug)]
pub struct BfsGoal {
    /// 最も近い始点から `t` への距離。
    pub dist: usize,
    target: usize,
    parent: Vec<Option<usize>>,
}

impl BfsGoal {
    /// 始点から `t` への最短路を、両端を含む頂点の列で返す。`t` が始点なら `[t]`。経路の頂点数に比例する時間がかかる。
    pub fn path(&self) -> Vec<usize> {
        restore_path(&self.parent, self.target)
    }
}

fn restore_path(parent: &[Option<usize>], target: usize) -> Vec<usize> {
    let mut path: Vec<_> = std::iter::successors(Some(target), |&u| parent[u]).collect();
    path.reverse();
    path
}

/// 最も近い始点から各頂点への、辺の本数の最小値（重みは無視する）と最短路を求め、[`Bfs`] で返す。
///
/// 始点は `[s]` のように列で渡す。複数あれば、すべて距離 0 から同時に始める。重複してもよく、空なら全頂点が未到達になる。
/// 最短路が複数あれば、始点の順、辺の添字の順に調べて先に見つけたものを選ぶ。
/// 始点は `n` 未満とし、範囲外ならパニックする。
/// 時間 `O(n + m + k)`、追加のメモリ `O(n)`（`n` は頂点数、`m` は辺の数、`k` は始点の数）。
///
/// ```
/// use competition::{Graph, bfs};
///
/// let g = Graph::directed(4, [(0, 1), (1, 2)]);
/// let r = bfs(&g, [0]);
/// assert_eq!(r.dist, [Some(0), Some(1), Some(2), None]);
/// assert_eq!(r.path_to(2), Some(vec![0, 1, 2]));
/// ```
pub fn bfs<W>(g: &Graph<W>, sources: impl IntoIterator<Item = usize>) -> Bfs {
    search_tree(g, sources, |_| true)
}

/// 最も近い始点から各頂点への、重みの和の最小値（重みは 0 か 1）と最短路を求め、[`Bfs`] で返す。
///
/// 始点は `[s]` のように列で渡す。複数あれば、すべて距離 0 から同時に始める。重複してもよく、空なら全頂点が未到達になる。
/// 最短路が複数あるとき、どれを選ぶかは決めていない。
/// 始点は `n` 未満とし、範囲外ならパニックする。調べた辺の重みが 0・1 以外でもパニックする。
/// 時間 `O(n + m + k)`、追加のメモリ `O(n)`（`n` は頂点数、`m` は辺の数、`k` は始点の数）。
///
/// ```
/// use competition::{Graph, zero_one_bfs};
///
/// let g = Graph::directed(4, [(0, 2, 1_u8), (0, 1, 0), (1, 2, 0)]);
/// let r = zero_one_bfs(&g, [0]);
/// assert_eq!(r.dist, [Some(0), Some(0), Some(0), None]);
/// assert_eq!(r.path_to(2), Some(vec![0, 1, 2]));
/// ```
pub fn zero_one_bfs<W>(g: &Graph<W>, sources: impl IntoIterator<Item = usize>) -> Bfs
where
    W: Copy + PartialEq + Zero + One,
{
    search_tree(g, sources, costs_one)
}

/// 最も近い始点から頂点 `v` への、辺の本数の最小値（重みは無視する）を `v` 番目に持つ、長さ `n` の列を返す。到達しなければ `None`。
///
/// 始点は `[s]` のように列で渡す。複数あれば、すべて距離 0 から同時に始める。重複してもよく、空なら全頂点が `None` になる。
/// 始点は `n` 未満とし、範囲外ならパニックする。
/// 時間 `O(n + m + k)`、追加のメモリ `O(n)`（`n` は頂点数、`m` は辺の数、`k` は始点の数）。
///
/// ```
/// use competition::{Graph, bfs_distances};
///
/// let g = Graph::directed(4, [(0, 1), (1, 2)]);
/// assert_eq!(bfs_distances(&g, [0]), [Some(0), Some(1), Some(2), None]);
/// ```
pub fn bfs_distances<W>(
    g: &Graph<W>,
    sources: impl IntoIterator<Item = usize>,
) -> Vec<Option<usize>> {
    search_distances(g, sources, None, |_| true)
}

/// 最も近い始点から頂点 `t` への、辺の本数の最小値（重みは無視する）を返す。到達しなければ `None`。
///
/// 始点は `[s]` のように列で渡す。複数あれば、すべて距離 0 から同時に始める。重複してもよく、空なら全頂点が未到達になる。
/// `t` の距離が決まった時点で探索を終える。
/// 始点と `t` は `n` 未満とし、範囲外ならパニックする。
/// 時間 `O(n + m + k)`、追加のメモリ `O(n)`（`n` は頂点数、`m` は辺の数、`k` は始点の数）。
///
/// ```
/// use competition::{Graph, bfs_distance};
///
/// let g = Graph::directed(4, [(0, 1), (1, 2)]);
/// assert_eq!(bfs_distance(&g, [0], 2), Some(2));
/// assert_eq!(bfs_distance(&g, [0], 3), None);
/// ```
pub fn bfs_distance<W>(
    g: &Graph<W>,
    sources: impl IntoIterator<Item = usize>,
    t: usize,
) -> Option<usize> {
    search_distances(g, sources, Some(t), |_| true)[t]
}

/// 最も近い始点から頂点 `t` への、辺の本数の最小値（重みは無視する）と最短路を求め、[`BfsGoal`] で返す。到達しなければ `None`。
///
/// 始点は `[s]` のように列で渡す。複数あれば、すべて距離 0 から同時に始める。重複してもよく、空なら全頂点が未到達になる。
/// `t` の距離が決まった時点で探索を終える。
/// 最短路が複数あれば、始点の順、辺の添字の順に調べて先に見つけたものを選ぶ。
/// 始点と `t` は `n` 未満とし、範囲外ならパニックする。
/// 時間 `O(n + m + k)`、追加のメモリ `O(n)`（`n` は頂点数、`m` は辺の数、`k` は始点の数）。
///
/// ```
/// use competition::{Graph, bfs_to};
///
/// let g = Graph::directed(4, [(0, 1), (1, 2)]);
/// let r = bfs_to(&g, [0], 2).unwrap();
/// assert_eq!(r.dist, 2);
/// assert_eq!(r.path(), [0, 1, 2]);
/// ```
pub fn bfs_to<W>(
    g: &Graph<W>,
    sources: impl IntoIterator<Item = usize>,
    t: usize,
) -> Option<BfsGoal> {
    search_goal(g, sources, t, |_| true)
}

/// 最も近い始点から頂点 `v` への、重みの和の最小値（重みは 0 か 1）を `v` 番目に持つ、長さ `n` の列を返す。到達しなければ `None`。
///
/// 始点は `[s]` のように列で渡す。複数あれば、すべて距離 0 から同時に始める。重複してもよく、空なら全頂点が `None` になる。
/// 始点は `n` 未満とし、範囲外ならパニックする。調べた辺の重みが 0・1 以外でもパニックする。
/// 時間 `O(n + m + k)`、追加のメモリ `O(n)`（`n` は頂点数、`m` は辺の数、`k` は始点の数）。
///
/// ```
/// use competition::{Graph, zero_one_bfs_distances};
///
/// let g = Graph::directed(4, [(0, 2, 1_u8), (0, 1, 0), (1, 2, 0)]);
/// assert_eq!(zero_one_bfs_distances(&g, [0]), [Some(0), Some(0), Some(0), None]);
/// ```
pub fn zero_one_bfs_distances<W>(
    g: &Graph<W>,
    sources: impl IntoIterator<Item = usize>,
) -> Vec<Option<usize>>
where
    W: Copy + PartialEq + Zero + One,
{
    search_distances(g, sources, None, costs_one)
}

/// 最も近い始点から頂点 `t` への、重みの和の最小値（重みは 0 か 1）を返す。到達しなければ `None`。
///
/// 始点は `[s]` のように列で渡す。複数あれば、すべて距離 0 から同時に始める。重複してもよく、空なら全頂点が未到達になる。
/// `t` の距離が決まった時点で探索を終える。
/// 始点と `t` は `n` 未満とし、範囲外ならパニックする。調べた辺の重みが 0・1 以外でもパニックする。
/// 時間 `O(n + m + k)`、追加のメモリ `O(n)`（`n` は頂点数、`m` は辺の数、`k` は始点の数）。
///
/// ```
/// use competition::{Graph, zero_one_bfs_distance};
///
/// let g = Graph::directed(4, [(0, 2, 1_u8), (0, 1, 0), (1, 2, 0)]);
/// assert_eq!(zero_one_bfs_distance(&g, [0], 2), Some(0));
/// assert_eq!(zero_one_bfs_distance(&g, [0], 3), None);
/// ```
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

/// 最も近い始点から頂点 `t` への、重みの和の最小値（重みは 0 か 1）と最短路を求め、[`BfsGoal`] で返す。到達しなければ `None`。
///
/// 始点は `[s]` のように列で渡す。複数あれば、すべて距離 0 から同時に始める。重複してもよく、空なら全頂点が未到達になる。
/// `t` の距離が決まった時点で探索を終える。
/// 最短路が複数あるとき、どれを選ぶかは決めていない。
/// 始点と `t` は `n` 未満とし、範囲外ならパニックする。調べた辺の重みが 0・1 以外でもパニックする。
/// 時間 `O(n + m + k)`、追加のメモリ `O(n)`（`n` は頂点数、`m` は辺の数、`k` は始点の数）。
///
/// ```
/// use competition::{Graph, zero_one_bfs_to};
///
/// let g = Graph::directed(4, [(0, 2, 1_u8), (0, 1, 0), (1, 2, 0)]);
/// let r = zero_one_bfs_to(&g, [0], 2).unwrap();
/// assert_eq!(r.dist, 0);
/// assert_eq!(r.path(), [0, 1, 2]);
/// ```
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
    /// [`bfs`]`(self, …)` と同じ。最も近い始点から各頂点への、辺の本数の最小値（重みは無視する）と最短路を求め、[`Bfs`] で返す。
    ///
    /// 始点は `[s]` のように列で渡す。複数あれば、すべて距離 0 から同時に始める。重複してもよく、空なら全頂点が未到達になる。
    /// 最短路が複数あれば、始点の順、辺の添字の順に調べて先に見つけたものを選ぶ。
    /// 始点は `n` 未満とし、範囲外ならパニックする。
    /// 時間 `O(n + m + k)`、追加のメモリ `O(n)`（`n` は頂点数、`m` は辺の数、`k` は始点の数）。
    ///
    /// ```
    /// use competition::Graph;
    ///
    /// let g = Graph::directed(4, [(0, 1), (1, 2)]);
    /// let r = g.bfs([0]);
    /// assert_eq!(r.dist, [Some(0), Some(1), Some(2), None]);
    /// assert_eq!(r.path_to(2), Some(vec![0, 1, 2]));
    /// ```
    pub fn bfs(&self, sources: impl IntoIterator<Item = usize>) -> Bfs {
        bfs(self, sources)
    }

    /// [`zero_one_bfs`]`(self, …)` と同じ。最も近い始点から各頂点への、重みの和の最小値（重みは 0 か 1）と最短路を求め、[`Bfs`] で返す。
    ///
    /// 始点は `[s]` のように列で渡す。複数あれば、すべて距離 0 から同時に始める。重複してもよく、空なら全頂点が未到達になる。
    /// 最短路が複数あるとき、どれを選ぶかは決めていない。
    /// 始点は `n` 未満とし、範囲外ならパニックする。調べた辺の重みが 0・1 以外でもパニックする。
    /// 時間 `O(n + m + k)`、追加のメモリ `O(n)`（`n` は頂点数、`m` は辺の数、`k` は始点の数）。
    ///
    /// ```
    /// use competition::Graph;
    ///
    /// let g = Graph::directed(4, [(0, 2, 1_u8), (0, 1, 0), (1, 2, 0)]);
    /// let r = g.zero_one_bfs([0]);
    /// assert_eq!(r.dist, [Some(0), Some(0), Some(0), None]);
    /// assert_eq!(r.path_to(2), Some(vec![0, 1, 2]));
    /// ```
    pub fn zero_one_bfs(&self, sources: impl IntoIterator<Item = usize>) -> Bfs
    where
        W: Copy + PartialEq + Zero + One,
    {
        zero_one_bfs(self, sources)
    }

    /// [`bfs_distances`]`(self, …)` と同じ。最も近い始点から頂点 `v` への、辺の本数の最小値（重みは無視する）を `v` 番目に持つ、長さ `n` の列を返す。到達しなければ `None`。
    ///
    /// 始点は `[s]` のように列で渡す。複数あれば、すべて距離 0 から同時に始める。重複してもよく、空なら全頂点が `None` になる。
    /// 始点は `n` 未満とし、範囲外ならパニックする。
    /// 時間 `O(n + m + k)`、追加のメモリ `O(n)`（`n` は頂点数、`m` は辺の数、`k` は始点の数）。
    ///
    /// ```
    /// use competition::Graph;
    ///
    /// let g = Graph::directed(4, [(0, 1), (1, 2)]);
    /// assert_eq!(g.bfs_distances([0]), [Some(0), Some(1), Some(2), None]);
    /// ```
    pub fn bfs_distances(&self, sources: impl IntoIterator<Item = usize>) -> Vec<Option<usize>> {
        bfs_distances(self, sources)
    }

    /// [`bfs_distance`]`(self, …)` と同じ。最も近い始点から頂点 `t` への、辺の本数の最小値（重みは無視する）を返す。到達しなければ `None`。
    ///
    /// 始点は `[s]` のように列で渡す。複数あれば、すべて距離 0 から同時に始める。重複してもよく、空なら全頂点が未到達になる。
    /// `t` の距離が決まった時点で探索を終える。
    /// 始点と `t` は `n` 未満とし、範囲外ならパニックする。
    /// 時間 `O(n + m + k)`、追加のメモリ `O(n)`（`n` は頂点数、`m` は辺の数、`k` は始点の数）。
    ///
    /// ```
    /// use competition::Graph;
    ///
    /// let g = Graph::directed(4, [(0, 1), (1, 2)]);
    /// assert_eq!(g.bfs_distance([0], 2), Some(2));
    /// assert_eq!(g.bfs_distance([0], 3), None);
    /// ```
    pub fn bfs_distance(
        &self,
        sources: impl IntoIterator<Item = usize>,
        t: usize,
    ) -> Option<usize> {
        bfs_distance(self, sources, t)
    }

    /// [`bfs_to`]`(self, …)` と同じ。最も近い始点から頂点 `t` への、辺の本数の最小値（重みは無視する）と最短路を求め、[`BfsGoal`] で返す。到達しなければ `None`。
    ///
    /// 始点は `[s]` のように列で渡す。複数あれば、すべて距離 0 から同時に始める。重複してもよく、空なら全頂点が未到達になる。
    /// `t` の距離が決まった時点で探索を終える。
    /// 最短路が複数あれば、始点の順、辺の添字の順に調べて先に見つけたものを選ぶ。
    /// 始点と `t` は `n` 未満とし、範囲外ならパニックする。
    /// 時間 `O(n + m + k)`、追加のメモリ `O(n)`（`n` は頂点数、`m` は辺の数、`k` は始点の数）。
    ///
    /// ```
    /// use competition::Graph;
    ///
    /// let g = Graph::directed(4, [(0, 1), (1, 2)]);
    /// let r = g.bfs_to([0], 2).unwrap();
    /// assert_eq!(r.dist, 2);
    /// assert_eq!(r.path(), [0, 1, 2]);
    /// ```
    pub fn bfs_to(&self, sources: impl IntoIterator<Item = usize>, t: usize) -> Option<BfsGoal> {
        bfs_to(self, sources, t)
    }

    /// [`zero_one_bfs_distances`]`(self, …)` と同じ。最も近い始点から頂点 `v` への、重みの和の最小値（重みは 0 か 1）を `v` 番目に持つ、長さ `n` の列を返す。到達しなければ `None`。
    ///
    /// 始点は `[s]` のように列で渡す。複数あれば、すべて距離 0 から同時に始める。重複してもよく、空なら全頂点が `None` になる。
    /// 始点は `n` 未満とし、範囲外ならパニックする。調べた辺の重みが 0・1 以外でもパニックする。
    /// 時間 `O(n + m + k)`、追加のメモリ `O(n)`（`n` は頂点数、`m` は辺の数、`k` は始点の数）。
    ///
    /// ```
    /// use competition::Graph;
    ///
    /// let g = Graph::directed(4, [(0, 2, 1_u8), (0, 1, 0), (1, 2, 0)]);
    /// assert_eq!(g.zero_one_bfs_distances([0]), [Some(0), Some(0), Some(0), None]);
    /// ```
    pub fn zero_one_bfs_distances(
        &self,
        sources: impl IntoIterator<Item = usize>,
    ) -> Vec<Option<usize>>
    where
        W: Copy + PartialEq + Zero + One,
    {
        zero_one_bfs_distances(self, sources)
    }

    /// [`zero_one_bfs_distance`]`(self, …)` と同じ。最も近い始点から頂点 `t` への、重みの和の最小値（重みは 0 か 1）を返す。到達しなければ `None`。
    ///
    /// 始点は `[s]` のように列で渡す。複数あれば、すべて距離 0 から同時に始める。重複してもよく、空なら全頂点が未到達になる。
    /// `t` の距離が決まった時点で探索を終える。
    /// 始点と `t` は `n` 未満とし、範囲外ならパニックする。調べた辺の重みが 0・1 以外でもパニックする。
    /// 時間 `O(n + m + k)`、追加のメモリ `O(n)`（`n` は頂点数、`m` は辺の数、`k` は始点の数）。
    ///
    /// ```
    /// use competition::Graph;
    ///
    /// let g = Graph::directed(4, [(0, 2, 1_u8), (0, 1, 0), (1, 2, 0)]);
    /// assert_eq!(g.zero_one_bfs_distance([0], 2), Some(0));
    /// assert_eq!(g.zero_one_bfs_distance([0], 3), None);
    /// ```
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

    /// [`zero_one_bfs_to`]`(self, …)` と同じ。最も近い始点から頂点 `t` への、重みの和の最小値（重みは 0 か 1）と最短路を求め、[`BfsGoal`] で返す。到達しなければ `None`。
    ///
    /// 始点は `[s]` のように列で渡す。複数あれば、すべて距離 0 から同時に始める。重複してもよく、空なら全頂点が未到達になる。
    /// `t` の距離が決まった時点で探索を終える。
    /// 最短路が複数あるとき、どれを選ぶかは決めていない。
    /// 始点と `t` は `n` 未満とし、範囲外ならパニックする。調べた辺の重みが 0・1 以外でもパニックする。
    /// 時間 `O(n + m + k)`、追加のメモリ `O(n)`（`n` は頂点数、`m` は辺の数、`k` は始点の数）。
    ///
    /// ```
    /// use competition::Graph;
    ///
    /// let g = Graph::directed(4, [(0, 2, 1_u8), (0, 1, 0), (1, 2, 0)]);
    /// let r = g.zero_one_bfs_to([0], 2).unwrap();
    /// assert_eq!(r.dist, 0);
    /// assert_eq!(r.path(), [0, 1, 2]);
    /// ```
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
