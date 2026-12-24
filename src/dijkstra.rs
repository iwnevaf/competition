use crate::{Graph, Zero};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

#[cfg(test)]
mod tests;

/// Dijkstra 法の重みと距離に使える型。すべての組み込みの整数型に実装してある。
///
/// 独自の型に実装するときは、`Zero` の 0 が加算の単位元で、`a <= b` なら `a + c <= b + c` となるようにする。
pub trait DijkstraWeight: Copy + Ord + Zero {
    /// 0 以上の値どうしの和を返す。型の上限を超えるときだけ `None`。
    fn checked_add(self, rhs: Self) -> Option<Self>;
}

macro_rules! impl_dijkstra_weight {
    ($($t:ty),*) => {$(
        impl DijkstraWeight for $t {
            fn checked_add(self, rhs: Self) -> Option<Self> {
                <$t>::checked_add(self, rhs)
            }
        }
    )*};
}
impl_dijkstra_weight!(
    i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize
);

/// Dijkstra 法の結果。グラフの頂点を `0..n` とし、各頂点への最短路を 1 本ずつ選んだ木（最短路木）を表す。
///
/// `dijkstra` が返す。距離は `r.dist[v]`、経路は `r.path_to(v)` で得る。
///
/// ```
/// use competition::Graph;
///
/// let g = Graph::directed(4, [(0, 1, 5_u64), (0, 2, 1), (2, 1, 2)]);
/// let r = g.dijkstra([0]);
/// assert_eq!(r.dist, [Some(0), Some(3), Some(1), None]);
/// assert_eq!(r.path_to(1), Some(vec![0, 2, 1]));
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dijkstra<W> {
    /// 長さ `n`。`dist[v]` は、最も近い始点から `v` への重みの和の最小値。到達しないか、型の上限を超えるなら `None`。
    pub dist: Vec<Option<W>>,
    /// 長さ `n`。`parent[v]` は、選んだ最短路で `v` の直前に通る頂点。`v` が始点か、距離がなければ `None`。
    pub parent: Vec<Option<usize>>,
    /// 長さ `n`。`parent_edge[v]` は、`parent[v]` から `v` への、最短路で使う辺の添字（`Edge::id`）。`parent[v]` が `None` なら `None`。
    pub parent_edge: Vec<Option<usize>>,
    /// 距離のある頂点を、距離の昇順に並べた列。親は子より先に来る。同じ距離の頂点の順は決めていない。
    pub order: Vec<usize>,
}

impl<W> Dijkstra<W> {
    /// 始点から頂点 `v` への最短路を、両端を含む頂点の列で返す。`v` が始点なら `[v]`、距離がなければ `None`。
    ///
    /// `v` が `n` 以上ならパニックする。経路の頂点数を `L` として `O(1 + L)`。
    pub fn path_to(&self, v: usize) -> Option<Vec<usize>> {
        self.dist[v].as_ref()?;
        Some(restore(&self.parent, v))
    }
}

/// 1 点 `t` を指定した Dijkstra 法の結果。始点から `t` への距離 `dist` と、最短路を返す [`path`](Self::path) を持つ。
///
/// `dijkstra_to` が返す。
#[derive(Clone, Debug)]
pub struct DijkstraGoal<W> {
    /// 最も近い始点から `t` への、重みの和の最小値。
    pub dist: W,
    parent: Vec<Option<usize>>,
    target: usize,
}

impl<W> DijkstraGoal<W> {
    /// 始点から `t` への最短路を、両端を含む頂点の列で返す。`t` が始点なら `[t]`。経路の頂点数に比例する時間がかかる。
    pub fn path(&self) -> Vec<usize> {
        restore(&self.parent, self.target)
    }
}

fn restore(parent: &[Option<usize>], target: usize) -> Vec<usize> {
    let mut path: Vec<_> = std::iter::successors(Some(target), |&v| parent[v]).collect();
    path.reverse();
    path
}

/// 最も近い始点から各頂点への、重みの和の最小値と最短路を求め、[`Dijkstra`] で返す。
///
/// 始点は `[s]` のように列で渡す。複数あれば、すべて距離 0 から同時に始める。重複しても空でもよい。
/// 到達しないときと、最小値が重みの型の上限を超えるときは、距離がないものとする。
/// 最短路が複数あるとき、どれを選ぶかは決めていない。
/// 重みは非負とし、調べた辺の重みが負ならパニックする。始点は `n` 未満とし、範囲外でもパニックする。
/// 時間 `O(k + (n + m) log(n + m + 2))`、追加のメモリ `O(n + m)`（`n` は頂点数、`m` は辺の数、`k` は始点の数）。
///
/// ```
/// use competition::{Graph, dijkstra};
///
/// let g = Graph::directed(4, [(0, 1, 5_u64), (0, 2, 1), (2, 1, 2)]);
/// let r = dijkstra(&g, [0]);
/// assert_eq!(r.dist, [Some(0), Some(3), Some(1), None]);
/// assert_eq!(r.path_to(1), Some(vec![0, 2, 1]));
/// ```
pub fn dijkstra<W: DijkstraWeight>(
    g: &Graph<W>,
    sources: impl IntoIterator<Item = usize>,
) -> Dijkstra<W> {
    let mut parent = vec![None; g.vertex_count()];
    let mut parent_edge = vec![None; g.vertex_count()];
    let mut order = Vec::new();
    let (dist, _) = search(
        g,
        sources,
        None,
        |v| order.push(v),
        |u, v, id| {
            parent[v] = Some(u);
            parent_edge[v] = Some(id);
        },
    );
    Dijkstra {
        dist,
        parent,
        parent_edge,
        order,
    }
}

/// 最も近い始点から頂点 `v` への、重みの和の最小値を `v` 番目に持つ、長さ `n` の列を返す。距離がなければ `None`。
///
/// 始点は `[s]` のように列で渡す。複数あれば、すべて距離 0 から同時に始める。重複しても空でもよい。
/// 到達しないときと、最小値が重みの型の上限を超えるときは、距離がないものとする。
/// 重みは非負とし、調べた辺の重みが負ならパニックする。始点は `n` 未満とし、範囲外でもパニックする。
/// 時間 `O(k + (n + m) log(n + m + 2))`、追加のメモリ `O(n + m)`（`n` は頂点数、`m` は辺の数、`k` は始点の数）。
///
/// ```
/// use competition::{Graph, dijkstra_distances};
///
/// let g = Graph::directed(4, [(0, 1, 5_u64), (0, 2, 1), (2, 1, 2)]);
/// assert_eq!(dijkstra_distances(&g, [0]), [Some(0), Some(3), Some(1), None]);
/// ```
pub fn dijkstra_distances<W: DijkstraWeight>(
    g: &Graph<W>,
    sources: impl IntoIterator<Item = usize>,
) -> Vec<Option<W>> {
    search(g, sources, None, |_| {}, |_, _, _| {}).0
}

/// 最も近い始点から頂点 `t` への、重みの和の最小値と最短路を求め、[`DijkstraGoal`] で返す。距離がなければ `None`。
///
/// 始点は `[s]` のように列で渡す。複数あれば、すべて距離 0 から同時に始める。重複しても空でもよい。
/// 到達しないときと、最小値が重みの型の上限を超えるときは、距離がないものとする。
/// `t` の距離が決まった時点で探索を終える。
/// 最短路が複数あるとき、どれを選ぶかは決めていない。
/// 重みは非負とし、調べた辺の重みが負ならパニックする。始点と `t` は `n` 未満とし、範囲外でもパニックする。
/// 時間 `O(k + (n + m) log(n + m + 2))`、追加のメモリ `O(n + m)`（`n` は頂点数、`m` は辺の数、`k` は始点の数）。
///
/// ```
/// use competition::{Graph, dijkstra_to};
///
/// let g = Graph::directed(4, [(0, 1, 5_u64), (0, 2, 1), (2, 1, 2)]);
/// let r = dijkstra_to(&g, [0], 1).unwrap();
/// assert_eq!(r.dist, 3);
/// assert_eq!(r.path(), [0, 2, 1]);
/// ```
pub fn dijkstra_to<W: DijkstraWeight>(
    g: &Graph<W>,
    sources: impl IntoIterator<Item = usize>,
    t: usize,
) -> Option<DijkstraGoal<W>> {
    let mut parent = vec![None; g.vertex_count()];
    let dist = search(g, sources, Some(t), |_| {}, |u, v, _| parent[v] = Some(u)).0[t]?;
    Some(DijkstraGoal {
        dist,
        parent,
        target: t,
    })
}

/// 最も近い始点から頂点 `t` への、重みの和の最小値を返す。距離がなければ `None`。
///
/// 始点は `[s]` のように列で渡す。複数あれば、すべて距離 0 から同時に始める。重複しても空でもよい。
/// 到達しないときと、最小値が重みの型の上限を超えるときは、距離がないものとする。
/// `t` の距離が決まった時点で探索を終える。
/// 重みは非負とし、調べた辺の重みが負ならパニックする。始点と `t` は `n` 未満とし、範囲外でもパニックする。
/// 時間 `O(k + (n + m) log(n + m + 2))`、追加のメモリ `O(n + m)`（`n` は頂点数、`m` は辺の数、`k` は始点の数）。
///
/// ```
/// use competition::{Graph, dijkstra_distance};
///
/// let g = Graph::directed(4, [(0, 1, 5_u64), (0, 2, 1), (2, 1, 2)]);
/// assert_eq!(dijkstra_distance(&g, [0], 1), Some(3));
/// assert_eq!(dijkstra_distance(&g, [0], 3), None);
/// ```
pub fn dijkstra_distance<W: DijkstraWeight>(
    g: &Graph<W>,
    sources: impl IntoIterator<Item = usize>,
    t: usize,
) -> Option<W> {
    search(g, sources, Some(t), |_| {}, |_, _, _| {}).0[t]
}

/// 距離配列とヒープへの追加回数を返す。ゴール指定時には他の距離は未確定の場合がある。
fn search<W: DijkstraWeight>(
    g: &Graph<W>,
    sources: impl IntoIterator<Item = usize>,
    target: Option<usize>,
    mut settle: impl FnMut(usize),
    mut relax: impl FnMut(usize, usize, usize),
) -> (Vec<Option<W>>, usize) {
    let n = g.vertex_count();
    assert!(target.is_none_or(|t| t < n), "ゴールが範囲外です");
    let mut dist = vec![None; n];
    let mut heap = BinaryHeap::new();
    for s in sources {
        if dist[s].is_none() {
            dist[s] = Some(W::zero());
            heap.push(Reverse((W::zero(), s)));
        }
    }
    let mut pushes = heap.len();
    while let Some(Reverse((d, u))) = heap.pop() {
        if dist[u] != Some(d) {
            continue;
        }
        settle(u);
        if Some(u) == target {
            break;
        }
        for e in g.edges(u) {
            assert!(e.weight >= W::zero(), "辺の重みが負です");
            let Some(next) = d.checked_add(e.weight) else {
                continue;
            };
            if dist[e.to].is_none_or(|old| next < old) {
                dist[e.to] = Some(next);
                relax(u, e.to, e.id);
                heap.push(Reverse((next, e.to)));
                pushes += 1;
            }
        }
    }
    (dist, pushes)
}

impl<W: DijkstraWeight> Graph<W> {
    /// [`dijkstra`]`(self, …)` と同じ。最も近い始点から各頂点への、重みの和の最小値と最短路を求め、[`Dijkstra`] で返す。
    ///
    /// 始点は `[s]` のように列で渡す。複数あれば、すべて距離 0 から同時に始める。重複しても空でもよい。
    /// 到達しないときと、最小値が重みの型の上限を超えるときは、距離がないものとする。
    /// 最短路が複数あるとき、どれを選ぶかは決めていない。
    /// 重みは非負とし、調べた辺の重みが負ならパニックする。始点は `n` 未満とし、範囲外でもパニックする。
    /// 時間 `O(k + (n + m) log(n + m + 2))`、追加のメモリ `O(n + m)`（`n` は頂点数、`m` は辺の数、`k` は始点の数）。
    ///
    /// ```
    /// use competition::Graph;
    ///
    /// let g = Graph::directed(4, [(0, 1, 5_u64), (0, 2, 1), (2, 1, 2)]);
    /// let r = g.dijkstra([0]);
    /// assert_eq!(r.dist, [Some(0), Some(3), Some(1), None]);
    /// assert_eq!(r.path_to(1), Some(vec![0, 2, 1]));
    /// ```
    pub fn dijkstra(&self, sources: impl IntoIterator<Item = usize>) -> Dijkstra<W> {
        dijkstra(self, sources)
    }

    /// [`dijkstra_distances`]`(self, …)` と同じ。最も近い始点から頂点 `v` への、重みの和の最小値を `v` 番目に持つ、長さ `n` の列を返す。距離がなければ `None`。
    ///
    /// 始点は `[s]` のように列で渡す。複数あれば、すべて距離 0 から同時に始める。重複しても空でもよい。
    /// 到達しないときと、最小値が重みの型の上限を超えるときは、距離がないものとする。
    /// 重みは非負とし、調べた辺の重みが負ならパニックする。始点は `n` 未満とし、範囲外でもパニックする。
    /// 時間 `O(k + (n + m) log(n + m + 2))`、追加のメモリ `O(n + m)`（`n` は頂点数、`m` は辺の数、`k` は始点の数）。
    ///
    /// ```
    /// use competition::Graph;
    ///
    /// let g = Graph::directed(4, [(0, 1, 5_u64), (0, 2, 1), (2, 1, 2)]);
    /// assert_eq!(g.dijkstra_distances([0]), [Some(0), Some(3), Some(1), None]);
    /// ```
    pub fn dijkstra_distances(&self, sources: impl IntoIterator<Item = usize>) -> Vec<Option<W>> {
        dijkstra_distances(self, sources)
    }

    /// [`dijkstra_to`]`(self, …)` と同じ。最も近い始点から頂点 `t` への、重みの和の最小値と最短路を求め、[`DijkstraGoal`] で返す。距離がなければ `None`。
    ///
    /// 始点は `[s]` のように列で渡す。複数あれば、すべて距離 0 から同時に始める。重複しても空でもよい。
    /// 到達しないときと、最小値が重みの型の上限を超えるときは、距離がないものとする。
    /// `t` の距離が決まった時点で探索を終える。
    /// 最短路が複数あるとき、どれを選ぶかは決めていない。
    /// 重みは非負とし、調べた辺の重みが負ならパニックする。始点と `t` は `n` 未満とし、範囲外でもパニックする。
    /// 時間 `O(k + (n + m) log(n + m + 2))`、追加のメモリ `O(n + m)`（`n` は頂点数、`m` は辺の数、`k` は始点の数）。
    ///
    /// ```
    /// use competition::Graph;
    ///
    /// let g = Graph::directed(4, [(0, 1, 5_u64), (0, 2, 1), (2, 1, 2)]);
    /// let r = g.dijkstra_to([0], 1).unwrap();
    /// assert_eq!(r.dist, 3);
    /// assert_eq!(r.path(), [0, 2, 1]);
    /// ```
    pub fn dijkstra_to(
        &self,
        sources: impl IntoIterator<Item = usize>,
        t: usize,
    ) -> Option<DijkstraGoal<W>> {
        dijkstra_to(self, sources, t)
    }

    /// [`dijkstra_distance`]`(self, …)` と同じ。最も近い始点から頂点 `t` への、重みの和の最小値を返す。距離がなければ `None`。
    ///
    /// 始点は `[s]` のように列で渡す。複数あれば、すべて距離 0 から同時に始める。重複しても空でもよい。
    /// 到達しないときと、最小値が重みの型の上限を超えるときは、距離がないものとする。
    /// `t` の距離が決まった時点で探索を終える。
    /// 重みは非負とし、調べた辺の重みが負ならパニックする。始点と `t` は `n` 未満とし、範囲外でもパニックする。
    /// 時間 `O(k + (n + m) log(n + m + 2))`、追加のメモリ `O(n + m)`（`n` は頂点数、`m` は辺の数、`k` は始点の数）。
    ///
    /// ```
    /// use competition::Graph;
    ///
    /// let g = Graph::directed(4, [(0, 1, 5_u64), (0, 2, 1), (2, 1, 2)]);
    /// assert_eq!(g.dijkstra_distance([0], 1), Some(3));
    /// assert_eq!(g.dijkstra_distance([0], 3), None);
    /// ```
    pub fn dijkstra_distance(
        &self,
        sources: impl IntoIterator<Item = usize>,
        t: usize,
    ) -> Option<W> {
        dijkstra_distance(self, sources, t)
    }
}
